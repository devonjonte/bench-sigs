//! BLINCS-128 `F2` (`PID = 0x61`, Zooko's selected successor to `0x60`):
//! `BLINCS-BLAKE3-q1e9-128-w4c72-f16a11-t4-7-7-14`
//!
//! - Security (exact-rational certified in `check_f2_qrom_ledger.py`):
//!   - `q_s = 10^9`, `U = 10^15` (`10^24` total sigs): **`128.65 b`** ITSR (`U=2^40`: `130.54 b`, `U=1`: `135.51 b`)
//!   - `32 B` verifying key `vk = K_V = BLAKE3_keyed(pub_key, ht_root, t_k_v)` (`2^{206}` classical / `2^{103}` quantum binding across `10^15` keys)
//!   - `24 B` `pk_seed` carried in signature (`pub_key = pk_seed(24) || b"BLINCS\0"(7) || PID(1)` -> `2^{-93.3}` birthday at `U = 10^15`)
//! - Hypertree: `d = 3`, `HT(7, 7, 14)` (`H = 28`), top layer split `7 + 7` -> ALL 4 HT verify lanes have height `7`!
//! - Pure FORS: `k = 16`, `a = 11` (`T = 2,048` leaves/tree, `32,768` total leaves, L2-hot 4-tree tiles), `gf = 8` (1-byte zero check!)
//! - WOTS+C: `w = 4`, `L = 64`, `sigma = 72` (`E[tries] = 829.24`, `ctr_w < 2^21` exhaustion `< 2^-3650`), collapses p99 tail!
//! - Wave-major wire layout (`6,728 B`): 11 lockstep waves `[20×7, 16×4]` — EVERY wave is an exact multiple of 4 (`5×4` / `4×4` NEON/MVE, `1×16` AVX-512/SME2)!
//! - BitZ/BEEP F2-R1CS verifier: `511` BLAKE3 calls (`5.26M` hash core, 0-variance static circuit, 0 lookup tables).
//!
//! Parameterized by `const XOF64: bool` (`true` = standard BLAKE3 `64 B` XOF PRF via `OutputReader::fill`;
//! `false` = `32 B` PRF via `compress_counter_range` for direct A/B on AVX2).

use super::{
    DOM_FORS_LEAF, DOM_FORS_NODE, DOM_FORS_PRF, DOM_H_COMMIT, DOM_H_WOTS, DOM_HT_NODE, DOM_WOTS_CHAIN, DOM_WOTS_OTK, DOM_WOTS_PRF, Dispatch, HashEngine, N,
    SALT_LEN, SEED_LEN, SIGNET_ID_LEN, TileScratch, WOTS_LAYER_LEN, WOTS_LEN, WOTS_STEPS, decode_wots_digits, derive_key, ensure_init, hash_message_slice,
    t_h_subset, t_k_1, t_k_v, t_kdf_salt, verify_wots_all, wots_digit_sum, xof64_prf_fill,
};
use blake3_servil_core::Hash;

pub const PID: u8 = 0x61;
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
    // 32 B PRF variant (16,384 pairs = 14 bits -> 4+8+28+14 = 54 <= 58!)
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
    // E[tries] = 829.24 for sigma = 72: batch = 128 (8x16 AVX-512 / 4x32 SME2 / 32x4 NEON) saturates SIMD with half the overshoot!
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

#[inline]
fn fold_h_commit(pub_eng: &HashEngine, j: u32, roots: &[[u8; N]; FORS_K]) -> [u8; N] {
    let mut in0 = [[0u8; 64]; 4];
    let mut ctr0 = [0u64; 4];
    for q in 0..4 {
        for k in 0..4 {
            in0[q][k * N..(k + 1) * N].copy_from_slice(&roots[4 * q + k]);
        }
        ctr0[q] = t_h_commit(j, 0, q as u8);
    }
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(&in0, &ctr0, &mut mid4);
    let mut in1 = [0u8; 64];
    for k in 0..4 {
        in1[k * N..(k + 1) * N].copy_from_slice(&mid4[k]);
    }
    pub_eng.compress_at_n(&in1, t_h_commit(j, 1, 0))
}

fn gen_wots_leaves<const XOF64: bool>(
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
    assert!(count <= 128 && leaves_out.len() == count);
    TileScratch::with(|sc| {
        let n_chains = count * WOTS_LEN;
        let start_ctr = if XOF64 { t_wots_prf_q(layer, gi_start, 0) } else { t_wots_prf_pair(layer, gi_start, 0) };
        prf_fill::<XOF64>(sk_seed, sk_bulk, start_ctr, &mut sc.f_raw[..n_chains]);
        if let (Some(rel), Some(dst)) = (capture_rel, captured_prf) {
            dst.copy_from_slice(&sc.f_raw[rel * WOTS_LEN..(rel + 1) * WOTS_LEN]);
        }
        pub_eng.compress_chains_16_strided(&sc.f_raw[..n_chains], t_wots_chain(layer, gi_start, 0, 0), 4, u32::from(WOTS_STEPS), &mut sc.f_cur[..n_chains]);

        let n0 = count * 16;
        for i in 0..count {
            let gi = gi_start + (i as u32);
            for q in 0..16 {
                sc.f_ctrs[i * 16 + q] = t_wots_otk(layer, gi, 0, q as u8);
            }
        }
        let (blk0, r0) = sc.f_cur[..n_chains].as_flattened().as_chunks::<64>();
        assert!(r0.is_empty());
        pub_eng.compress_many_64(blk0, &sc.f_ctrs[..n0], &mut sc.f_next[..n0]);

        let n1 = count * 4;
        for i in 0..count {
            let gi = gi_start + (i as u32);
            for q in 0..4 {
                sc.f_ctrs[i * 4 + q] = t_wots_otk(layer, gi, 1, q as u8);
            }
        }
        let (blk1, r1) = sc.f_next[..n0].as_flattened().as_chunks::<64>();
        assert!(r1.is_empty());
        pub_eng.compress_many_64(blk1, &sc.f_ctrs[..n1], &mut sc.f_cur[..n1]);

        for i in 0..count {
            sc.f_ctrs[i] = t_wots_otk(layer, gi_start + (i as u32), 2, 0);
        }
        let (blk2, r2) = sc.f_cur[..n1].as_flattened().as_chunks::<64>();
        assert!(r2.is_empty());
        pub_eng.compress_many_64(blk2, &sc.f_ctrs[..count], leaves_out);
    });
}

fn wots_pk_single_f2<const XOF64: bool>(sk_seed: &[u8; 32], sk_oc: &HashEngine, pub_eng: &HashEngine, layer: u8, gi: u32) -> [u8; N] {
    let mut init64 = [[0u8; N]; WOTS_LEN];
    let start_ctr = if XOF64 { t_wots_prf_q(layer, gi, 0) } else { t_wots_prf_pair(layer, gi, 0) };
    prf_fill::<XOF64>(sk_seed, sk_oc, start_ctr, &mut init64);
    let mut pk64 = [[0u8; N]; WOTS_LEN];
    pub_eng.compress_chains_16_strided(&init64, t_wots_chain(layer, gi, 0, 0), 4, u32::from(WOTS_STEPS), &mut pk64);

    let mut ctr0 = [0u64; 16];
    for q in 0..16 {
        ctr0[q] = t_wots_otk(layer, gi, 0, q as u8);
    }
    let (b0, r0) = pk64.as_flattened().as_chunks::<64>();
    assert!(r0.is_empty());
    let mut mid16 = [[0u8; N]; 16];
    pub_eng.compress_many_64(b0, &ctr0, &mut mid16);

    let mut ctr1 = [0u64; 4];
    for q in 0..4 {
        ctr1[q] = t_wots_otk(layer, gi, 1, q as u8);
    }
    let (b1, r1) = mid16.as_flattened().as_chunks::<64>();
    assert!(r1.is_empty());
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(b1, &ctr1, &mut mid4);

    let (b2, r2) = mid4.as_flattened().as_chunks::<64>();
    assert!(r2.is_empty());
    pub_eng.compress_at_n(&b2[0], t_wots_otk(layer, gi, 2, 0))
}

#[derive(Clone)]
struct F2TopCache {
    nodes: Vec<[u8; N]>, // 256 KiB (16,384 slots, binary-heap slots 1..16384 for h=1..=14)
}

impl F2TopCache {
    fn build<const XOF64: bool>(sk_seed: &[u8; 32], sk_bulk: &HashEngine, pub_bulk: &HashEngine, pub_oc: &HashEngine) -> Self {
        const LEAVES: usize = 1 << H_L2; // 16,384
        const TILE: usize = 128;
        let mut nodes = vec![[0u8; N]; LEAVES];
        let mut tile_leaves = [[0u8; N]; TILE];
        let mut tile_parents = [[0u8; N]; TILE / 2];

        for chunk_idx in 0..(LEAVES / TILE) {
            let gi_start = (chunk_idx * TILE) as u32;
            gen_wots_leaves::<XOF64>(sk_seed, sk_bulk, pub_bulk, 2, gi_start, TILE, None, None, &mut tile_leaves);
            let (pairs, rem) = tile_leaves.as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            let base_u = (chunk_idx * (TILE / 2)) as u16;
            pub_bulk.compress_many_32_seq(pairs, t_ht_node(2, 0, 1, base_u), &mut tile_parents);
            let dst = (1 << (H_L2 - 1)) + usize::from(base_u);
            nodes[dst..dst + TILE / 2].copy_from_slice(&tile_parents);
        }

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

fn build_dyn_tree_7<const XOF64: bool>(
    sk_seed: &[u8; 32],
    sk_bulk: &HashEngine,
    pub_bulk: &HashEngine,
    pub_oc: &HashEngine,
    layer: u8,
    tree: u32,
    leaf_idx: usize,
    captured_prf: &mut [[u8; N]; WOTS_LEN],
) -> ([u8; N], [[u8; N]; 7]) {
    const LEAVES: usize = 128;
    let gi_base = tree << 7;
    let mut cur = [[0u8; N]; LEAVES];
    gen_wots_leaves::<XOF64>(sk_seed, sk_bulk, pub_bulk, layer, gi_base, LEAVES, Some(leaf_idx), Some(captured_prf), &mut cur);

    let mut auth = [[0u8; N]; 7];
    let mut next = [[0u8; N]; LEAVES / 2];
    let mut count = LEAVES;
    let mut cur_in_a = true;
    for h in 0..7 {
        let np = count / 2;
        let eng = if np >= 32 { pub_bulk } else { pub_oc };
        if cur_in_a {
            auth[h] = cur[(leaf_idx >> h) ^ 1];
            let (pairs, rem) = cur[..count].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            eng.compress_many_32_seq(pairs, t_ht_node(layer, tree, (h + 1) as u8, 0), &mut next[..np]);
        } else {
            auth[h] = next[(leaf_idx >> h) ^ 1];
            let (pairs, rem) = next[..count].as_flattened().as_chunks::<32>();
            assert!(rem.is_empty());
            eng.compress_many_32_seq(pairs, t_ht_node(layer, tree, (h + 1) as u8, 0), &mut cur[..np]);
        }
        cur_in_a = !cur_in_a;
        count = np;
    }
    (if cur_in_a { cur[0] } else { next[0] }, auth)
}

#[derive(Clone)]
pub struct F2Signer<const XOF64: bool> {
    sk_seed: [u8; 32],
    pk_seed: [u8; PK_SEED_LEN],
    pub_key: [u8; 32],
    vk: [u8; SIGNET_ID_LEN], // vk == K_V (32 B!)
    top_cache: F2TopCache,
}

impl<const XOF64: bool> F2Signer<XOF64> {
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
        let top_cache = F2TopCache::build::<XOF64>(&sk_seed, &sk_bulk, &pub_bulk, &pub_oc);
        let root = top_cache.root();
        let vk = pub_oc.compress_at(&root, t_k_v(PID)); // vk = K_V (32 B!)
        Self { sk_seed, pk_seed, pub_key, vk, top_cache }
    }

    #[inline]
    pub fn vk_bytes(&self) -> [u8; SIGNET_ID_LEN] {
        self.vk
    }

    pub fn sign(&self, opt_rand: &[u8; 32], message: &[u8]) -> [u8; SIG_LEN] {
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

        // 1. FORS sign in 16 L1D/L2-hot tiles of 1 tree = 2,048 leaves (32 KiB working buffers, matching 0x60's
        //    optimal TILE_LEAVES = 2,048! Zero counter array via compress_chains_16_strided(stride=1, steps=1),
        //    zero per-level memcpy via cur/next ping-pong, and 512 XOF64 blocks = 32x16 AVX-512 / 16x32 SME2 / 128x4 NEON!)
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut fors_roots = [[0u8; N]; FORS_K];
        TileScratch::with(|sc| {
            for m in 0..FORS_K {
                let leaf_base = m * FORS_T;
                let prf_start = if XOF64 {
                    t_fors_prf_q(j, (leaf_base / 4) as u16)
                } else {
                    t_fors_prf_pair(j, (leaf_base / 2) as u16)
                };
                prf_fill::<XOF64>(&self.sk_seed, &sk_bulk, prf_start, &mut sc.f_raw[..FORS_T]);
                raw_leaves[m] = sc.f_raw[usize::from(fors_idx[m])];
                // Zero counter array: strided 1-step chain computes compress_at_trunc16(f_raw[i], start + i)!
                pub_bulk.compress_chains_16_strided(&sc.f_raw[..FORS_T], t_fors_leaf(j, leaf_base as u16), 1, 1, &mut sc.f_cur[..FORS_T]);

                let mut stride = FORS_T;
                let mut cur_in_a = true;
                for h in 0..FORS_A {
                    let np = stride / 2;
                    let idx = usize::from(fors_idx[m]) >> h;
                    let u_start = (m << (FORS_A - 1 - h)) as u16;
                    let eng = if np >= 32 { &pub_bulk } else { &pub_oc };
                    if cur_in_a {
                        fors_sibs[m][h] = sc.f_cur[idx ^ 1];
                        let (pairs, rem) = sc.f_cur[..stride].as_flattened().as_chunks::<32>();
                        assert!(rem.is_empty());
                        eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.f_next[..np]);
                    } else {
                        fors_sibs[m][h] = sc.f_next[idx ^ 1];
                        let (pairs, rem) = sc.f_next[..stride].as_flattened().as_chunks::<32>();
                        assert!(rem.is_empty());
                        eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.f_cur[..np]);
                    }
                    cur_in_a = !cur_in_a;
                    stride = np;
                }
                fors_roots[m] = if cur_in_a { sc.f_cur[0] } else { sc.f_next[0] };
            }
        });
        let val0 = fold_h_commit(&pub_oc, j, &fors_roots);

        // 2. Dynamic HT L0 (128 leaves) & L1 (128 leaves) + Cached L2 (256 KiB TopCache)
        let mut prf_l0 = [[0u8; N]; WOTS_LEN];
        let mut prf_l1 = [[0u8; N]; WOTS_LEN];
        let (root_l0, sibs_l0) = build_dyn_tree_7::<XOF64>(&self.sk_seed, &sk_bulk, &pub_bulk, &pub_oc, 0, co.tree[0], usize::from(co.leaf[0]), &mut prf_l0);
        let (root_l1, sibs_l1) = build_dyn_tree_7::<XOF64>(&self.sk_seed, &sk_bulk, &pub_bulk, &pub_oc, 1, co.tree[1], usize::from(co.leaf[1]), &mut prf_l1);
        let mut sibs_l2 = [[0u8; N]; H_L2];
        let top_mid = self.top_cache.auth_and_mid::<XOF64>(&self.sk_seed, &sk_oc, &pub_oc, usize::from(co.leaf[2]), &mut sibs_l2);

        // 3. WOTS+C sign (sigma = 72, 3 layers batched by step count)
        let mut prf_top = [[0u8; N]; WOTS_LEN];
        let top_prf_ctr = if XOF64 { t_wots_prf_q(2, co.gi[2], 0) } else { t_wots_prf_pair(2, co.gi[2], 0) };
        prf_fill::<XOF64>(&self.sk_seed, &sk_oc, top_prf_ctr, &mut prf_top);

        let vals = [val0, root_l0, root_l1];
        let mut ctr_w = [0u32; HT_LAYERS];
        let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
        for l in 0..HT_LAYERS {
            let (cw, d) = find_wots_counter_f2(&pub_bulk, l as u8, co.gi[l], &vals[l]);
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
        for c in 0..CKPT_COUNT {
            out[WIRE_CKPTS_OFF + c * N..WIRE_CKPTS_OFF + (c + 1) * N].copy_from_slice(&ckpts[c]);
        }
        for m in 0..FORS_K {
            out[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N].copy_from_slice(&raw_leaves[m]);
        }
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
        assert!(verify_core(&self.vk, &mu, &out), "f2 pre-release self-verify failed");
        out
    }
}

pub fn verify_from_bytes(vk: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8; SIG_LEN]) -> bool {
    ensure_init();
    // vk IS K_V (32 B): zero setup compression before streaming H_MSG(vk, R || M)!
    let kv_eng = HashEngine::new(*vk, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(PID));
    let mu = hash_message_slice(&k_1, message);
    verify_core(vk, &mu, sig)
}

fn verify_core(vk: &[u8; SIGNET_ID_LEN], mu: &[u8; 32], sig: &[u8; SIG_LEN]) -> bool {
    let kv_eng = HashEngine::new(*vk, Dispatch::OnCore);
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

    let mut ckpts = [[0u8; N]; CKPT_COUNT];
    for c in 0..CKPT_COUNT {
        ckpts[c].copy_from_slice(&sig[WIRE_CKPTS_OFF + c * N..WIRE_CKPTS_OFF + (c + 1) * N]);
    }

    // Phase 1: 19 lanes (16 FORS leaves + 3 H_WOTS)
    let mut p1_in = [[0u8; N]; 19];
    let mut p1_ctr = [0u64; 19];
    for m in 0..FORS_K {
        p1_in[m].copy_from_slice(&sig[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N]);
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

    // Phase 2+3: Zero-copy prefix-sorted WOTS+C chains + 4-ary OTK using F2 domain tweaks
    let ht_leaves = verify_wots_f2(&pub_eng, &co.gi, &digits, &sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF]);

    // Phase 4: 11 clean waves [20 x 7, 16 x 4] — ZERO odd transition waves!
    let mut cur_l0 = ht_leaves[0];
    let mut cur_l1 = ht_leaves[1];
    let mut cur_l2_lo = ht_leaves[2];
    let mut cur_l2_hi = ckpts[3];
    let mut m_in = [[0u8; 32]; 20];
    let mut m_ctr = [0u64; 20];
    let mut m_out = [[0u8; N]; 20];
    let mut pos = WIRE_MERKLE_OFF;

    for w in 0..FORS_A {
        let h_u8 = (w + 1) as u8;
        for m in 0..FORS_K {
            let sib = &sig[pos..pos + N];
            pos += N;
            let idx = usize::from(fors_idx[m]) >> w;
            if (idx & 1) == 0 {
                m_in[m][..N].copy_from_slice(&cur_fors[m]);
                m_in[m][N..].copy_from_slice(sib);
            } else {
                m_in[m][..N].copy_from_slice(sib);
                m_in[m][N..].copy_from_slice(&cur_fors[m]);
            }
            let u_global = (m << (FORS_A - 1 - w)) + (idx >> 1);
            m_ctr[m] = t_fors_node(co.j, h_u8, u_global as u16);
        }
        if w < 7 {
            // All 4 HT lanes active simultaneously for w = 0..7 (exact 20 lanes = 5 x 4!)
            let ht_cur = [cur_l0, cur_l1, cur_l2_lo, cur_l2_hi];
            let ht_idx = [
                usize::from(co.leaf[0]) >> w,
                usize::from(co.leaf[1]) >> w,
                usize::from(co.leaf[2]) >> w,
                usize::from(co.leaf[2]) >> (TOP_LOW_H + w),
            ];
            let ht_meta: [(u8, u32, u8); 4] = [
                (0, co.tree[0], h_u8),
                (1, co.tree[1], h_u8),
                (2, 0, h_u8),
                (2, 0, (TOP_LOW_H + w + 1) as u8),
            ];
            for k in 0..4 {
                let sib = &sig[pos..pos + N];
                pos += N;
                let lane = FORS_K + k;
                if (ht_idx[k] & 1) == 0 {
                    m_in[lane][..N].copy_from_slice(&ht_cur[k]);
                    m_in[lane][N..].copy_from_slice(sib);
                } else {
                    m_in[lane][..N].copy_from_slice(sib);
                    m_in[lane][N..].copy_from_slice(&ht_cur[k]);
                }
                m_ctr[lane] = t_ht_node(ht_meta[k].0, ht_meta[k].1, ht_meta[k].2, (ht_idx[k] >> 1) as u16);
            }
            pub_eng.compress_many_32(&m_in[..20], &m_ctr[..20], &mut m_out[..20]);
            cur_fors.copy_from_slice(&m_out[..FORS_K]);
            cur_l0 = m_out[FORS_K];
            cur_l1 = m_out[FORS_K + 1];
            cur_l2_lo = m_out[FORS_K + 2];
            cur_l2_hi = m_out[FORS_K + 3];
        } else {
            // Exact 16 FORS lanes for w = 7..11!
            pub_eng.compress_many_32(&m_in[..FORS_K], &m_ctr[..FORS_K], &mut m_out[..FORS_K]);
            cur_fors.copy_from_slice(&m_out[..FORS_K]);
        }
    }
    assert_eq!(pos, SIG_LEN);

    let comp_val0 = fold_h_commit(&pub_eng, co.j, &cur_fors);
    // Final 32-byte vk = K_V binding check (replaces start-of-verify K_V derivation -> +0 comps!)
    let comp_vk = pub_eng.compress_at(&cur_l2_hi, t_k_v(PID));

    // Constant-time checks via blake3_servil_core::Hash::eq (matching blincs#20!)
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
fn verify_wots_f2(pub_eng: &HashEngine, gis: &[u32; HT_LAYERS], digits: &[[u8; WOTS_LEN]; HT_LAYERS], wots_wire: &[u8]) -> [[u8; N]; HT_LAYERS] {
    assert_eq!(wots_wire.len(), HT_LAYERS * WOTS_LAYER_LEN);
    let (wots_chunks, rem) = wots_wire.as_chunks::<N>();
    assert!(rem.is_empty());

    let mut cnt = [0usize; 4];
    for l in 0..HT_LAYERS {
        for &d in &digits[l] {
            cnt[usize::from(d)] += 1;
        }
    }
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];

    let mut buf64 = [[0u8; 64]; 48];
    let mut w_in = [[0u8; N]; 192];
    let mut w_ctr = [0u64; 192];
    let mut w_dst = [0u16; 192];
    let mut cur_pos = [0usize, c32, c3, 0];

    {
        let flat = buf64.as_flattened_mut();
        for l in 0..HT_LAYERS {
            let l_u8 = l as u8;
            let gi = gis[l];
            let base = l * WOTS_LEN;
            for (c, &d) in digits[l].iter().enumerate() {
                let g_idx = base + c;
                if d == 0 {
                    flat[g_idx * N..(g_idx + 1) * N].copy_from_slice(&wots_chunks[g_idx]);
                } else {
                    let slot = cur_pos[usize::from(d)];
                    cur_pos[usize::from(d)] = slot + 1;
                    w_in[slot] = wots_chunks[g_idx];
                    w_ctr[slot] = t_wots_chain(l_u8, gi, c as u8, WOTS_STEPS - d);
                    w_dst[slot] = g_idx as u16;
                }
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
        let flat = buf64.as_flattened_mut();
        for i in 0..n_nz {
            let g_idx = usize::from(w_dst[i]);
            flat[g_idx * N..(g_idx + 1) * N].copy_from_slice(&w_out[i]);
        }
    }

    // Zero-copy 4-ary WOTS_OTK: 48 -> 12 -> 3
    for l in 0..HT_LAYERS {
        let l_u8 = l as u8;
        let gi = gis[l];
        for q in 0..16 {
            w_ctr[l * 16 + q] = t_wots_otk(l_u8, gi, 0, q as u8);
        }
    }
    let mut mid0 = [[0u8; N]; 48];
    pub_eng.compress_many_64(&buf64, &w_ctr[..48], &mut mid0);

    for l in 0..HT_LAYERS {
        let l_u8 = l as u8;
        let gi = gis[l];
        for q in 0..4 {
            w_ctr[l * 4 + q] = t_wots_otk(l_u8, gi, 1, q as u8);
        }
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
    let msg = b"BLINCS-128 F2 self-test message (64B+)";
    for is_xof64 in [true, false] {
        let (vk, sig) = if is_xof64 {
            let s = F2Signer::<true>::from_seed(&seed);
            (s.vk_bytes(), s.sign(&rnd, msg))
        } else {
            let s = F2Signer::<false>::from_seed(&seed);
            (s.vk_bytes(), s.sign(&rnd, msg))
        };
        assert!(verify_from_bytes(&vk, msg, &sig), "f2 positive verify failed (xof64={is_xof64})");
        assert!(!verify_from_bytes(&vk, b"wrong msg", &sig), "f2 wrong msg accepted");
        let mut bad_vk = vk;
        bad_vk[0] ^= 1;
        assert!(!verify_from_bytes(&bad_vk, msg, &sig), "f2 tampered vk accepted");
        // Tamper every single section: R, pk_seed, ctr_f, ctr_w, ckpts, FORS, WOTS, Merkle
        for &off in &[0usize, 32, 56, 60, 72, 136, 392, 3464, SIG_LEN - 1] {
            let mut bad = sig;
            bad[off] ^= 0x80;
            assert!(!verify_from_bytes(&vk, msg, &bad), "f2 tampered sig at off={off} accepted");
        }
    }
    // Suppress unused helper warning
    let _ = verify_wots_all::<3>;
}
