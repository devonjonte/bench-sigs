//! Overnight >=2× BLINCS-128 breakthrough prototypes (100% safe Rust, 100% standard
//! unmodified BLAKE3 keyed XOF `t < 2^58` on published `blake3-servil-core 0.17.0`).
//!
//! Contenders implemented here:
//! - `batch0x60`: ZERO-SPEC-CHANGE single-core SIMD-interleaved `verify_batch` on `0x60` (`B=32`/`16`)
//! - `fors4x`: Pure-FORS `HT(7, 8, 14)` (`FORS 16×2^10`, `gf=11`, `6,464 B`, `4.0×` KG / `4.0×` Cache)
//! - `pors`: `PORS+FP` Octopus (`top4=2`) covering:
//!   - `bt_pors_8xkg`: `HT(7, 8, 13)`, `PORS(18, 2^14)`, `gf=10`, `m_max=164`, `6,544 B` (`8.0×` KG / `8.0×` Cache)
//!   - `bt_pors_4xkg_eq`: `HT(7, 8, 14)`, `PORS(16, 2^14)`, `gf=10`, `m_max=148`, `6,272 B` (`4.0×` KG / `+0.5%` Sig / tied Verify)
//!   - `bt_pors_2xsign`: `HT(6, 6, 16)`, `PORS(26, 2^13)`, `gf=11`, `m_max=196`, `7,184 B` (`2.13×` Sign)
//!   - `bt_d4_4xkg_2xsign`: `HT(6, 6, 6, 14)`, `PORS(16, 2^13)`, `gf=9`, `m_max=133`, `7,124 B` (`4.0×` KG + `1.72×` Sign)

#![forbid(unsafe_code)]

pub mod batch0x60;
pub mod fors4x;
pub mod pors;

use blake3_servil_core::{Hash, Mode, convenience, initialize, throughput::TreeHasher};
use std::cell::RefCell;

pub const N: usize = 16;
pub const SALT_LEN: usize = 32;
pub const SEED_LEN: usize = 32;
pub const SIGNET_ID_LEN: usize = 32;

pub const WOTS_STEPS: u8 = 3;
pub const WOTS_LEN: usize = 64;
pub const WOTS_PAIRS: usize = 32;
pub const WOTS_LAYER_LEN: usize = WOTS_LEN * N;
pub const WOTS_SIGMA: u16 = 68;
pub const CTR_W_LIMIT: u32 = 1u32 << 20;

pub const PUB_KEY_LABEL: &[u8; 15] = b"BLINCS-128-PUB\0";

// 4-bit counter-tweak domains in bits [57:54] (`t < 2^58`, standard BLAKE3 keyed XOF at `64 * t`).
pub const DOM_K_V: u64 = 0x1;
pub const DOM_K_1: u64 = 0x2;
pub const DOM_H_SUBSET: u64 = 0x3;
pub const DOM_FORS_PRF: u64 = 0x4;
pub const DOM_FORS_LEAF: u64 = 0x5;
pub const DOM_FORS_NODE: u64 = 0x6;
pub const DOM_H_COMMIT: u64 = 0x7;
pub const DOM_WOTS_PRF: u64 = 0x8;
pub const DOM_WOTS_CHAIN: u64 = 0x9;
pub const DOM_WOTS_OTK: u64 = 0xA;
pub const DOM_HT_NODE: u64 = 0xB;
pub const DOM_H_WOTS: u64 = 0xC;
pub const DOM_KDF_SALT: u64 = 0xD;

#[derive(Clone, Copy)]
pub enum Dispatch {
    OnCore,
    Bulk,
}

pub struct HashEngine {
    hasher: TreeHasher,
}

impl HashEngine {
    #[inline]
    pub fn new(key: [u8; 32], dispatch: Dispatch) -> Self {
        let mut h = TreeHasher::new(Mode::Keyed(&key));
        if matches!(dispatch, Dispatch::OnCore) {
            h = h.on_this_core();
        }
        Self { hasher: h }
    }

    #[inline]
    pub fn compress_at(&self, input: &[u8], counter: u64) -> [u8; 32] {
        *self.hasher.compress_at(input, counter).as_bytes()
    }

    #[inline]
    pub fn compress_at_n(&self, input: &[u8], counter: u64) -> [u8; N] {
        let h = self.compress_at(input, counter);
        first_n(&h)
    }

    #[inline]
    pub fn compress_many_16(&self, inputs: &[[u8; 16]], counters: &[u64], out: &mut [[u8; N]]) {
        self.hasher.compress_many_at_trunc16(inputs, counters, out);
    }

    #[inline]
    pub fn compress_many_32(&self, inputs: &[[u8; 32]], counters: &[u64], out: &mut [[u8; N]]) {
        self.hasher.compress_many_at_trunc16(inputs, counters, out);
    }

    #[inline]
    pub fn compress_many_32_full(&self, inputs: &[[u8; 32]], counters: &[u64], out: &mut [[u8; 32]]) {
        self.hasher.compress_many_at(inputs, counters, out);
    }

    #[inline]
    pub fn compress_many_32_seq(&self, inputs: &[[u8; 32]], start_counter: u64, out: &mut [[u8; N]]) {
        self.hasher.compress_many_32_sequential_trunc16(inputs, start_counter, out);
    }

    #[inline]
    pub fn compress_many_64(&self, inputs: &[[u8; 64]], counters: &[u64], out: &mut [[u8; N]]) {
        self.hasher.compress_many_at_trunc16(inputs, counters, out);
    }

    #[inline]
    pub fn compress_counter_range(&self, input: &[u8], start_counter: u64, out: &mut [[u8; 32]]) {
        self.hasher.compress_counter_range(input, start_counter, out);
    }

    #[inline]
    pub fn compress_counter_range_n(&self, input: &[u8], start_counter: u64, out: &mut [[u8; N]]) {
        self.hasher.compress_counter_range_trunc16(input, start_counter, out);
    }

    #[inline]
    pub fn compress_chains_16(&self, init: &[[u8; N]], base_counters: &[u64], steps: u32, out: &mut [[u8; N]]) {
        self.hasher.compress_chains_16_trunc16(init, base_counters, steps, out);
    }

    #[inline]
    pub fn compress_chains_16_strided(&self, init: &[[u8; N]], start_counter: u64, lane_stride: u32, steps: u32, out: &mut [[u8; N]]) {
        self.hasher.compress_chains_16_strided_trunc16(init, start_counter, lane_stride, steps, out);
    }

    #[inline]
    pub fn find_counter_range_at(&self, input: &[u8], start_counter: u64, count: u32, word0_mask: u32, word1_mask: u32) -> Option<u32> {
        self.hasher.find_counter_range_at(input, start_counter, count, word0_mask, word1_mask)
    }
}

#[inline]
pub fn ensure_init() {
    initialize();
}

#[inline]
pub fn derive_key(context: &str, material: &[u8]) -> [u8; 32] {
    *convenience::hash_with(Mode::DeriveKey(context), material).as_bytes()
}

#[inline]
pub fn hash_message_slice(key: &[u8; 32], message: &[u8]) -> [u8; 32] {
    *convenience::hash_with(Mode::Keyed(key), message).as_bytes()
}

/// Standard unmodified BLAKE3 keyed XOF at byte seek `64 * counter` returning full 64-byte block.
#[inline]
pub fn xof64_at(key: &[u8; 32], input: &[u8], counter: u64) -> [u8; 64] {
    let mut h = convenience::Hasher::new(Mode::Keyed(key), Some(input.len() as u64));
    h.update(input);
    let mut reader = h.finalize_xof();
    reader.set_position(counter << 6);
    let mut out = [0u8; 64];
    reader.fill(&mut out);
    out
}

#[inline]
pub fn first_n(full: &[u8; 32]) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&full[..N]);
    out
}

#[inline]
pub fn expand_pub_key(pk_seed: &[u8; N], pid: u8) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[..N].copy_from_slice(pk_seed);
    key[N..31].copy_from_slice(PUB_KEY_LABEL);
    key[31] = pid;
    key
}

/// Constant-time comparison of `M` 16-byte nodes via `blake3_servil_core::Hash::eq`.
#[inline]
pub fn ct_eq_nodes<const M: usize>(lhs: &[[u8; N]; M], rhs: &[[u8; N]; M]) -> bool {
    let mut all_ok = true;
    let mut i = 0usize;
    while i < M {
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        a[..N].copy_from_slice(&lhs[i]);
        b[..N].copy_from_slice(&rhs[i]);
        if i + 1 < M {
            a[N..].copy_from_slice(&lhs[i + 1]);
            b[N..].copy_from_slice(&rhs[i + 1]);
        }
        all_ok &= Hash::from(a) == Hash::from(b);
        i += 2;
    }
    all_ok
}

#[inline]
pub const fn t_k_v(pid: u8) -> u64 {
    (DOM_K_V << 54) | ((pid as u64) << 46)
}

#[inline]
pub const fn t_k_1(pid: u8) -> u64 {
    (DOM_K_1 << 54) | ((pid as u64) << 46)
}

#[inline]
pub const fn t_kdf_salt(pid: u8) -> u64 {
    (DOM_KDF_SALT << 54) | ((pid as u64) << 46)
}

#[inline]
pub const fn t_h_subset(pid: u8, ctr_f: u32) -> u64 {
    (DOM_H_SUBSET << 54) | ((pid as u64) << 46) | (ctr_f as u64)
}

#[inline]
pub const fn t_wots_prf(pid: u8, layer: u8, gi: u32, pair: u8) -> u64 {
    (DOM_WOTS_PRF << 54) | ((pid as u64) << 46) | ((layer as u64) << 36) | ((gi as u64) << 5) | (pair as u64)
}

#[inline]
pub const fn t_wots_chain(layer: u8, gi: u32, c: u8, step: u8) -> u64 {
    (DOM_WOTS_CHAIN << 54) | ((layer as u64) << 40) | ((gi as u64) << 8) | ((c as u64) << 2) | (step as u64)
}

#[inline]
pub const fn t_wots_otk(layer: u8, gi: u32, lvl: u8, q: u8) -> u64 {
    (DOM_WOTS_OTK << 54) | ((layer as u64) << 38) | ((gi as u64) << 6) | ((lvl as u64) << 4) | (q as u64)
}

#[inline]
pub const fn t_ht_node(layer: u8, tree: u32, h: u8, u: u16) -> u64 {
    (DOM_HT_NODE << 54) | ((layer as u64) << 46) | ((tree as u64) << 20) | ((h as u64) << 15) | (u as u64)
}

#[inline]
pub const fn t_h_wots(layer: u8, gi: u32, ctr_w: u32) -> u64 {
    (DOM_H_WOTS << 54) | ((layer as u64) << 52) | ((gi as u64) << 20) | (ctr_w as u64)
}

#[inline]
pub fn wots_digit_sum(hash16: &[u8; N]) -> u16 {
    let lo = u64::from_le_bytes(hash16[0..8].try_into().unwrap());
    let hi = u64::from_le_bytes(hash16[8..16].try_into().unwrap());
    (lo.count_ones() + hi.count_ones() + (lo & 0xAAAA_AAAA_AAAA_AAAA).count_ones() + (hi & 0xAAAA_AAAA_AAAA_AAAA).count_ones()) as u16
}

#[inline]
pub fn decode_wots_digits(hash16: &[u8; N]) -> ([u8; WOTS_LEN], u16) {
    let mut digits = [0u8; WOTS_LEN];
    let mut sum = 0u16;
    for (byte_idx, &b) in hash16.iter().enumerate() {
        let d0 = b & 3;
        let d1 = (b >> 2) & 3;
        let d2 = (b >> 4) & 3;
        let d3 = (b >> 6) & 3;
        digits[4 * byte_idx] = d0;
        digits[4 * byte_idx + 1] = d1;
        digits[4 * byte_idx + 2] = d2;
        digits[4 * byte_idx + 3] = d3;
        sum += u16::from(d0) + u16::from(d1) + u16::from(d2) + u16::from(d3);
    }
    (digits, sum)
}

pub fn find_wots_counter(pub_engine: &HashEngine, layer: u8, gi: u32, val: &[u8; N]) -> (u32, [u8; WOTS_LEN]) {
    const BATCH_U32: u32 = 256;
    const BATCH: usize = BATCH_U32 as usize;
    let mut out = [[0u8; N]; BATCH];
    let mut base: u32 = 0;
    while base < CTR_W_LIMIT {
        let take = ((CTR_W_LIMIT - base).min(BATCH_U32)) as usize;
        pub_engine.compress_counter_range_n(val, t_h_wots(layer, gi, base), &mut out[..take]);
        for (i, digest) in out[..take].iter().enumerate() {
            if wots_digit_sum(digest) == WOTS_SIGMA {
                let ctr_w = base + (i as u32);
                let (digits, sum) = decode_wots_digits(digest);
                assert_eq!(sum, WOTS_SIGMA);
                return (ctr_w, digits);
            }
        }
        base += take as u32;
    }
    unreachable!("WOTS+C counter exhausted")
}

/// Thread-local 128-leaf WOTS tile scratch (shared by `fors4x` and `pors` for peak AVX-512/SME2 throughput).
pub struct TileScratch {
    prf: Vec<[u8; 32]>,     // 128 * 32 = 4,096
    chains: Vec<[u8; N]>,   // 128 * 64 = 8,192
    ctrs: Vec<u64>,         // 2,048
    otk_mid: Vec<[u8; N]>,  // 2,048
    otk_lvl1: Vec<[u8; N]>, // 512
    pub f_prf: Vec<[u8; 32]>, // up to 8,192 pairs (256 KiB)
    pub f_cur: Vec<[u8; N]>,  // up to 16,384 leaves (256 KiB)
    pub f_next: Vec<[u8; N]>, // up to 8,192 parents (128 KiB)
    pub f_ctrs: Vec<u64>,     // up to 16,384 counters (128 KiB)
}

thread_local! {
    static TILE_SCRATCH: RefCell<Option<TileScratch>> = const { RefCell::new(None) };
}

impl TileScratch {
    pub const MAX_TILE: usize = 128;

    fn new() -> Self {
        Self {
            prf: vec![[0u8; 32]; Self::MAX_TILE * WOTS_PAIRS],
            chains: vec![[0u8; N]; Self::MAX_TILE * WOTS_LEN],
            ctrs: vec![0u64; Self::MAX_TILE * 16],
            otk_mid: vec![[0u8; N]; Self::MAX_TILE * 16],
            otk_lvl1: vec![[0u8; N]; Self::MAX_TILE * 4],
            f_prf: vec![[0u8; 32]; 8_192],
            f_cur: vec![[0u8; N]; 16_384],
            f_next: vec![[0u8; N]; 8_192],
            f_ctrs: vec![0u64; 16_384],
        }
    }

    pub fn with<R>(f: impl FnOnce(&mut TileScratch) -> R) -> R {
        TILE_SCRATCH.with(|cell| {
            let mut slot = cell.borrow_mut();
            let s = slot.get_or_insert_with(TileScratch::new);
            f(s)
        })
    }

    /// Generate `count <= 128` consecutive WOTS public-key leaves starting at `(layer, gi_start)`,
    /// optionally capturing the 32 PRF pairs of leaf `capture_rel` (`Some(idx < count)`).
    pub fn gen_leaves(
        &mut self,
        pid: u8,
        sk_eng: &HashEngine,
        pub_eng: &HashEngine,
        layer: u8,
        gi_start: u32,
        count: usize,
        capture_rel: Option<usize>,
        captured_prf: Option<&mut [[u8; 32]; WOTS_PAIRS]>,
        leaves_out: &mut [[u8; N]],
    ) {
        assert!(count <= Self::MAX_TILE && leaves_out.len() == count);
        let n_pairs = count * WOTS_PAIRS;
        let n_chains = count * WOTS_LEN;
        sk_eng.compress_counter_range(&[], t_wots_prf(pid, layer, gi_start, 0), &mut self.prf[..n_pairs]);
        if let (Some(rel), Some(dst)) = (capture_rel, captured_prf) {
            dst.copy_from_slice(&self.prf[rel * WOTS_PAIRS..(rel + 1) * WOTS_PAIRS]);
        }
        let (init_n, rem) = self.prf[..n_pairs].as_flattened().as_chunks::<N>();
        assert!(rem.is_empty());
        pub_eng.compress_chains_16_strided(init_n, t_wots_chain(layer, gi_start, 0, 0), 4, u32::from(WOTS_STEPS), &mut self.chains[..n_chains]);

        // 4-ary WOTS_OTK level 0: 64 -> 16 per leaf
        let n0 = count * 16;
        for i in 0..count {
            let gi = gi_start + (i as u32);
            for q in 0..16 {
                self.ctrs[i * 16 + q] = t_wots_otk(layer, gi, 0, q as u8);
            }
        }
        let (blk0, r0) = self.chains[..n_chains].as_flattened().as_chunks::<64>();
        assert!(r0.is_empty());
        pub_eng.compress_many_64(blk0, &self.ctrs[..n0], &mut self.otk_mid[..n0]);

        // level 1: 16 -> 4 per leaf
        let n1 = count * 4;
        for i in 0..count {
            let gi = gi_start + (i as u32);
            for q in 0..4 {
                self.ctrs[i * 4 + q] = t_wots_otk(layer, gi, 1, q as u8);
            }
        }
        let (blk1, r1) = self.otk_mid[..n0].as_flattened().as_chunks::<64>();
        assert!(r1.is_empty());
        pub_eng.compress_many_64(blk1, &self.ctrs[..n1], &mut self.otk_lvl1[..n1]);

        // level 2: 4 -> 1 per leaf
        for i in 0..count {
            let gi = gi_start + (i as u32);
            self.ctrs[i] = t_wots_otk(layer, gi, 2, 0);
        }
        let (blk2, r2) = self.otk_lvl1[..n1].as_flattened().as_chunks::<64>();
        assert!(r2.is_empty());
        pub_eng.compress_many_64(blk2, &self.ctrs[..count], leaves_out);
    }
}

/// Build a dynamic binary Merkle tree of height `H_TREE` (`<= 8`), returning `(root, auth_path, captured_prf)`
/// for target leaf `target_leaf`!
pub fn build_dyn_tree_and_auth<const H_TREE: usize>(
    pid: u8,
    sk_eng: &HashEngine,
    pub_eng: &HashEngine,
    pub_on_core: &HashEngine,
    layer: u8,
    tree: u32,
    target_leaf: usize,
    captured_prf: &mut [[u8; 32]; WOTS_PAIRS],
) -> ([u8; N], [[u8; N]; H_TREE]) {
    let n_leaves = 1usize << H_TREE;
    assert!(n_leaves <= 256);
    let gi_base = tree << H_TREE;
    let mut cur = [[0u8; N]; 256];

    TileScratch::with(|scratch| {
        let mut off = 0usize;
        while off < n_leaves {
            let take = (n_leaves - off).min(TileScratch::MAX_TILE);
            let cap = if target_leaf >= off && target_leaf < off + take { Some(target_leaf - off) } else { None };
            let cap_dst = if cap.is_some() { Some(&mut *captured_prf) } else { None };
            scratch.gen_leaves(pid, sk_eng, pub_eng, layer, gi_base + (off as u32), take, cap, cap_dst, &mut cur[off..off + take]);
            off += take;
        }
    });

    let mut sibs = [[0u8; N]; H_TREE];
    let mut idx = target_leaf;
    let mut width = n_leaves;
    let mut next = [[0u8; N]; 128];
    for h in 0..H_TREE {
        sibs[h] = cur[idx ^ 1];
        let parents = width / 2;
        let (pairs, rem) = cur[..width].as_flattened().as_chunks::<32>();
        assert!(rem.is_empty());
        let eng = if parents >= 32 { pub_eng } else { pub_on_core };
        eng.compress_many_32_seq(pairs, t_ht_node(layer, tree, (h + 1) as u8, 0), &mut next[..parents]);
        cur[..parents].copy_from_slice(&next[..parents]);
        width = parents;
        idx >>= 1;
    }
    (cur[0], sibs)
}

/// Build the cached top binary Merkle tree of height `H_TOP` (`13..=16`) in binary-heap layout
/// (`slots[1] = root`, `slots[(1 << (H_TOP - h)) + u]` = node `(h, u)` for `h = 1..=H_TOP`, total `1 << H_TOP` slots).
/// Also saves level `h = 0` leaves? No — we only need `h = 1..=H_TOP` plus `h = 0` sibling?
/// WAIT: storing `h = 1..=H_TOP` (total `2^H_TOP - 1` internal nodes = `1 << H_TOP` slots) means at Sign we only recompute
/// the 1 sibling WOTS leaf (`target ^ 1`, 245 comps) and read `H_TOP - 1` internal siblings straight from the cache —
/// IDENTICAL to `blincs-0x60`'s `TopCache`!
#[derive(Clone)]
pub struct TopCache {
    h_top: usize,
    nodes: Vec<[u8; N]>, // length `1 << h_top`: index 1 = root, index `(1 << (h_top - h)) + u` = (h, u)
}

impl TopCache {
    pub fn build(pid: u8, sk_eng: &HashEngine, pub_eng: &HashEngine, pub_on_core: &HashEngine, top_layer: u8, h_top: usize) -> Self {
        let n_leaves = 1usize << h_top;
        let mut nodes = vec![[0u8; N]; n_leaves];
        let tile = TileScratch::MAX_TILE; // 128 leaves -> 64 parents at h=1 -> 1 node at h=7
        let mut tile_leaves = [[0u8; N]; TileScratch::MAX_TILE];
        let mut buf_a = [[0u8; N]; TileScratch::MAX_TILE / 2];
        let mut buf_b = [[0u8; N]; TileScratch::MAX_TILE / 4];

        let n_tiles = n_leaves / tile;
        for t in 0..n_tiles {
            let gi_start = (t * tile) as u32;
            TileScratch::with(|scratch| {
                scratch.gen_leaves(pid, sk_eng, pub_eng, top_layer, gi_start, tile, None, None, &mut tile_leaves);
            });
            // Fold tile leaves (128 -> 64 -> 32 -> 16 -> 8 -> 4 -> 2 -> 1), storing EVERY h=1..=7 into `nodes`!
            let (p0, r0) = tile_leaves.as_flattened().as_chunks::<32>();
            assert!(r0.is_empty());
            pub_eng.compress_many_32_seq(p0, t_ht_node(top_layer, 0, 1, (t * 64) as u16), &mut buf_a);
            let dst1 = (1usize << (h_top - 1)) + t * 64;
            nodes[dst1..dst1 + 64].copy_from_slice(&buf_a);

            let mut width = 64usize;
            for h in 2..=7usize {
                let parents = width / 2;
                let (pairs, rem) = buf_a[..width].as_flattened().as_chunks::<32>();
                assert!(rem.is_empty());
                let eng = if parents >= 32 { pub_eng } else { pub_on_core };
                let u_base = t * parents;
                eng.compress_many_32_seq(pairs, t_ht_node(top_layer, 0, h as u8, u_base as u16), &mut buf_b[..parents]);
                let dst = (1usize << (h_top - h)) + u_base;
                nodes[dst..dst + parents].copy_from_slice(&buf_b[..parents]);
                buf_a[..parents].copy_from_slice(&buf_b[..parents]);
                width = parents;
            }
        }

        // Fold upper levels h = 8..=h_top directly in `nodes`!
        let mut tmp_in = vec![[0u8; 32]; n_tiles / 2];
        let mut tmp_out = vec![[0u8; N]; n_tiles / 2];
        for h in 8..=h_top {
            let parents = 1usize << (h_top - h);
            let child_base = 1usize << (h_top - h + 1);
            let parent_base = parents;
            for u in 0..parents {
                tmp_in[u][..N].copy_from_slice(&nodes[child_base + 2 * u]);
                tmp_in[u][N..].copy_from_slice(&nodes[child_base + 2 * u + 1]);
            }
            let eng = if parents >= 32 { pub_eng } else { pub_on_core };
            eng.compress_many_32_seq(&tmp_in[..parents], t_ht_node(top_layer, 0, h as u8, 0), &mut tmp_out[..parents]);
            nodes[parent_base..parent_base + parents].copy_from_slice(&tmp_out[..parents]);
        }

        Self { h_top, nodes }
    }

    #[inline]
    pub fn root(&self) -> [u8; N] {
        self.nodes[1]
    }

    #[inline]
    pub fn node(&self, h: usize, u: usize) -> [u8; N] {
        self.nodes[(1usize << (self.h_top - h)) + u]
    }

    /// Extract top-layer auth path (`H_TOP` siblings) and checkpoint `top_mid` at `top_low_h`.
    /// Computes the single `h = 0` sibling leaf `(leaf_idx ^ 1)` on the fly (same as `0x60`!).
    pub fn auth_and_mid(
        &self,
        pid: u8,
        sk_on_core: &HashEngine,
        pub_on_core: &HashEngine,
        top_layer: u8,
        leaf_idx: usize,
        top_low_h: usize,
        sibs_out: &mut [[u8; N]],
    ) -> [u8; N] {
        assert_eq!(sibs_out.len(), self.h_top);
        // h = 0 sibling: 1 single WOTS PK (245 comps)
        let sib0_gi = (leaf_idx ^ 1) as u32;
        sibs_out[0] = wots_pk_single(pid, sk_on_core, pub_on_core, top_layer, sib0_gi);
        for h in 1..self.h_top {
            let u = (leaf_idx >> h) ^ 1;
            sibs_out[h] = self.node(h, u);
        }
        self.node(top_low_h, leaf_idx >> top_low_h)
    }
}

/// Compute a single WOTS public key (used once per Sign for top-layer `h = 0` sibling).
pub fn wots_pk_single(pid: u8, sk_eng: &HashEngine, pub_eng: &HashEngine, layer: u8, gi: u32) -> [u8; N] {
    let mut prf = [[0u8; 32]; WOTS_PAIRS];
    sk_eng.compress_counter_range(&[], t_wots_prf(pid, layer, gi, 0), &mut prf);
    let (init64, rem) = prf.as_flattened().as_chunks::<N>();
    assert!(rem.is_empty());
    let mut pk64 = [[0u8; N]; WOTS_LEN];
    pub_eng.compress_chains_16_strided(init64, t_wots_chain(layer, gi, 0, 0), 4, u32::from(WOTS_STEPS), &mut pk64);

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

/// Sign `D` WOTS layers in one bulk pass (bucketed by step count `1, 2, 3`).
pub fn wots_sign_all<const D: usize>(
    pid: u8,
    sk_on_core: &HashEngine,
    bulk: &HashEngine,
    on_core: &HashEngine,
    gis: [u32; D],
    vals: [[u8; N]; D],
    dyn_prfs: &[[[u8; 32]; WOTS_PAIRS]], // length D - 1
    wots_out: &mut [[[u8; N]; WOTS_LEN]; D],
) -> [u32; D] {
    assert_eq!(dyn_prfs.len(), D - 1);
    let mut prf_top = [[0u8; 32]; WOTS_PAIRS];
    sk_on_core.compress_counter_range(&[], t_wots_prf(pid, (D - 1) as u8, gis[D - 1], 0), &mut prf_top);

    let mut ctr_w = [0u32; D];
    let mut digits = [[0u8; WOTS_LEN]; D];
    for l in 0..D {
        let (cw, d) = find_wots_counter(bulk, l as u8, gis[l], &vals[l]);
        ctr_w[l] = cw;
        digits[l] = d;
    }

    let mut in_b = [[[0u8; N]; 256]; 3];
    let mut ctr_b = [[0u64; 256]; 3];
    let mut pos_b = [[(0usize, 0usize); 256]; 3];
    let mut len_b = [0usize; 3];

    for l in 0..D {
        let prf_layer: &[[u8; 32]; WOTS_PAIRS] = if l < D - 1 { &dyn_prfs[l] } else { &prf_top };
        let l_u8 = l as u8;
        let gi = gis[l];
        for (p, pair) in prf_layer.iter().enumerate() {
            for half in 0..2 {
                let c = 2 * p + half;
                let mut init = [0u8; N];
                init.copy_from_slice(&pair[half * N..(half + 1) * N]);
                let steps = usize::from(WOTS_STEPS - digits[l][c]);
                if steps == 0 {
                    wots_out[l][c] = init;
                } else {
                    let b = steps - 1;
                    let idx = len_b[b];
                    in_b[b][idx] = init;
                    ctr_b[b][idx] = t_wots_chain(l_u8, gi, c as u8, 0);
                    pos_b[b][idx] = (l, c);
                    len_b[b] = idx + 1;
                }
            }
        }
    }

    let mut out_b = [[0u8; N]; 256];
    for b in 0..3 {
        let n = len_b[b];
        if n > 0 {
            let eng = if n >= 32 { bulk } else { on_core };
            eng.compress_chains_16(&in_b[b][..n], &ctr_b[b][..n], (b + 1) as u32, &mut out_b[..n]);
            for i in 0..n {
                let (l, c) = pos_b[b][i];
                wots_out[l][c] = out_b[i];
            }
        }
    }
    ctr_w
}

/// Verify `D` WOTS layers (flat 3-wave chain finish + 4-ary `WOTS_OTK`), returning `D` reconstructed HT leaves.
pub fn verify_wots_all<const D: usize>(
    pub_eng: &HashEngine,
    gis: &[u32; D],
    digits: &[[u8; WOTS_LEN]; D],
    wots_wire: &[u8],
) -> [[u8; N]; D] {
    assert_eq!(wots_wire.len(), D * WOTS_LAYER_LEN);
    let mut endpoints = [[[0u8; N]; WOTS_LEN]; D];

    // Stack-allocated buckets (zero heap allocation in Verify!)
    let mut in_b = [[[0u8; N]; 256]; 3];
    let mut ctr_b = [[0u64; 256]; 3];
    let mut pos_b = [[(0u8, 0u8); 256]; 3];
    let mut len_b = [0usize; 3];

    for l in 0..D {
        let gi = gis[l];
        let base_off = l * WOTS_LAYER_LEN;
        for c in 0..WOTS_LEN {
            let mut elem = [0u8; N];
            let off = base_off + c * N;
            elem.copy_from_slice(&wots_wire[off..off + N]);
            let d = digits[l][c];
            if d == 0 {
                endpoints[l][c] = elem;
            } else {
                let start_step = WOTS_STEPS - d;
                let b = usize::from(d - 1);
                let idx = len_b[b];
                in_b[b][idx] = elem;
                ctr_b[b][idx] = t_wots_chain(l as u8, gi, c as u8, start_step);
                pos_b[b][idx] = (l as u8, c as u8);
                len_b[b] = idx + 1;
            }
        }
    }

    let mut out_tmp = [[0u8; N]; 256];
    for b in 0..3 {
        let n = len_b[b];
        if n > 0 {
            pub_eng.compress_chains_16(&in_b[b][..n], &ctr_b[b][..n], (b + 1) as u32, &mut out_tmp[..n]);
            for i in 0..n {
                let (l, c) = pos_b[b][i];
                endpoints[usize::from(l)][usize::from(c)] = out_tmp[i];
            }
        }
    }

    // 4-ary WOTS_OTK across all D layers at once: D*16 -> D*4 -> D
    let mut otk0_in = [[0u8; 64]; 64]; // D <= 4 -> D*16 <= 64
    let mut otk0_ctr = [0u64; 64];
    let mut otk0_out = [[0u8; N]; 64];
    for l in 0..D {
        let gi = gis[l];
        for q in 0..16 {
            let slot = l * 16 + q;
            for k in 0..4 {
                otk0_in[slot][k * N..(k + 1) * N].copy_from_slice(&endpoints[l][4 * q + k]);
            }
            otk0_ctr[slot] = t_wots_otk(l as u8, gi, 0, q as u8);
        }
    }
    pub_eng.compress_many_64(&otk0_in[..D * 16], &otk0_ctr[..D * 16], &mut otk0_out[..D * 16]);

    let mut otk1_in = [[0u8; 64]; 16];
    let mut otk1_ctr = [0u64; 16];
    let mut otk1_out = [[0u8; N]; 16];
    for l in 0..D {
        let gi = gis[l];
        for q in 0..4 {
            let slot = l * 4 + q;
            for k in 0..4 {
                otk1_in[slot][k * N..(k + 1) * N].copy_from_slice(&otk0_out[l * 16 + 4 * q + k]);
            }
            otk1_ctr[slot] = t_wots_otk(l as u8, gi, 1, q as u8);
        }
    }
    pub_eng.compress_many_64(&otk1_in[..D * 4], &otk1_ctr[..D * 4], &mut otk1_out[..D * 4]);

    let mut otk2_in = [[0u8; 64]; 4];
    let mut otk2_ctr = [0u64; 4];
    let mut leaves = [[0u8; N]; D];
    for l in 0..D {
        for k in 0..4 {
            otk2_in[l][k * N..(k + 1) * N].copy_from_slice(&otk1_out[l * 4 + k]);
        }
        otk2_ctr[l] = t_wots_otk(l as u8, gis[l], 2, 0);
    }
    pub_eng.compress_many_64(&otk2_in[..D], &otk2_ctr[..D], &mut leaves);
    leaves
}
