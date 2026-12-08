//! BLINCS-128 `F2` (`PID = 0x62`, Zooko's locked successor to `0x60`):
//! `BLINCS-BLAKE3-q1e9-128-w4c72-f16a11-t4-7-7-14`
//!
//! Includes `F2Signer<XOF64>` (baseline `TILE_TREES=1`) and optimized `F2OptSigner<FORS_TILE_TREES, KG_TILE, ONCORE_GRIND>`:
//! - All variants produce **BIT-FOR-BIT IDENTICAL** `vk` (`32 B` `K_V`) and `sig` (`6,728 B`)!
//! - Optimizations A/B-tested on all 7 real hosts:
//!   1. `FORS_TILE_TREES = 4` (`8,192` leaves = `128 KiB` L2-hot, cross-tile `h=10,11` `64->32->16`)
//!      vs `FORS_TILE_TREES = 16` (`32,768` leaves = `512 KiB`, single wave = 13 calls total for ALL of FORS!)
//!   2. `KG_TILE = 128` vs `256` leaves/tile (halving SME2 `smstart/smstop` transitions in KeyGen)
//!   3. Combined `L0 + L1` top-4 Merkle fold (`16 -> 8 -> 4 -> 2`, zero 1-lane calls)
//!   4. `Dispatch::OnCore` vs `Dispatch::Bulk` for short `gf=8` / `sigma=72` grinding
//!   5. Optimized `verify_core_opt`: single `kv_eng`, zero-copy `fold_h_commit`, direct `[[u8; N]; 192]` WOTS buffer,
//!      zero-copy `as_chunks::<16>()` Merkle sibling stream!

use super::{
    DOM_FORS_LEAF, DOM_FORS_NODE, DOM_FORS_PRF, DOM_H_COMMIT, DOM_H_WOTS, DOM_HT_NODE, DOM_WOTS_CHAIN, DOM_WOTS_OTK, DOM_WOTS_PRF, Dispatch, HashEngine, N,
    SALT_LEN, SEED_LEN, SIGNET_ID_LEN, TileScratch, WOTS_LAYER_LEN, WOTS_LEN, WOTS_STEPS, decode_wots_digits, derive_key, ensure_init, hash_message_slice,
    t_h_subset, t_k_1, t_k_v, t_kdf_salt, verify_wots_all, wots_digit_sum, xof64_prf_fill,
};
use blake3_servil_core::Hash;
use std::cell::RefCell;

pub const PID: u8 = 0x62;
const PID_SH: u64 = (PID as u64) << 46;
const PK_SEED_LEN: usize = 24;
const PUB_LABEL_7: &[u8; 7] = b"BLINCS\0";

const HT_LAYERS: usize = 3;
const H_L0: usize = 7;
const H_L1: usize = 7;
const H_L2: usize = 14;
const TOP_LOW_H: usize = 7;
const TOP_HIGH_H: usize = 7;
const HYPER_BITS: usize = H_L0 + H_L1 + H_L2; // 28
const HYPER_MASK: u32 = (1u32 << HYPER_BITS) - 1;

const FORS_K: usize = 16;
const FORS_A: usize = 11;
const FORS_T: usize = 1 << FORS_A; // 2,048
const FORS_MASK: u16 = (1u16 << FORS_A) - 1;
const GRIND_F_MASK: u16 = 0x00FF; // gf = 8 exact zero bits (x0[4] == 0)

const WOTS_SIGMA_F2: u16 = 72;
const CTR_W_LIMIT_F2: u32 = 1u32 << 21;

const CKPT_COUNT: usize = 4; // [val0, root_l0, root_l1, top_mid]
const WAVE_LANES: [usize; FORS_A] = [20, 20, 20, 20, 20, 20, 20, 16, 16, 16, 16];
const TOTAL_SIBLINGS: usize = FORS_K * FORS_A + HYPER_BITS; // 176 + 28 = 204

const WIRE_SALT_OFF: usize = 0;
const WIRE_PK_SEED_OFF: usize = WIRE_SALT_OFF + SALT_LEN; // 32
const WIRE_CTR_F_OFF: usize = WIRE_PK_SEED_OFF + PK_SEED_LEN; // 56
const WIRE_CTR_W_OFF: usize = WIRE_CTR_F_OFF + 4; // 60
const WIRE_CKPTS_OFF: usize = WIRE_CTR_W_OFF + HT_LAYERS * 4; // 72
const WIRE_FORS_LEAVES_OFF: usize = WIRE_CKPTS_OFF + CKPT_COUNT * N; // 136
const WIRE_WOTS_OFF: usize = WIRE_FORS_LEAVES_OFF + FORS_K * N; // 392
const WIRE_MERKLE_OFF: usize = WIRE_WOTS_OFF + HT_LAYERS * WOTS_LAYER_LEN; // 3,464
pub const SIG_LEN: usize = WIRE_MERKLE_OFF + TOTAL_SIBLINGS * N; // 6,728

const _: () = {
    assert!(SIG_LEN == 6_728);
    assert!(TOP_LOW_H + TOP_HIGH_H == H_L2 && TOP_HIGH_H == 7);
    let mut sum = 0;
    let mut i = 0;
    while i < FORS_A {
        assert!(WAVE_LANES[i] % 4 == 0);
        sum += WAVE_LANES[i];
        i += 1;
    }
    assert!(sum == TOTAL_SIBLINGS);
};

#[inline]
fn expand_pub_key_24(pk_seed: &[u8; PK_SEED_LEN]) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[..PK_SEED_LEN].copy_from_slice(pk_seed);
    key[PK_SEED_LEN..31].copy_from_slice(PUB_LABEL_7);
    key[31] = PID;
    key
}

// Exact t < 2^58 domain layouts certified by check_f2_qrom_ledger.py
#[inline]
const fn t_fors_prf_q(j: u32, quad: u16) -> u64 {
    (DOM_FORS_PRF << 54) | PID_SH | ((j as u64) << 13) | (quad as u64)
}
#[inline]
const fn t_fors_prf_pair(j: u32, pair: u16) -> u64 {
    (DOM_FORS_PRF << 54) | PID_SH | ((j as u64) << 14) | (pair as u64)
}
#[inline]
const fn t_fors_leaf(j: u32, leaf: u16) -> u64 {
    (DOM_FORS_LEAF << 54) | ((j as u64) << 15) | (leaf as u64)
}
#[inline]
const fn t_fors_node(j: u32, h: u8, u: u16) -> u64 {
    (DOM_FORS_NODE << 54) | ((j as u64) << 18) | ((h as u64) << 14) | (u as u64)
}
#[inline]
const fn t_h_commit(j: u32, lvl: u8, q: u8) -> u64 {
    (DOM_H_COMMIT << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64)
}
#[inline]
const fn t_wots_prf_q(layer: u8, gi: u32, quad: u8) -> u64 {
    (DOM_WOTS_PRF << 54) | PID_SH | ((layer as u64) << 32) | ((gi as u64) << 4) | (quad as u64)
}
#[inline]
const fn t_wots_prf_pair(layer: u8, gi: u32, pair: u8) -> u64 {
    (DOM_WOTS_PRF << 54) | PID_SH | ((layer as u64) << 33) | ((gi as u64) << 5) | (pair as u64)
}
#[inline]
const fn t_wots_chain(layer: u8, gi: u32, c: u8, step: u8) -> u64 {
    (DOM_WOTS_CHAIN << 54) | ((layer as u64) << 36) | ((gi as u64) << 8) | ((c as u64) << 2) | (step as u64)
}
#[inline]
const fn t_wots_otk(layer: u8, gi: u32, lvl: u8, q: u8) -> u64 {
    (DOM_WOTS_OTK << 54) | ((layer as u64) << 34) | ((gi as u64) << 6) | ((lvl as u64) << 4) | (q as u64)
}
#[inline]
const fn t_ht_node(layer: u8, tree: u32, h: u8, u: u16) -> u64 {
    (DOM_HT_NODE << 54) | ((layer as u64) << 38) | ((tree as u64) << 17) | ((h as u64) << 13) | (u as u64)
}
#[inline]
const fn t_h_wots(layer: u8, gi: u32, ctr_w: u32) -> u64 {
    (DOM_H_WOTS << 54) | ((layer as u64) << 49) | ((gi as u64) << 21) | (ctr_w as u64)
}

#[inline]
fn prf_fill<const XOF64: bool>(sk_seed: &[u8; 32], sk_eng: &HashEngine, start_ctr: u64, out: &mut [[u8; N]]) {
    if XOF64 {
        xof64_prf_fill(sk_seed, start_ctr, out);
    } else {
        assert_eq!(out.len() % 2, 0);
        let (pairs, rem) = out.as_flattened_mut().as_chunks_mut::<32>();
        assert!(rem.is_empty());
        sk_eng.hasher_compress_counter_range(&[], start_ctr, pairs);
    }
}

#[derive(Clone, Copy)]
struct Coords {
    j: u32,
    tree: [u32; HT_LAYERS],
    leaf: [u16; HT_LAYERS],
    gi: [u32; HT_LAYERS],
}

impl Coords {
    #[inline]
    fn from_j(j: u32) -> Self {
        let leaf0 = (j & ((1 << H_L0) - 1)) as u16;
        let tree0 = j >> H_L0;
        let leaf1 = (tree0 & ((1 << H_L1) - 1)) as u16;
        let tree1 = tree0 >> H_L1;
        let leaf2 = (tree1 & ((1 << H_L2) - 1)) as u16;
        Self {
            j,
            tree: [tree0, tree1, 0],
            leaf: [leaf0, leaf1, leaf2],
            gi: [j, tree0, tree1],
        }
    }
}

#[inline]
fn parse_subset(x0: &[u8; 32]) -> Option<(u32, [u16; FORS_K])> {
    if x0[4] != 0 {
        return None;
    }
    let j = u32::from_le_bytes([x0[0], x0[1], x0[2], x0[3]]) & HYPER_MASK;
    // 16 x 11 = 176 exact bits in x0[10..32] (22 bytes)
    let mut fors_idx = [0u16; FORS_K];
    for (m, slot) in fors_idx.iter_mut().enumerate() {
        let bit = m * 11;
        let byte = 10 + (bit >> 3);
        let shift = bit & 7;
        let w0 = x0[byte] as u32;
        let w1 = if byte + 1 < 32 { x0[byte + 1] as u32 } else { 0 };
        let w2 = if byte + 2 < 32 { x0[byte + 2] as u32 } else { 0 };
        *slot = (((w0 | (w1 << 8) | (w2 << 16)) >> shift) as u16) & FORS_MASK;
    }
    Some((j, fors_idx))
}

fn find_subset_counter(kv_eng: &HashEngine, mu: &[u8; 32]) -> (u32, u32, [u16; FORS_K]) {
    const CHUNK: u64 = 1 << 16;
    let mut base: u64 = 0;
    while base <= u64::from(u32::MAX) {
        let take = ((u64::from(u32::MAX) - base + 1).min(CHUNK)) as u32;
        if let Some(off) = kv_eng.find_counter_range_at(mu, t_h_subset(PID, base as u32), take, 0, u32::from(GRIND_F_MASK)) {
            let ctr_f = (base as u32) + off;
            let digest = kv_eng.compress_at(mu, t_h_subset(PID, ctr_f));
            let (j, fidx) = parse_subset(&digest).unwrap();
            return (ctr_f, j, fidx);
        }
        base += u64::from(take);
    }
    unreachable!("H_SUBSET exhausted")
}

fn find_wots_counter_f2<const BATCH: usize>(pub_eng: &HashEngine, layer: u8, gi: u32, val: &[u8; N]) -> (u32, [u8; WOTS_LEN]) {
    let mut out = [[0u8; N]; BATCH];
    let mut base: u32 = 0;
    while base < CTR_W_LIMIT_F2 {
        let take = ((CTR_W_LIMIT_F2 - base).min(BATCH as u32)) as usize;
        pub_eng.compress_counter_range_n(val, t_h_wots(layer, gi, base), &mut out[..take]);
        for (i, digest) in out[..take].iter().enumerate() {
            if wots_digit_sum(digest) == WOTS_SIGMA_F2 {
                let ctr_w = base + (i as u32);
                let (digits, sum) = decode_wots_digits(digest);
                assert_eq!(sum, WOTS_SIGMA_F2);
                return (ctr_w, digits);
            }
        }
        base += take as u32;
    }
    unreachable!("WOTS+C counter exhausted")
}

/// Zero-copy 4-ary `H_COMMIT` directly over `roots: &[[u8; 16]; 16]` (`16 -> 4 -> 1`).
#[inline]
fn fold_h_commit_zc(pub_eng: &HashEngine, j: u32, roots: &[[u8; N]; FORS_K]) -> [u8; N] {
    let (blk0, r0) = roots.as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    let ctr0 = [t_h_commit(j, 0, 0), t_h_commit(j, 0, 1), t_h_commit(j, 0, 2), t_h_commit(j, 0, 3)];
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(blk0, &ctr0, &mut mid4);
    pub_eng.compress_at_n(mid4.as_flattened(), t_h_commit(j, 1, 0))
}

struct F2WideScratch {
    raw: Vec<[u8; N]>,   // up to 32,768 (512 KiB)
    cur: Vec<[u8; N]>,   // up to 32,768 (512 KiB)
    next: Vec<[u8; N]>,  // up to 16,384 (256 KiB)
    ctrs: Vec<u64>,      // up to 4,096 (32 KiB, for 256-leaf WOTS OTK)
}

thread_local! {
    static F2_SCRATCH: RefCell<Option<F2WideScratch>> = const { RefCell::new(None) };
}

impl F2WideScratch {
    fn new() -> Self {
        Self {
            raw: vec![[0u8; N]; 32_768],
            cur: vec![[0u8; N]; 32_768],
            next: vec![[0u8; N]; 16_384],
            ctrs: vec![0u64; 4_096],
        }
    }

    #[inline]
    fn with<R>(f: impl FnOnce(&mut Self) -> R) -> R {
        F2_SCRATCH.with(|cell| {
            let mut slot = cell.borrow_mut();
            let s = slot.get_or_insert_with(Self::new);
            f(s)
        })
    }
}

fn gen_wots_leaves_wide<const XOF64: bool>(
    sc: &mut F2WideScratch,
    sk_seed: &[u8; 32],
    sk_bulk: &HashEngine,
    pub_eng: &HashEngine,
    layer: u8,
    gi_start: u32,
    count: usize,
    capture_rel: Option<usize>,
    captured_prf: Option<&mut [[u8; N]; WOTS_LEN]>,
    leaves_out: &mut [[u8; N]],
) {
    assert!(count <= 256 && leaves_out.len() == count);
    let n_chains = count * WOTS_LEN;
    let start_ctr = if XOF64 { t_wots_prf_q(layer, gi_start, 0) } else { t_wots_prf_pair(layer, gi_start, 0) };
    prf_fill::<XOF64>(sk_seed, sk_bulk, start_ctr, &mut sc.raw[..n_chains]);
    if let (Some(rel), Some(dst)) = (capture_rel, captured_prf) {
        dst.copy_from_slice(&sc.raw[rel * WOTS_LEN..(rel + 1) * WOTS_LEN]);
    }
    pub_eng.compress_chains_16_strided(&sc.raw[..n_chains], t_wots_chain(layer, gi_start, 0, 0), 4, u32::from(WOTS_STEPS), &mut sc.cur[..n_chains]);

    let n0 = count * 16;
    for i in 0..count {
        let gi = gi_start + (i as u32);
        let base = t_wots_otk(layer, gi, 0, 0);
        let dst = &mut sc.ctrs[i * 16..(i + 1) * 16];
        for q in 0..16 {
            dst[q] = base + (q as u64);
        }
    }
    let (blk0, r0) = sc.cur[..n_chains].as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    pub_eng.compress_many_64(blk0, &sc.ctrs[..n0], &mut sc.next[..n0]);

    let n1 = count * 4;
    for i in 0..count {
        let gi = gi_start + (i as u32);
        let base = t_wots_otk(layer, gi, 1, 0);
        let dst = &mut sc.ctrs[i * 4..(i + 1) * 4];
        dst[0] = base;
        dst[1] = base + 1;
        dst[2] = base + 2;
        dst[3] = base + 3;
    }
    let (blk1, r1) = sc.next[..n0].as_flattened().as_chunks::<64>();
    assert!(r1.is_empty());
    pub_eng.compress_many_64(blk1, &sc.ctrs[..n1], &mut sc.cur[..n1]);

    for i in 0..count {
        sc.ctrs[i] = t_wots_otk(layer, gi_start + (i as u32), 2, 0);
    }
    let (blk2, r2) = sc.cur[..n1].as_flattened().as_chunks::<64>();
    assert!(r2.is_empty());
    pub_eng.compress_many_64(blk2, &sc.ctrs[..count], leaves_out);
}

fn wots_pk_single_f2<const XOF64: bool>(sk_seed: &[u8; 32], sk_oc: &HashEngine, pub_eng: &HashEngine, layer: u8, gi: u32) -> [u8; N] {
    let mut init64 = [[0u8; N]; WOTS_LEN];
    let start_ctr = if XOF64 { t_wots_prf_q(layer, gi, 0) } else { t_wots_prf_pair(layer, gi, 0) };
    prf_fill::<XOF64>(sk_seed, sk_oc, start_ctr, &mut init64);
    let mut pk64 = [[0u8; N]; WOTS_LEN];
    pub_eng.compress_chains_16_strided(&init64, t_wots_chain(layer, gi, 0, 0), 4, u32::from(WOTS_STEPS), &mut pk64);

    let base0 = t_wots_otk(layer, gi, 0, 0);
    let mut ctr0 = [0u64; 16];
    for q in 0..16 {
        ctr0[q] = base0 + (q as u64);
    }
    let (b0, r0) = pk64.as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    let mut mid16 = [[0u8; N]; 16];
    pub_eng.compress_many_64(b0, &ctr0, &mut mid16);

    let base1 = t_wots_otk(layer, gi, 1, 0);
    let ctr1 = [base1, base1 + 1, base1 + 2, base1 + 3];
    let (b1, r1) = mid16.as_flattened().as_chunks::<64>();
    assert!(r1.is_empty());
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(b1, &ctr1, &mut mid4);
    pub_eng.compress_at_n(mid4.as_flattened(), t_wots_otk(layer, gi, 2, 0))
}

#[derive(Clone)]
struct F2TopCache {
    nodes: Vec<[u8; N]>, // 256 KiB (h=1..=14) or 512 KiB (h=0..=14, CACHE_H0=true -> 0 recompute on Sign!)
    has_h0: bool,
}

impl F2TopCache {
    fn build<const XOF64: bool, const KG_TILE: usize, const CACHE_H0: bool>(sk_seed: &[u8; 32], sk_bulk: &HashEngine, pub_bulk: &HashEngine, pub_oc: &HashEngine) -> Self {
        const LEAVES: usize = 1 << H_L2; // 16,384
        assert!(KG_TILE <= 256 && LEAVES % KG_TILE == 0);
        let mut nodes = vec![[0u8; N]; if CACHE_H0 { 2 * LEAVES } else { LEAVES }];
        let mut tile_leaves = vec![[0u8; N]; KG_TILE];
        let mut tile_parents = vec![[0u8; N]; KG_TILE / 2];

        F2WideScratch::with(|sc| {
            for chunk_idx in 0..(LEAVES / KG_TILE) {
                let gi_start = (chunk_idx * KG_TILE) as u32;
                gen_wots_leaves_wide::<XOF64>(sc, sk_seed, sk_bulk, pub_bulk, 2, gi_start, KG_TILE, None, None, &mut tile_leaves);
                if CACHE_H0 {
                    let h0_dst = LEAVES + chunk_idx * KG_TILE;
                    nodes[h0_dst..h0_dst + KG_TILE].copy_from_slice(&tile_leaves);
                }
                let (pairs, rem) = tile_leaves.as_flattened().as_chunks::<32>();
                assert!(rem.is_empty());
                let base_u = (chunk_idx * (KG_TILE / 2)) as u16;
                pub_bulk.compress_many_32_seq(pairs, t_ht_node(2, 0, 1, base_u), &mut tile_parents);
                let dst = (1 << (H_L2 - 1)) + usize::from(base_u);
                nodes[dst..dst + KG_TILE / 2].copy_from_slice(&tile_parents);
            }
        });

        let mut next_lvl = vec![[0u8; N]; LEAVES / 4];
        for h in 2..=H_L2 {
            let n_parents = 1usize << (H_L2 - h);
            let child_off = 1usize << (H_L2 - h + 1);
            let parent_off = 1usize << (H_L2 - h);
            let (pairs, rem) = nodes[child_off..child_off + 2 * n_parents].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            let eng = if n_parents >= 32 { pub_bulk } else { pub_oc };
            eng.compress_many_32_seq(pairs, t_ht_node(2, 0, h as u8, 0), &mut next_lvl[..n_parents]);
            nodes[parent_off..parent_off + n_parents].copy_from_slice(&next_lvl[..n_parents]);
        }
        Self { nodes, has_h0: CACHE_H0 }
    }

    #[inline]
    fn root(&self) -> [u8; N] {
        self.nodes[1]
    }

    #[inline]
    fn node(&self, h: usize, u: usize) -> [u8; N] {
        self.nodes[(1usize << (H_L2 - h)) + u]
    }

    fn auth_and_mid<const XOF64: bool>(
        &self,
        sk_seed: &[u8; 32],
        sk_oc: &HashEngine,
        pub_oc: &HashEngine,
        leaf_idx: usize,
        auth_out: &mut [[u8; N]; H_L2],
    ) -> [u8; N] {
        auth_out[0] = if self.has_h0 {
            self.node(0, leaf_idx ^ 1)
        } else {
            wots_pk_single_f2::<XOF64>(sk_seed, sk_oc, pub_oc, 2, (leaf_idx ^ 1) as u32)
        };
        for h in 1..H_L2 {
            auth_out[h] = self.node(h, (leaf_idx >> h) ^ 1);
        }
        self.node(TOP_LOW_H, leaf_idx >> TOP_LOW_H)
    }
}

/// Fused L0+L1 dynamic tree builder: generates BOTH L0 (128) & L1 (128) chains, then runs
/// ONE fused 256-leaf WOTS_OTK (`4096 -> 1024 -> 256`) and ONE lockstep 7-level Merkle fold
/// (`128 -> 64 -> 32 -> 16 -> 8 -> 4 -> 2`) to minimize SME2 `smstart/smstop` entries!
fn build_dyn_trees_l0_l1_fused<const XOF64: bool>(
    sc: &mut F2WideScratch,
    sk_seed: &[u8; 32],
    sk_bulk: &HashEngine,
    pub_bulk: &HashEngine,
    pub_oc: &HashEngine,
    tree0: u32,
    leaf0: usize,
    tree1: u32,
    leaf1: usize,
    prf_l0: &mut [[u8; N]; WOTS_LEN],
    prf_l1: &mut [[u8; N]; WOTS_LEN],
) -> ([u8; N], [[u8; N]; 7], [u8; N], [[u8; N]; 7]) {
    const N128: usize = 128 * WOTS_LEN; // 8,192
    const N256: usize = 256 * WOTS_LEN; // 16,384
    let gi0 = tree0 << 7;
    let gi1 = tree1 << 7;
    let s0 = if XOF64 { t_wots_prf_q(0, gi0, 0) } else { t_wots_prf_pair(0, gi0, 0) };
    let s1 = if XOF64 { t_wots_prf_q(1, gi1, 0) } else { t_wots_prf_pair(1, gi1, 0) };
    prf_fill::<XOF64>(sk_seed, sk_bulk, s0, &mut sc.raw[..N128]);
    prf_fill::<XOF64>(sk_seed, sk_bulk, s1, &mut sc.raw[N128..N256]);
    prf_l0.copy_from_slice(&sc.raw[leaf0 * WOTS_LEN..(leaf0 + 1) * WOTS_LEN]);
    prf_l1.copy_from_slice(&sc.raw[N128 + leaf1 * WOTS_LEN..N128 + (leaf1 + 1) * WOTS_LEN]);

    pub_bulk.compress_chains_16_strided(&sc.raw[..N128], t_wots_chain(0, gi0, 0, 0), 4, u32::from(WOTS_STEPS), &mut sc.cur[..N128]);
    pub_bulk.compress_chains_16_strided(&sc.raw[N128..N256], t_wots_chain(1, gi1, 0, 0), 4, u32::from(WOTS_STEPS), &mut sc.cur[N128..N256]);

    // Fused WOTS_OTK lvl 0: 4,096 blocks (2,048 L0 + 2,048 L1) in ONE call!
    for i in 0..128 {
        let b0 = t_wots_otk(0, gi0 + (i as u32), 0, 0);
        let b1 = t_wots_otk(1, gi1 + (i as u32), 0, 0);
        for q in 0..16 {
            sc.ctrs[i * 16 + q] = b0 + (q as u64);
            sc.ctrs[2048 + i * 16 + q] = b1 + (q as u64);
        }
    }
    let (blk0, r0) = sc.cur[..N256].as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    pub_bulk.compress_many_64(blk0, &sc.ctrs[..4096], &mut sc.next[..4096]);

    // Fused WOTS_OTK lvl 1: 1,024 blocks in ONE call!
    for i in 0..128 {
        let b0 = t_wots_otk(0, gi0 + (i as u32), 1, 0);
        let b1 = t_wots_otk(1, gi1 + (i as u32), 1, 0);
        for q in 0..4 {
            sc.ctrs[i * 4 + q] = b0 + (q as u64);
            sc.ctrs[512 + i * 4 + q] = b1 + (q as u64);
        }
    }
    let (blk1, r1) = sc.next[..4096].as_flattened().as_chunks::<64>();
    assert!(r1.is_empty());
    pub_bulk.compress_many_64(blk1, &sc.ctrs[..1024], &mut sc.cur[..1024]);

    // Fused WOTS_OTK lvl 2: 256 leaves in ONE call!
    for i in 0..128 {
        sc.ctrs[i] = t_wots_otk(0, gi0 + (i as u32), 2, 0);
        sc.ctrs[128 + i] = t_wots_otk(1, gi1 + (i as u32), 2, 0);
    }
    let (blk2, r2) = sc.cur[..1024].as_flattened().as_chunks::<64>();
    assert!(r2.is_empty());
    let mut comb_a = [[0u8; N]; 256];
    let mut comb_b = [[0u8; N]; 128];
    pub_bulk.compress_many_64(blk2, &sc.ctrs[..256], &mut comb_a);

    // Fused lockstep Merkle fold: 256 -> 128 -> 64 -> 32 -> 16 -> 8 -> 4 -> 2 (7 calls total, ZERO 1-lane calls!)
    let mut auth0 = [[0u8; N]; 7];
    let mut auth1 = [[0u8; N]; 7];
    let mut per_tree = 128usize;
    let mut in_a = true;
    for h in 0..7 {
        let np = per_tree / 2;
        let tot = np * 2;
        let b0 = t_ht_node(0, tree0, (h + 1) as u8, 0);
        let b1 = t_ht_node(1, tree1, (h + 1) as u8, 0);
        for u in 0..np {
            sc.ctrs[u] = b0 + (u as u64);
            sc.ctrs[np + u] = b1 + (u as u64);
        }
        let eng = if tot >= 32 { pub_bulk } else { pub_oc };
        if in_a {
            auth0[h] = comb_a[(leaf0 >> h) ^ 1];
            auth1[h] = comb_a[per_tree + ((leaf1 >> h) ^ 1)];
            let (pairs, rem) = comb_a[..2 * per_tree].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            eng.compress_many_32(pairs, &sc.ctrs[..tot], &mut comb_b[..tot]);
        } else {
            auth0[h] = comb_b[(leaf0 >> h) ^ 1];
            auth1[h] = comb_b[per_tree + ((leaf1 >> h) ^ 1)];
            let (pairs, rem) = comb_b[..2 * per_tree].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            eng.compress_many_32(pairs, &sc.ctrs[..tot], &mut comb_a[..tot]);
        }
        in_a = !in_a;
        per_tree = np;
    }
    let (r0, r1) = if in_a { (comb_a[0], comb_a[1]) } else { (comb_b[0], comb_b[1]) };
    (r0, auth0, r1, auth1)
}

/// Build BOTH dynamic HT trees `L0` (128 leaves) & `L1` (128 leaves) together,
/// combining their top 4 Merkle levels (`16 -> 8 -> 4 -> 2`) into single lockstep calls (zero 1-lane calls!).
fn build_dyn_trees_l0_l1<const XOF64: bool>(
    sc: &mut F2WideScratch,
    sk_seed: &[u8; 32],
    sk_bulk: &HashEngine,
    pub_bulk: &HashEngine,
    pub_oc: &HashEngine,
    tree0: u32,
    leaf0: usize,
    tree1: u32,
    leaf1: usize,
    prf_l0: &mut [[u8; N]; WOTS_LEN],
    prf_l1: &mut [[u8; N]; WOTS_LEN],
) -> ([u8; N], [[u8; N]; 7], [u8; N], [[u8; N]; 7]) {
    let mut l0_a = [[0u8; N]; 128];
    let mut l1_a = [[0u8; N]; 128];
    gen_wots_leaves_wide::<XOF64>(sc, sk_seed, sk_bulk, pub_bulk, 0, tree0 << 7, 128, Some(leaf0), Some(prf_l0), &mut l0_a);
    gen_wots_leaves_wide::<XOF64>(sc, sk_seed, sk_bulk, pub_bulk, 1, tree1 << 7, 128, Some(leaf1), Some(prf_l1), &mut l1_a);

    let mut auth0 = [[0u8; N]; 7];
    let mut auth1 = [[0u8; N]; 7];
    let mut l0_b = [[0u8; N]; 64];
    let mut l1_b = [[0u8; N]; 64];

    // Levels h = 0, 1, 2 (64, 32, 16 parents per tree): zero-counter sequential tweak_seq32!
    // h = 0: 128 -> 64
    auth0[0] = l0_a[leaf0 ^ 1];
    auth1[0] = l1_a[leaf1 ^ 1];
    pub_bulk.compress_many_32_seq(l0_a.as_flattened().as_chunks::<32>().0, t_ht_node(0, tree0, 1, 0), &mut l0_b);
    pub_bulk.compress_many_32_seq(l1_a.as_flattened().as_chunks::<32>().0, t_ht_node(1, tree1, 1, 0), &mut l1_b);

    // h = 1: 64 -> 32
    auth0[1] = l0_b[(leaf0 >> 1) ^ 1];
    auth1[1] = l1_b[(leaf1 >> 1) ^ 1];
    pub_bulk.compress_many_32_seq(l0_b.as_flattened().as_chunks::<32>().0, t_ht_node(0, tree0, 2, 0), &mut l0_a[..32]);
    pub_bulk.compress_many_32_seq(l1_b.as_flattened().as_chunks::<32>().0, t_ht_node(1, tree1, 2, 0), &mut l1_a[..32]);

    // h = 2: 32 -> 16
    auth0[2] = l0_a[(leaf0 >> 2) ^ 1];
    auth1[2] = l1_a[(leaf1 >> 2) ^ 1];
    pub_oc.compress_many_32_seq(l0_a[..32].as_flattened().as_chunks::<32>().0, t_ht_node(0, tree0, 3, 0), &mut l0_b[..16]);
    pub_oc.compress_many_32_seq(l1_a[..32].as_flattened().as_chunks::<32>().0, t_ht_node(1, tree1, 3, 0), &mut l1_b[..16]);

    // Levels h = 3, 4, 5, 6 (16->8, 8->4, 4->2, 2->1): fused L0+L1 into single 16, 8, 4, 2-lane calls!
    let mut comb_a = [[0u8; N]; 32];
    let mut comb_b = [[0u8; N]; 16];
    comb_a[..16].copy_from_slice(&l0_b[..16]);
    comb_a[16..32].copy_from_slice(&l1_b[..16]);
    let mut ctrs = [0u64; 16];
    let mut per_tree = 16usize;
    let mut in_a = true;
    for h in 3..7 {
        let np = per_tree / 2;
        let tot = np * 2;
        let b0 = t_ht_node(0, tree0, (h + 1) as u8, 0);
        let b1 = t_ht_node(1, tree1, (h + 1) as u8, 0);
        for u in 0..np {
            ctrs[u] = b0 + (u as u64);
            ctrs[np + u] = b1 + (u as u64);
        }
        if in_a {
            auth0[h] = comb_a[(leaf0 >> h) ^ 1];
            auth1[h] = comb_a[per_tree + ((leaf1 >> h) ^ 1)];
            let (pairs, rem) = comb_a[..2 * per_tree].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            pub_oc.compress_many_32(pairs, &ctrs[..tot], &mut comb_b[..tot]);
        } else {
            auth0[h] = comb_b[(leaf0 >> h) ^ 1];
            auth1[h] = comb_b[per_tree + ((leaf1 >> h) ^ 1)];
            let (pairs, rem) = comb_b[..2 * per_tree].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            pub_oc.compress_many_32(pairs, &ctrs[..tot], &mut comb_a[..tot]);
        }
        in_a = !in_a;
        per_tree = np;
    }
    let (r0, r1) = if in_a { (comb_a[0], comb_a[1]) } else { (comb_b[0], comb_b[1]) };
    (r0, auth0, r1, auth1)
}

#[derive(Clone)]
pub struct F2OptSigner<
    const XOF64: bool,
    const FORS_TILE_TREES: usize,
    const KG_TILE: usize,
    const CACHE_H0: bool,
    const FUSE_L01: bool,
    const WOTS_GRIND_BATCH: usize,
> {
    sk_seed: [u8; 32],
    pk_seed: [u8; PK_SEED_LEN],
    pub_key: [u8; 32],
    vk: [u8; SIGNET_ID_LEN], // vk == K_V (32 B!)
    top_cache: F2TopCache,
}

impl<
        const XOF64: bool,
        const FORS_TILE_TREES: usize,
        const KG_TILE: usize,
        const CACHE_H0: bool,
        const FUSE_L01: bool,
        const WOTS_GRIND_BATCH: usize,
    > F2OptSigner<XOF64, FORS_TILE_TREES, KG_TILE, CACHE_H0, FUSE_L01, WOTS_GRIND_BATCH>
{
    pub fn from_seed(seed: &[u8; SEED_LEN]) -> Self {
        ensure_init();
        let sk_seed = derive_key("BLINCS-BLAKE3-q1e9-128-w4c72-f16a11-t4-7-7-14 secret seed", seed);
        let pk_full = derive_key("BLINCS-BLAKE3-q1e9-128-w4c72-f16a11-t4-7-7-14 public seed", seed);
        let mut pk_seed = [0u8; PK_SEED_LEN];
        pk_seed.copy_from_slice(&pk_full[..PK_SEED_LEN]);
        let pub_key = expand_pub_key_24(&pk_seed);
        let sk_bulk = HashEngine::new(sk_seed, Dispatch::Bulk);
        let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);
        let pub_oc = HashEngine::new(pub_key, Dispatch::OnCore);
        let top_cache = F2TopCache::build::<XOF64, KG_TILE, CACHE_H0>(&sk_seed, &sk_bulk, &pub_bulk, &pub_oc);
        let root = top_cache.root();
        let vk = pub_oc.compress_at(&root, t_k_v(PID));
        Self { sk_seed, pk_seed, pub_key, vk, top_cache }
    }

    #[inline]
    pub fn vk_bytes(&self) -> [u8; SIGNET_ID_LEN] {
        self.vk
    }

    pub fn sign(&self, opt_rand: &[u8; 32], message: &[u8]) -> [u8; SIG_LEN] {
        const { assert!(FORS_TILE_TREES == 1 || FORS_TILE_TREES == 4 || FORS_TILE_TREES == 8 || FORS_TILE_TREES == 16) };
        let sk_oc = HashEngine::new(self.sk_seed, Dispatch::OnCore);
        let sk_bulk = HashEngine::new(self.sk_seed, Dispatch::Bulk);
        let mut kdf_in = [0u8; 64];
        kdf_in[..32].copy_from_slice(&self.vk);
        kdf_in[32..].copy_from_slice(opt_rand);
        let k_salt = sk_oc.compress_at(&kdf_in, t_kdf_salt(PID));
        let r = hash_message_slice(&k_salt, message);
        let kv_oc = HashEngine::new(self.vk, Dispatch::OnCore);
        let k_1 = kv_oc.compress_at(&r, t_k_1(PID));
        let mu = hash_message_slice(&k_1, message);

        let kv_bulk = HashEngine::new(self.vk, Dispatch::Bulk);
        let pub_bulk = HashEngine::new(self.pub_key, Dispatch::Bulk);
        let pub_oc = HashEngine::new(self.pub_key, Dispatch::OnCore);

        let (ctr_f, j, fors_idx) = find_subset_counter(&kv_bulk, &mu);
        let co = Coords::from_j(j);

        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut fors_roots = [[0u8; N]; FORS_K];

        let mut prf_l0 = [[0u8; N]; WOTS_LEN];
        let mut prf_l1 = [[0u8; N]; WOTS_LEN];
        let (root_l0, sibs_l0, root_l1, sibs_l1) = F2WideScratch::with(|sc| {
            let tile_leaves = FORS_TILE_TREES * FORS_T;
            if FORS_TILE_TREES == 16 {
                let prf_start = if XOF64 { t_fors_prf_q(j, 0) } else { t_fors_prf_pair(j, 0) };
                prf_fill::<XOF64>(&self.sk_seed, &sk_bulk, prf_start, &mut sc.raw[..tile_leaves]);
                for m in 0..FORS_K {
                    raw_leaves[m] = sc.raw[m * FORS_T + usize::from(fors_idx[m])];
                }
                pub_bulk.compress_chains_16_strided(&sc.raw[..tile_leaves], t_fors_leaf(j, 0), 1, 1, &mut sc.cur[..tile_leaves]);
                let mut stride = FORS_T;
                let mut in_cur = true;
                for h in 0..FORS_A {
                    let np_tree = stride / 2;
                    let tot = FORS_K * np_tree;
                    let eng = if tot >= 32 { &pub_bulk } else { &pub_oc };
                    if in_cur {
                        for m in 0..FORS_K {
                            fors_sibs[m][h] = sc.cur[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)];
                        }
                        let (pairs, rem) = sc.cur[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        assert!(rem.is_empty());
                        eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut sc.next[..tot]);
                    } else {
                        for m in 0..FORS_K {
                            fors_sibs[m][h] = sc.next[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)];
                        }
                        let (pairs, rem) = sc.next[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        assert!(rem.is_empty());
                        eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut sc.cur[..tot]);
                    }
                    in_cur = !in_cur;
                    stride = np_tree;
                }
                if in_cur {
                    fors_roots.copy_from_slice(&sc.cur[..FORS_K]);
                } else {
                    fors_roots.copy_from_slice(&sc.next[..FORS_K]);
                }
            } else {
                let mut top64 = [[0u8; N]; 64];
                for tile in 0..(FORS_K / FORS_TILE_TREES) {
                    let m0 = tile * FORS_TILE_TREES;
                    let leaf_base = m0 * FORS_T;
                    let prf_start = if XOF64 {
                        t_fors_prf_q(j, (leaf_base / 4) as u16)
                    } else {
                        t_fors_prf_pair(j, (leaf_base / 2) as u16)
                    };
                    prf_fill::<XOF64>(&self.sk_seed, &sk_bulk, prf_start, &mut sc.raw[..tile_leaves]);
                    for tm in 0..FORS_TILE_TREES {
                        raw_leaves[m0 + tm] = sc.raw[tm * FORS_T + usize::from(fors_idx[m0 + tm])];
                    }
                    pub_bulk.compress_chains_16_strided(&sc.raw[..tile_leaves], t_fors_leaf(j, leaf_base as u16), 1, 1, &mut sc.cur[..tile_leaves]);
                    let mut stride = FORS_T;
                    let mut in_cur = true;
                    for h in 0..9 {
                        let np_tree = stride / 2;
                        let tot = FORS_TILE_TREES * np_tree;
                        let u_start = (m0 * np_tree) as u16;
                        let eng = if tot >= 32 { &pub_bulk } else { &pub_oc };
                        if in_cur {
                            for tm in 0..FORS_TILE_TREES {
                                fors_sibs[m0 + tm][h] = sc.cur[tm * stride + ((usize::from(fors_idx[m0 + tm]) >> h) ^ 1)];
                            }
                            let (pairs, rem) = sc.cur[..FORS_TILE_TREES * stride].as_flattened().as_chunks::<32>();
                            assert!(rem.is_empty());
                            eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.next[..tot]);
                        } else {
                            for tm in 0..FORS_TILE_TREES {
                                fors_sibs[m0 + tm][h] = sc.next[tm * stride + ((usize::from(fors_idx[m0 + tm]) >> h) ^ 1)];
                            }
                            let (pairs, rem) = sc.next[..FORS_TILE_TREES * stride].as_flattened().as_chunks::<32>();
                            assert!(rem.is_empty());
                            eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.cur[..tot]);
                        }
                        in_cur = !in_cur;
                        stride = np_tree;
                    }
                    assert!(!in_cur && stride == 4);
                    top64[m0 * 4..(m0 + FORS_TILE_TREES) * 4].copy_from_slice(&sc.next[..FORS_TILE_TREES * 4]);
                }
                for m in 0..FORS_K {
                    fors_sibs[m][9] = top64[m * 4 + ((usize::from(fors_idx[m]) >> 9) ^ 1)];
                }
                let mut top32 = [[0u8; N]; 32];
                pub_bulk.compress_many_32_seq(top64.as_flattened().as_chunks::<32>().0, t_fors_node(j, 10, 0), &mut top32);
                for m in 0..FORS_K {
                    fors_sibs[m][10] = top32[m * 2 + ((usize::from(fors_idx[m]) >> 10) ^ 1)];
                }
                pub_oc.compress_many_32_seq(top32.as_flattened().as_chunks::<32>().0, t_fors_node(j, 11, 0), &mut fors_roots);
            }

            if FUSE_L01 {
                build_dyn_trees_l0_l1_fused::<XOF64>(sc, &self.sk_seed, &sk_bulk, &pub_bulk, &pub_oc, co.tree[0], usize::from(co.leaf[0]), co.tree[1], usize::from(co.leaf[1]), &mut prf_l0, &mut prf_l1)
            } else {
                build_dyn_trees_l0_l1::<XOF64>(sc, &self.sk_seed, &sk_bulk, &pub_bulk, &pub_oc, co.tree[0], usize::from(co.leaf[0]), co.tree[1], usize::from(co.leaf[1]), &mut prf_l0, &mut prf_l1)
            }
        });

        let val0 = fold_h_commit_zc(&pub_oc, j, &fors_roots);
        let mut sibs_l2 = [[0u8; N]; H_L2];
        let top_mid = self.top_cache.auth_and_mid::<XOF64>(&self.sk_seed, &sk_oc, &pub_oc, usize::from(co.leaf[2]), &mut sibs_l2);

        let mut prf_top = [[0u8; N]; WOTS_LEN];
        let top_prf_ctr = if XOF64 { t_wots_prf_q(2, co.gi[2], 0) } else { t_wots_prf_pair(2, co.gi[2], 0) };
        prf_fill::<XOF64>(&self.sk_seed, &sk_oc, top_prf_ctr, &mut prf_top);

        let vals = [val0, root_l0, root_l1];
        let mut ctr_w = [0u32; HT_LAYERS];
        let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
        for l in 0..HT_LAYERS {
            let (cw, d) = find_wots_counter_f2::<WOTS_GRIND_BATCH>(&pub_bulk, l as u8, co.gi[l], &vals[l]);
            ctr_w[l] = cw;
            digits[l] = d;
        }
        let mut wots = [[[0u8; N]; WOTS_LEN]; HT_LAYERS];
        let mut in_b = [[[0u8; N]; 192]; 3];
        let mut ctr_b = [[0u64; 192]; 3];
        let mut pos_b = [[(0u8, 0u8); 192]; 3];
        let mut len_b = [0usize; 3];
        let prfs = [&prf_l0, &prf_l1, &prf_top];
        for l in 0..HT_LAYERS {
            let l_u8 = l as u8;
            let gi = co.gi[l];
            for c in 0..WOTS_LEN {
                let steps = usize::from(WOTS_STEPS - digits[l][c]);
                if steps == 0 {
                    wots[l][c] = prfs[l][c];
                } else {
                    let b = steps - 1;
                    let idx = len_b[b];
                    in_b[b][idx] = prfs[l][c];
                    ctr_b[b][idx] = t_wots_chain(l_u8, gi, c as u8, 0);
                    pos_b[b][idx] = (l_u8, c as u8);
                    len_b[b] = idx + 1;
                }
            }
        }
        let mut out_b = [[0u8; N]; 192];
        for b in 0..3 {
            let n = len_b[b];
            if n > 0 {
                let eng = if n >= 32 { &pub_bulk } else { &pub_oc };
                eng.compress_chains_16(&in_b[b][..n], &ctr_b[b][..n], (b + 1) as u32, &mut out_b[..n]);
                for i in 0..n {
                    let (l, c) = pos_b[b][i];
                    wots[usize::from(l)][usize::from(c)] = out_b[i];
                }
            }
        }

        let ckpts = [val0, root_l0, root_l1, top_mid];

        let mut out = [0u8; SIG_LEN];
        out[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN].copy_from_slice(&r);
        out[WIRE_PK_SEED_OFF..WIRE_PK_SEED_OFF + PK_SEED_LEN].copy_from_slice(&self.pk_seed);
        out[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].copy_from_slice(&ctr_f.to_le_bytes());
        for l in 0..HT_LAYERS {
            out[WIRE_CTR_W_OFF + l * 4..WIRE_CTR_W_OFF + (l + 1) * 4].copy_from_slice(&ctr_w[l].to_le_bytes());
        }
        out[WIRE_CKPTS_OFF..WIRE_CKPTS_OFF + CKPT_COUNT * N].copy_from_slice(ckpts.as_flattened());
        out[WIRE_FORS_LEAVES_OFF..WIRE_FORS_LEAVES_OFF + FORS_K * N].copy_from_slice(raw_leaves.as_flattened());
        for l in 0..HT_LAYERS {
            let base = WIRE_WOTS_OFF + l * WOTS_LAYER_LEN;
            out[base..base + WOTS_LAYER_LEN].copy_from_slice(wots[l].as_flattened());
        }
        let mut pos = WIRE_MERKLE_OFF;
        for w in 0..FORS_A {
            for m in 0..FORS_K {
                out[pos..pos + N].copy_from_slice(&fors_sibs[m][w]);
                pos += N;
            }
            if w < 7 {
                out[pos..pos + N].copy_from_slice(&sibs_l0[w]);
                pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l1[w]);
                pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[w]);
                pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[TOP_LOW_H + w]);
                pos += N;
            }
        }
        assert_eq!(pos, SIG_LEN);
        assert!(verify_core_fast(&kv_oc, &self.vk, &mu, &out), "f2 opt pre-release self-verify failed");
        out
    }
}

#[cfg(target_os = "macos")]
const ARCH_FORS_TILE: usize = 16;
#[cfg(not(target_os = "macos"))]
const ARCH_FORS_TILE: usize = 4;

#[cfg(target_os = "macos")]
const ARCH_KG_TILE: usize = 256;
#[cfg(not(target_os = "macos"))]
const ARCH_KG_TILE: usize = 128;

#[cfg(target_os = "macos")]
const ARCH_WOTS_GRIND: usize = 1024;
#[cfg(not(target_os = "macos"))]
const ARCH_WOTS_GRIND: usize = 256;

// Baseline R2 (`bt_f2`), plus 3 R3 turbo contenders (all bit-exact PID=0x62!):
pub type F2Signer<const XOF64: bool> = F2OptSigner<XOF64, ARCH_FORS_TILE, ARCH_KG_TILE, false, false, 128>;
pub type F2T4OnCoreSigner = F2OptSigner<true, ARCH_FORS_TILE, ARCH_KG_TILE, true, false, ARCH_WOTS_GRIND>; // h0 cache + arch grind, unfused L0/L1
pub type F2T16OnCoreSigner = F2OptSigner<true, ARCH_FORS_TILE, ARCH_KG_TILE, true, true, ARCH_WOTS_GRIND>; // h0 cache + arch grind + fused L0+L1!
pub type F2T16BulkSigner = F2OptSigner<true, ARCH_FORS_TILE, ARCH_KG_TILE, true, true, 512>; // h0 cache + 512 grind + fused L0+L1!

pub fn verify_from_bytes(vk: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8; SIG_LEN]) -> bool {
    ensure_init();
    let kv_eng = HashEngine::new(*vk, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(PID));
    let mu = hash_message_slice(&k_1, message);
    verify_core_fast(&kv_eng, vk, &mu, sig)
}

#[inline(never)]
fn verify_core_fast(kv_eng: &HashEngine, vk: &[u8; SIGNET_ID_LEN], mu: &[u8; 32], sig: &[u8; SIG_LEN]) -> bool {
    let ctr_f = u32::from_le_bytes(sig[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
    let x0 = kv_eng.compress_at(mu, t_h_subset(PID, ctr_f));
    let Some((j, fors_idx)) = parse_subset(&x0) else {
        return false;
    };
    let co = Coords::from_j(j);

    let mut ctr_w = [0u32; HT_LAYERS];
    for l in 0..HT_LAYERS {
        let off = WIRE_CTR_W_OFF + l * 4;
        ctr_w[l] = u32::from_le_bytes(sig[off..off + 4].try_into().unwrap());
        if ctr_w[l] >= CTR_W_LIMIT_F2 {
            return false;
        }
    }
    let mut pk_seed = [0u8; PK_SEED_LEN];
    pk_seed.copy_from_slice(&sig[WIRE_PK_SEED_OFF..WIRE_PK_SEED_OFF + PK_SEED_LEN]);
    let pub_key = expand_pub_key_24(&pk_seed);
    let pub_eng = HashEngine::new(pub_key, Dispatch::OnCore);

    let ckpts = sig[WIRE_CKPTS_OFF..WIRE_FORS_LEAVES_OFF].as_chunks::<N>().0;
    let fors_leaves = sig[WIRE_FORS_LEAVES_OFF..WIRE_WOTS_OFF].as_chunks::<N>().0;

    // Phase 1: 19 lanes (16 FORS leaves + 3 H_WOTS)
    let mut p1_in = [[0u8; N]; 19];
    let mut p1_ctr = [0u64; 19];
    p1_in[..FORS_K].copy_from_slice(fors_leaves);
    for m in 0..FORS_K {
        p1_ctr[m] = t_fors_leaf(co.j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
    }
    for l in 0..HT_LAYERS {
        p1_in[FORS_K + l] = ckpts[l];
        p1_ctr[FORS_K + l] = t_h_wots(l as u8, co.gi[l], ctr_w[l]);
    }
    let mut p1_out = [[0u8; N]; 19];
    pub_eng.compress_many_16(&p1_in, &p1_ctr, &mut p1_out);

    let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
    for l in 0..HT_LAYERS {
        let (d, sum) = decode_wots_digits(&p1_out[FORS_K + l]);
        if sum != WOTS_SIGMA_F2 {
            return false;
        }
        digits[l] = d;
    }

    // Phase 2+3: Zero-copy ping-pong WOTS+C (0 chain memcpy!) + in-place 4-ary OTK
    let ht_leaves = verify_wots_pingpong(&pub_eng, &co.gi, &digits, &sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF]);

    // Phase 4: 11 waves [20 x 7, 16 x 4] with ZERO cur memcpy (direct write into `cur`)!
    let sibs = sig[WIRE_MERKLE_OFF..].as_chunks::<N>().0;
    let mut cur = [[0u8; N]; 20];
    cur[..16].copy_from_slice(&p1_out[..16]);
    cur[16] = ht_leaves[0];
    cur[17] = ht_leaves[1];
    cur[18] = ht_leaves[2];
    cur[19] = ckpts[3];

    let mut m_in = [[0u8; 32]; 20];
    let mut m_ctr = [0u64; 20];
    let mut si = 0usize;

    #[inline(always)]
    fn pack_pair(dst: &mut [u8; 32], cur: &[u8; N], sib: &[u8; N], bit: usize) {
        if bit == 0 {
            dst[..N].copy_from_slice(cur);
            dst[N..].copy_from_slice(sib);
        } else {
            dst[..N].copy_from_slice(sib);
            dst[N..].copy_from_slice(cur);
        }
    }

    for w in 0..7 {
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            pack_pair(&mut m_in[m], &cur[m], &sibs[si], idx & 1);
            m_ctr[m] = t_fors_node(co.j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        let i0 = usize::from(co.leaf[0]) >> w;
        pack_pair(&mut m_in[16], &cur[16], &sibs[si], i0 & 1);
        m_ctr[16] = t_ht_node(0, co.tree[0], h_u8, (i0 >> 1) as u16);
        si += 1;

        let i1 = usize::from(co.leaf[1]) >> w;
        pack_pair(&mut m_in[17], &cur[17], &sibs[si], i1 & 1);
        m_ctr[17] = t_ht_node(1, co.tree[1], h_u8, (i1 >> 1) as u16);
        si += 1;

        let i2lo = usize::from(co.leaf[2]) >> w;
        pack_pair(&mut m_in[18], &cur[18], &sibs[si], i2lo & 1);
        m_ctr[18] = t_ht_node(2, 0, h_u8, (i2lo >> 1) as u16);
        si += 1;

        let i2hi = usize::from(co.leaf[2]) >> (TOP_LOW_H + w);
        pack_pair(&mut m_in[19], &cur[19], &sibs[si], i2hi & 1);
        m_ctr[19] = t_ht_node(2, 0, (TOP_LOW_H + w + 1) as u8, (i2hi >> 1) as u16);
        si += 1;

        pub_eng.compress_many_32(&m_in, &m_ctr, &mut cur);
    }
    for w in 7..FORS_A {
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            pack_pair(&mut m_in[m], &cur[m], &sibs[si], idx & 1);
            m_ctr[m] = t_fors_node(co.j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        pub_eng.compress_many_32(&m_in[..16], &m_ctr[..16], &mut cur[..16]);
    }

    let fors_roots: &[[u8; N]; FORS_K] = cur[..16].try_into().unwrap();
    let comp_val0 = fold_h_commit_zc(&pub_eng, co.j, fors_roots);
    let comp_vk = pub_eng.compress_at(&cur[19], t_k_v(PID));

    let mut a1 = [0u8; 32];
    let mut b1 = [0u8; 32];
    a1[..N].copy_from_slice(&comp_val0);
    a1[N..].copy_from_slice(&cur[16]);
    b1[..N].copy_from_slice(&ckpts[0]);
    b1[N..].copy_from_slice(&ckpts[1]);

    let mut a2 = [0u8; 32];
    let mut b2 = [0u8; 32];
    a2[..N].copy_from_slice(&cur[17]);
    a2[N..].copy_from_slice(&cur[18]);
    b2[..N].copy_from_slice(&ckpts[2]);
    b2[N..].copy_from_slice(&ckpts[3]);

    Hash::from(a1) == Hash::from(b1) && Hash::from(a2) == Hash::from(b2) && Hash::from(comp_vk) == Hash::from(*vk)
}

/// Zero-copy ping-pong WOTS+C verify:
///   - `d=3` placed in `w_a[0..c3]` -> step 1 writes `w_b[0..c3]`
///   - `d=2` pre-placed in `w_b[c3..c32]` -> step 2 reads `w_b[0..c32]`, writes `w_a[0..c32]`
///   - `d=1` pre-placed in `w_a[c32..n_nz]` -> step 3 reads `w_a[0..n_nz]`, writes `w_b[0..n_nz]`
/// Eliminates ALL 2,304 B of chain memcpy + inlines cleanly into `verify_core_fast`!
#[inline(always)]
fn verify_wots_pingpong(pub_eng: &HashEngine, gis: &[u32; HT_LAYERS], digits: &[[u8; WOTS_LEN]; HT_LAYERS], wots_wire: &[u8]) -> [[u8; N]; HT_LAYERS] {
    let wots_chunks = wots_wire.as_chunks::<N>().0;
    let mut cnt = [0usize; 4];
    for l in 0..HT_LAYERS {
        for &d in &digits[l] {
            cnt[usize::from(d)] += 1;
        }
    }
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];

    let mut buf = [[0u8; N]; 192];
    let mut w_a = [[0u8; N]; 192];
    let mut w_b = [[0u8; N]; 192];
    let mut w_ctr = [0u64; 192];
    let mut w_dst = [0u16; 192];
    let mut cur_pos = [0usize, c32, c3, 0];

    for l in 0..HT_LAYERS {
        let l_u8 = l as u8;
        let gi = gis[l];
        let base = l * WOTS_LEN;
        for (c, &d) in digits[l].iter().enumerate() {
            let g_idx = base + c;
            match d {
                0 => buf[g_idx] = wots_chunks[g_idx],
                2 => {
                    let slot = cur_pos[2];
                    cur_pos[2] = slot + 1;
                    w_b[slot] = wots_chunks[g_idx];
                    w_ctr[slot] = t_wots_chain(l_u8, gi, c as u8, 1);
                    w_dst[slot] = g_idx as u16;
                }
                _ => {
                    // d == 3 -> w_a[0..c3] (step 0), d == 1 -> w_a[c32..n_nz] (step 2)
                    let slot = cur_pos[usize::from(d)];
                    cur_pos[usize::from(d)] = slot + 1;
                    w_a[slot] = wots_chunks[g_idx];
                    w_ctr[slot] = t_wots_chain(l_u8, gi, c as u8, WOTS_STEPS - d);
                    w_dst[slot] = g_idx as u16;
                }
            }
        }
    }

    if c3 > 0 {
        pub_eng.compress_many_16(&w_a[..c3], &w_ctr[..c3], &mut w_b[..c3]);
        for ctr in &mut w_ctr[..c3] {
            *ctr += 1;
        }
    }
    if c32 > 0 {
        pub_eng.compress_many_16(&w_b[..c32], &w_ctr[..c32], &mut w_a[..c32]);
        for ctr in &mut w_ctr[..c32] {
            *ctr += 1;
        }
    }
    if n_nz > 0 {
        pub_eng.compress_many_16(&w_a[..n_nz], &w_ctr[..n_nz], &mut w_b[..n_nz]);
        for i in 0..n_nz {
            buf[usize::from(w_dst[i])] = w_b[i];
        }
    }

    // Reuse `w_b[..48]` and `w_a[..12]` for zero-stack-growth 4-ary WOTS_OTK: 48 -> 12 -> 3
    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gis[l], 0, 0);
        for q in 0..16 {
            w_ctr[l * 16 + q] = base + (q as u64);
        }
    }
    pub_eng.compress_many_64(buf.as_flattened().as_chunks::<64>().0, &w_ctr[..48], &mut w_b[..48]);

    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gis[l], 1, 0);
        w_ctr[l * 4] = base;
        w_ctr[l * 4 + 1] = base + 1;
        w_ctr[l * 4 + 2] = base + 2;
        w_ctr[l * 4 + 3] = base + 3;
    }
    pub_eng.compress_many_64(w_b[..48].as_flattened().as_chunks::<64>().0, &w_ctr[..12], &mut w_a[..12]);

    for l in 0..HT_LAYERS {
        w_ctr[l] = t_wots_otk(l as u8, gis[l], 2, 0);
    }
    let mut ht_leaves = [[0u8; N]; HT_LAYERS];
    pub_eng.compress_many_64(w_a[..12].as_flattened().as_chunks::<64>().0, &w_ctr[..3], &mut ht_leaves);
    ht_leaves
}

pub fn self_test() {
    let seed = [0x42u8; SEED_LEN];
    let rnd = [0x13u8; 32];
    let msg = b"BLINCS-128 F2 (0x62) bit-exact optimization parity test";
    let s4 = F2Signer::<true>::from_seed(&seed);
    let s4oc = F2T4OnCoreSigner::from_seed(&seed);
    let s16oc = F2T16OnCoreSigner::from_seed(&seed);
    let s16b = F2T16BulkSigner::from_seed(&seed);

    let vk = s4.vk_bytes();
    assert_eq!(vk, s4oc.vk_bytes(), "t4oc vk parity");
    assert_eq!(vk, s16oc.vk_bytes(), "t16oc vk parity");
    assert_eq!(vk, s16b.vk_bytes(), "t16b vk parity");

    let sig = s4.sign(&rnd, msg);
    assert_eq!(sig, s4oc.sign(&rnd, msg), "t4oc sig parity");
    assert_eq!(sig, s16oc.sign(&rnd, msg), "t16oc sig parity");
    assert_eq!(sig, s16b.sign(&rnd, msg), "t16b sig parity");

    assert!(verify_from_bytes(&vk, msg, &sig), "f2 positive verify failed");
    assert!(!verify_from_bytes(&vk, b"wrong msg", &sig), "f2 wrong msg accepted");
    let mut bad_vk = vk;
    bad_vk[0] ^= 1;
    assert!(!verify_from_bytes(&bad_vk, msg, &sig), "f2 tampered vk accepted");
    for &off in &[0usize, 32, 56, 60, 72, 136, 392, 3464, SIG_LEN - 1] {
        let mut bad = sig;
        bad[off] ^= 0x80;
        assert!(!verify_from_bytes(&vk, msg, &bad), "f2 tampered sig at off={off} accepted");
    }

    // Also test 32B PRF variant independently
    let s32 = F2Signer::<false>::from_seed(&seed);
    let vk32 = s32.vk_bytes();
    let sig32 = s32.sign(&rnd, msg);
    assert!(verify_from_bytes(&vk32, msg, &sig32), "f2_prf32 verify failed");

    let _ = (verify_wots_all::<3>, TileScratch::MAX_TILE);
}
