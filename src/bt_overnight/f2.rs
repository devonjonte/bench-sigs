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

fn find_wots_counter_f2(pub_eng: &HashEngine, layer: u8, gi: u32, val: &[u8; N]) -> (u32, [u8; WOTS_LEN]) {
    const BATCH_U32: u32 = 128;
    const BATCH: usize = BATCH_U32 as usize;
    let mut out = [[0u8; N]; BATCH];
    let mut base: u32 = 0;
    while base < CTR_W_LIMIT_F2 {
        let take = ((CTR_W_LIMIT_F2 - base).min(BATCH_U32)) as usize;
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
    nodes: Vec<[u8; N]>, // 256 KiB (16,384 slots, binary-heap slots 1..16384 for h=1..=14)
}

impl F2TopCache {
    fn build<const XOF64: bool, const KG_TILE: usize>(sk_seed: &[u8; 32], sk_bulk: &HashEngine, pub_bulk: &HashEngine, pub_oc: &HashEngine) -> Self {
        const LEAVES: usize = 1 << H_L2; // 16,384
        assert!(KG_TILE <= 256 && LEAVES % KG_TILE == 0);
        let mut nodes = vec![[0u8; N]; LEAVES];
        let mut tile_leaves = vec![[0u8; N]; KG_TILE];
        let mut tile_parents = vec![[0u8; N]; KG_TILE / 2];

        F2WideScratch::with(|sc| {
            for chunk_idx in 0..(LEAVES / KG_TILE) {
                let gi_start = (chunk_idx * KG_TILE) as u32;
                gen_wots_leaves_wide::<XOF64>(sc, sk_seed, sk_bulk, pub_bulk, 2, gi_start, KG_TILE, None, None, &mut tile_leaves);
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
        Self { nodes }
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
        auth_out[0] = wots_pk_single_f2::<XOF64>(sk_seed, sk_oc, pub_oc, 2, (leaf_idx ^ 1) as u32);
        for h in 1..H_L2 {
            auth_out[h] = self.node(h, (leaf_idx >> h) ^ 1);
        }
        self.node(TOP_LOW_H, leaf_idx >> TOP_LOW_H)
    }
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
pub struct F2OptSigner<const XOF64: bool, const FORS_TILE_TREES: usize, const KG_TILE: usize, const ONCORE_GRIND: bool> {
    sk_seed: [u8; 32],
    pk_seed: [u8; PK_SEED_LEN],
    pub_key: [u8; 32],
    vk: [u8; SIGNET_ID_LEN], // vk == K_V (32 B!)
    top_cache: F2TopCache,
}

impl<const XOF64: bool, const FORS_TILE_TREES: usize, const KG_TILE: usize, const ONCORE_GRIND: bool>
    F2OptSigner<XOF64, FORS_TILE_TREES, KG_TILE, ONCORE_GRIND>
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
        let top_cache = F2TopCache::build::<XOF64, KG_TILE>(&sk_seed, &sk_bulk, &pub_bulk, &pub_oc);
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

        let grind_kv = if ONCORE_GRIND { &kv_oc } else { &kv_bulk };
        let (ctr_f, j, fors_idx) = find_subset_counter(grind_kv, &mu);
        let co = Coords::from_j(j);

        // 1. FORS sign (`FORS_TILE_TREES` trees per tile, zero-counter strided leaves, zero-copy ping-pong,
        //    and cross-tile top fold so zero <16-lane calls ever happen when FORS_TILE_TREES >= 4!)
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut fors_roots = [[0u8; N]; FORS_K];

        let mut prf_l0 = [[0u8; N]; WOTS_LEN];
        let mut prf_l1 = [[0u8; N]; WOTS_LEN];
        let (root_l0, sibs_l0, root_l1, sibs_l1) = F2WideScratch::with(|sc| {
            let tile_leaves = FORS_TILE_TREES * FORS_T;
            if FORS_TILE_TREES == 16 {
                // Single wave for ALL 32,768 leaves: 1 XOF call + 1 strided leaf call + 11 Merkle calls!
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
                // Tiled (FORS_TILE_TREES = 4 or 8 -> 128 KiB or 256 KiB L2-hot!):
                // Reduce each tile down to h = 9 (4 nodes/tree -> 64 nodes across all 16 trees),
                // then finish h = 9 (64 -> 32) and h = 10 (32 -> 16) in TWO unified full-SIMD calls!
                let mut top64 = [[0u8; N]; 64]; // 16 trees x 4 nodes at h = 9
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
                    // After 9 steps (odd), result is in sc.next[..FORS_TILE_TREES * 4]!
                    assert!(!in_cur && stride == 4);
                    top64[m0 * 4..(m0 + FORS_TILE_TREES) * 4].copy_from_slice(&sc.next[..FORS_TILE_TREES * 4]);
                }
                // Cross-tile unified top two levels: h = 9 (64 -> 32) and h = 10 (32 -> 16)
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

            // 2. Dynamic HT L0 (128) & L1 (128) with fused top-4 Merkle levels!
            build_dyn_trees_l0_l1::<XOF64>(sc, &self.sk_seed, &sk_bulk, &pub_bulk, &pub_oc, co.tree[0], usize::from(co.leaf[0]), co.tree[1], usize::from(co.leaf[1]), &mut prf_l0, &mut prf_l1)
        });

        let val0 = fold_h_commit_zc(&pub_oc, j, &fors_roots);
        let mut sibs_l2 = [[0u8; N]; H_L2];
        let top_mid = self.top_cache.auth_and_mid::<XOF64>(&self.sk_seed, &sk_oc, &pub_oc, usize::from(co.leaf[2]), &mut sibs_l2);

        // 3. WOTS+C sign (sigma = 72)
        let mut prf_top = [[0u8; N]; WOTS_LEN];
        let top_prf_ctr = if XOF64 { t_wots_prf_q(2, co.gi[2], 0) } else { t_wots_prf_pair(2, co.gi[2], 0) };
        prf_fill::<XOF64>(&self.sk_seed, &sk_oc, top_prf_ctr, &mut prf_top);

        let vals = [val0, root_l0, root_l1];
        let grind_pub = if ONCORE_GRIND { &pub_oc } else { &pub_bulk };
        let mut ctr_w = [0u32; HT_LAYERS];
        let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
        for l in 0..HT_LAYERS {
            let (cw, d) = find_wots_counter_f2(grind_pub, l as u8, co.gi[l], &vals[l]);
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

        // 4. Wave-major wire pack (6,728 B: [20 x 7, 16 x 4])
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
        assert!(verify_core_opt(&kv_oc, &self.vk, &mu, &out), "f2 opt pre-release self-verify failed");
        out
    }
}

pub type F2Signer<const XOF64: bool> = F2OptSigner<XOF64, 4, 128, false>;
pub type F2T4OnCoreSigner = F2OptSigner<true, 4, 256, true>;
pub type F2T16OnCoreSigner = F2OptSigner<true, 16, 256, true>;
pub type F2T16BulkSigner = F2OptSigner<true, 16, 256, false>;

pub fn verify_from_bytes(vk: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8; SIG_LEN]) -> bool {
    ensure_init();
    let kv_eng = HashEngine::new(*vk, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(PID));
    let mu = hash_message_slice(&k_1, message);
    verify_core_opt(&kv_eng, vk, &mu, sig)
}

#[inline(never)]
fn verify_core_opt(kv_eng: &HashEngine, vk: &[u8; SIGNET_ID_LEN], mu: &[u8; 32], sig: &[u8; SIG_LEN]) -> bool {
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

    let (ckpt_chunks, rem_c) = sig[WIRE_CKPTS_OFF..WIRE_FORS_LEAVES_OFF].as_chunks::<N>();
    assert!(rem_c.is_empty());
    let ckpts: [[u8; N]; CKPT_COUNT] = [ckpt_chunks[0], ckpt_chunks[1], ckpt_chunks[2], ckpt_chunks[3]];

    let (fors_leaf_chunks, rem_f) = sig[WIRE_FORS_LEAVES_OFF..WIRE_WOTS_OFF].as_chunks::<N>();
    assert!(rem_f.is_empty());

    // Phase 1: 19 lanes (16 FORS leaves + 3 H_WOTS)
    let mut p1_in = [[0u8; N]; 19];
    let mut p1_ctr = [0u64; 19];
    p1_in[..FORS_K].copy_from_slice(fors_leaf_chunks);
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
    let mut cur_fors = [[0u8; N]; FORS_K];
    cur_fors.copy_from_slice(&p1_out[..FORS_K]);

    // Phase 2+3: Zero-copy prefix-sorted WOTS+C chains + 4-ary OTK
    let ht_leaves = verify_wots_f2_opt(&pub_eng, &co.gi, &digits, &sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF]);

    // Phase 4: 11 waves [20 x 7, 16 x 4] over zero-copy 16-byte sibling slice
    let (sibs, rem_m) = sig[WIRE_MERKLE_OFF..].as_chunks::<N>();
    assert!(rem_m.is_empty() && sibs.len() == TOTAL_SIBLINGS);

    let mut cur_l0 = ht_leaves[0];
    let mut cur_l1 = ht_leaves[1];
    let mut cur_l2_lo = ht_leaves[2];
    let mut cur_l2_hi = ckpts[3];
    let mut m_in = [[0u8; 32]; 20];
    let mut m_ctr = [0u64; 20];
    let mut m_out = [[0u8; N]; 20];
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
            pack_pair(&mut m_in[m], &cur_fors[m], &sibs[si], idx & 1);
            m_ctr[m] = t_fors_node(co.j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        let i0 = usize::from(co.leaf[0]) >> w;
        pack_pair(&mut m_in[16], &cur_l0, &sibs[si], i0 & 1);
        m_ctr[16] = t_ht_node(0, co.tree[0], h_u8, (i0 >> 1) as u16);
        si += 1;

        let i1 = usize::from(co.leaf[1]) >> w;
        pack_pair(&mut m_in[17], &cur_l1, &sibs[si], i1 & 1);
        m_ctr[17] = t_ht_node(1, co.tree[1], h_u8, (i1 >> 1) as u16);
        si += 1;

        let i2lo = usize::from(co.leaf[2]) >> w;
        pack_pair(&mut m_in[18], &cur_l2_lo, &sibs[si], i2lo & 1);
        m_ctr[18] = t_ht_node(2, 0, h_u8, (i2lo >> 1) as u16);
        si += 1;

        let i2hi = usize::from(co.leaf[2]) >> (TOP_LOW_H + w);
        pack_pair(&mut m_in[19], &cur_l2_hi, &sibs[si], i2hi & 1);
        m_ctr[19] = t_ht_node(2, 0, (TOP_LOW_H + w + 1) as u8, (i2hi >> 1) as u16);
        si += 1;

        pub_eng.compress_many_32(&m_in, &m_ctr, &mut m_out);
        cur_fors.copy_from_slice(&m_out[..16]);
        cur_l0 = m_out[16];
        cur_l1 = m_out[17];
        cur_l2_lo = m_out[18];
        cur_l2_hi = m_out[19];
    }
    for w in 7..FORS_A {
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            pack_pair(&mut m_in[m], &cur_fors[m], &sibs[si], idx & 1);
            m_ctr[m] = t_fors_node(co.j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        pub_eng.compress_many_32(&m_in[..16], &m_ctr[..16], &mut m_out[..16]);
        cur_fors.copy_from_slice(&m_out[..16]);
    }
    assert_eq!(si, TOTAL_SIBLINGS);

    let comp_val0 = fold_h_commit_zc(&pub_eng, co.j, &cur_fors);
    let comp_vk = pub_eng.compress_at(&cur_l2_hi, t_k_v(PID));

    let mut a1 = [0u8; 32];
    let mut b1 = [0u8; 32];
    a1[..N].copy_from_slice(&comp_val0);
    a1[N..].copy_from_slice(&cur_l0);
    b1[..N].copy_from_slice(&ckpts[0]);
    b1[N..].copy_from_slice(&ckpts[1]);

    let mut a2 = [0u8; 32];
    let mut b2 = [0u8; 32];
    a2[..N].copy_from_slice(&cur_l1);
    a2[N..].copy_from_slice(&cur_l2_lo);
    b2[..N].copy_from_slice(&ckpts[2]);
    b2[N..].copy_from_slice(&ckpts[3]);

    Hash::from(a1) == Hash::from(b1) && Hash::from(a2) == Hash::from(b2) && Hash::from(comp_vk) == Hash::from(*vk)
}

#[inline(never)]
fn verify_wots_f2_opt(pub_eng: &HashEngine, gis: &[u32; HT_LAYERS], digits: &[[u8; WOTS_LEN]; HT_LAYERS], wots_wire: &[u8]) -> [[u8; N]; HT_LAYERS] {
    let (wots_chunks, rem) = wots_wire.as_chunks::<N>();
    assert!(rem.is_empty() && wots_chunks.len() == 192);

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
    let mut w_in = [[0u8; N]; 192];
    let mut w_ctr = [0u64; 192];
    let mut w_dst = [0u16; 192];
    let mut cur_pos = [0usize, c32, c3, 0];

    for l in 0..HT_LAYERS {
        let l_u8 = l as u8;
        let gi = gis[l];
        let base = l * WOTS_LEN;
        for (c, &d) in digits[l].iter().enumerate() {
            let g_idx = base + c;
            if d == 0 {
                buf[g_idx] = wots_chunks[g_idx];
            } else {
                let slot = cur_pos[usize::from(d)];
                cur_pos[usize::from(d)] = slot + 1;
                w_in[slot] = wots_chunks[g_idx];
                w_ctr[slot] = t_wots_chain(l_u8, gi, c as u8, WOTS_STEPS - d);
                w_dst[slot] = g_idx as u16;
            }
        }
    }

    let mut w_out = [[0u8; N]; 192];
    if c3 > 0 {
        pub_eng.compress_many_16(&w_in[..c3], &w_ctr[..c3], &mut w_out[..c3]);
        w_in[..c3].copy_from_slice(&w_out[..c3]);
        for ctr in &mut w_ctr[..c3] {
            *ctr += 1;
        }
    }
    if c32 > 0 {
        pub_eng.compress_many_16(&w_in[..c32], &w_ctr[..c32], &mut w_out[..c32]);
        w_in[..c32].copy_from_slice(&w_out[..c32]);
        for ctr in &mut w_ctr[..c32] {
            *ctr += 1;
        }
    }
    if n_nz > 0 {
        pub_eng.compress_many_16(&w_in[..n_nz], &w_ctr[..n_nz], &mut w_out[..n_nz]);
        for i in 0..n_nz {
            buf[usize::from(w_dst[i])] = w_out[i];
        }
    }

    // Zero-copy 4-ary WOTS_OTK: 48 -> 12 -> 3
    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gis[l], 0, 0);
        for q in 0..16 {
            w_ctr[l * 16 + q] = base + (q as u64);
        }
    }
    let (blk0, r0) = buf.as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    let mut mid0 = [[0u8; N]; 48];
    pub_eng.compress_many_64(blk0, &w_ctr[..48], &mut mid0);

    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gis[l], 1, 0);
        w_ctr[l * 4] = base;
        w_ctr[l * 4 + 1] = base + 1;
        w_ctr[l * 4 + 2] = base + 2;
        w_ctr[l * 4 + 3] = base + 3;
    }
    let (blk1, r1) = mid0.as_flattened().as_chunks::<64>();
    assert!(r1.is_empty());
    let mut mid1 = [[0u8; N]; 12];
    pub_eng.compress_many_64(blk1, &w_ctr[..12], &mut mid1);

    for l in 0..HT_LAYERS {
        w_ctr[l] = t_wots_otk(l as u8, gis[l], 2, 0);
    }
    let (blk2, r2) = mid1.as_flattened().as_chunks::<64>();
    assert!(r2.is_empty());
    let mut ht_leaves = [[0u8; N]; HT_LAYERS];
    pub_eng.compress_many_64(blk2, &w_ctr[..3], &mut ht_leaves);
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
