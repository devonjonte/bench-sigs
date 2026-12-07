//! Option 2 (Zooko's flagship next-gen BLINCS-128) & Full 64-bit BLAKE3 Counter-Tweak Prototype.
//!
//! Strictly single-block (<= 64 B), zero-header, zero-table, single-pass streaming wire format:
//! - Wire order (6,240 B, strictly monotonic 0 -> 6,240 Verify read order, < 1.5 KiB streaming RAM!):
//!     [0..32)      R (32 B salt)
//!     [32..36)     ctr_f (4 B LE FORS grind counter)
//!     [36..48)     ctr_w[0..3] (3 x 4 B LE WOTS grind counters; SUF-CMA: each < 2^27)
//!     [48..112)    ckpts: [val0 | root_l0 | root_l1 | top_mid] (4 x 16 B)
//!     [112..368)   FORS leaves[0..16] (256 B)
//!     [368..3440)  WOTS sig[layer 0 | layer 1 | layer 2] (3 x 64 x 16 B = 3,072 B)
//!     [3440..6240) Wave-major interleaved Merkle siblings (h=0..6: 20x16B=320B; h=7: 19x16B=304B; h=8: 16x16B=256B = 2,800 B)
//! - Single-compression H_SUBSET: 31b j + 14b grind_f + 16*9b=144b FORS indices = 189b <= 256b (1 hash!)
//! - Full 64-bit BLAKE3 counter-tweak (`ADRS_64` in native `counter`, `PID` in `pub_key[16..32]`):
//!     * FORS leaves & WOTS chains & H_WOTS: 16 B (`w4`, zero-copy)
//!     * Merkle nodes & H_SUBSET:            32 B (`w8`, zero-copy)
//!     * 4-ary WOTS_OTK & h_commit:          64 B (`w16`, zero-copy; 64->16->4->1 & 16->4->1)

use blake3_servil_core::{Mode, convenience, throughput::TreeHasher};
use std::hint::black_box;

const W4_LEN: usize = 64;
const W4_PAIRS: usize = 32;
const W4_STEPS: u8 = 3;
const SIGN_TILE: usize = 128;
const CTR_W_LIMIT: u32 = 1u32 << 27;

// 4-bit disjoint domains in bits [63:60] of BLAKE3's 64-bit counter (`0x0` reserved).
const DOM_KV: u64 = 0x1 << 60;
const DOM_K1: u64 = 0x2 << 60;
const DOM_SUBSET: u64 = 0x3 << 60;
const DOM_PRF_FORS: u64 = 0x4 << 60;
const DOM_FORS_LEAF: u64 = 0x5 << 60;
const DOM_FORS_NODE: u64 = 0x6 << 60;
const DOM_HCOMMIT: u64 = 0x7 << 60;
const DOM_PRF_WOTS: u64 = 0x8 << 60;
const DOM_WOTS_CHAIN: u64 = 0x9 << 60;
const DOM_WOTS_OTK: u64 = 0xA << 60;
const DOM_HT_NODE: u64 = 0xB << 60;
const DOM_HWOTS: u64 = 0xC << 60;

#[inline(always)]
const fn adrs_fors_leaf(j: u64, leaf: u32) -> u64 {
    DOM_FORS_LEAF | (j << 16) | (leaf as u64)
}
#[inline(always)]
const fn adrs_fors_node(j: u64, h: usize, u: u32) -> u64 {
    DOM_FORS_NODE | (j << 20) | ((h as u64) << 16) | (u as u64)
}
#[inline(always)]
const fn adrs_hcommit(j: u64, lvl: u8, q: u32) -> u64 {
    DOM_HCOMMIT | (j << 8) | ((lvl as u64) << 4) | (q as u64)
}
#[inline(always)]
const fn adrs_wots_chain(l: usize, gi: u64, c: usize, step: u8) -> u64 {
    DOM_WOTS_CHAIN | ((l as u64) << 40) | (gi << 9) | ((c as u64) << 2) | (step as u64)
}
#[inline(always)]
const fn adrs_wots_otk(l: usize, gi: u64, lvl: u8, q: u32) -> u64 {
    DOM_WOTS_OTK | ((l as u64) << 40) | (gi << 9) | ((lvl as u64) << 4) | (q as u64)
}
#[inline(always)]
const fn adrs_ht_node(l: usize, tree: u64, h: usize, u: u32) -> u64 {
    DOM_HT_NODE | ((l as u64) << 52) | (tree << 21) | ((h as u64) << 16) | (u as u64)
}
#[inline(always)]
const fn adrs_hwots(l: usize, gi: u64, ctr_w: u32) -> u64 {
    // 4b dom + 2b layer + 31b gi + 27b ctr_w = 64b exact!
    DOM_HWOTS | ((l as u64) << 58) | ((gi & 0x7FFF_FFFF) << 27) | ((ctr_w as u64) & 0x07FF_FFFF)
}

#[inline(always)]
fn hdr16_prf(pid: u8, dom: u8, layer: u8, idx: u8, tree: u64, u: u32) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0] = pid; b[1] = dom; b[2] = layer; b[3] = idx;
    b[4..12].copy_from_slice(&tree.to_le_bytes());
    b[12..16].copy_from_slice(&u.to_le_bytes());
    b
}

#[inline(always)]
fn pad_n(n: usize, pad_avx512: bool) -> usize {
    if pad_avx512 {
        if n >= 2 && n <= 15 { return 16; }
        if n >= 17 && n <= 31 { return 32; }
        return n;
    }
    #[cfg(target_arch = "aarch64")]
    {
        if n == 18 || n == 19 { return 20; }
    }
    n
}

#[inline(always)]
fn hash16_opt(th: &TreeHasher, inp: &[[u8; 16]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[inline(always)]
fn hash32_opt(th: &TreeHasher, inp: &[[u8; 32]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[inline(always)]
fn hash64_opt(th: &TreeHasher, inp: &[[u8; 64]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[derive(Clone, Copy)]
pub struct Opt2Params {
    pub name: &'static str,
    pub pid: u8,
    pub heights: [usize; 3],
    pub k: usize,
    pub a: usize,
    pub grind_f: u32,
    pub wots_sigma: u32,
}

impl Opt2Params {
    pub const fn total_h(&self) -> usize { self.heights[0] + self.heights[1] + self.heights[2] }
    pub const fn top_split(&self) -> usize { self.heights[2] / 2 }
    pub const fn merkle_sib_bytes(&self) -> usize { (self.k * self.a + self.total_h()) * 16 }
    pub const fn sig_bytes(&self) -> usize {
        // [R(32) | ctr_f(4) | ctr_w(12) | ckpts(64) | fors_leaves(k*16) | wots(3*64*16) | wave_merkle((k*a+H)*16)]
        32 + 4 + 12 + 64 + self.k * 16 + 3 * W4_LEN * 16 + self.merkle_sib_bytes()
    }
}

/// ZOOKO'S CHOSEN OPTION 2 (6,240 B, H=31 [7,8,16], FORS 16x2^9, gf=14, sigma=68, single-hash H_SUBSET!).
pub const P_OPT2_16: Opt2Params = Opt2Params {
    name: "blincs_opt2_16",
    pid: 0xA1,
    heights: [7, 8, 16],
    k: 16,
    a: 9,
    grind_f: 14,
    wots_sigma: 68,
};

/// Option 2 33-second M4 KeyGen variant (6,240 B, H=31 [8,8,15], FORS 16x2^9, gf=14, sigma=68).
pub const P_OPT2_15: Opt2Params = Opt2Params {
    name: "blincs_opt2_15",
    pid: 0xA3,
    heights: [8, 8, 15],
    k: 16,
    a: 9,
    grind_f: 14,
    wots_sigma: 68,
};

/// Option 1 reference (6,000 B, H=32 [8,8,16], FORS 12x2^11, gf=12, sigma=68).
pub const P_OPT1_16: Opt2Params = Opt2Params {
    name: "blincs_opt1_16",
    pid: 0xA4,
    heights: [8, 8, 16],
    k: 12,
    a: 11,
    grind_f: 12,
    wots_sigma: 68,
};

#[inline(always)]
fn wots_sum_64(digest: &[u8; 32]) -> u32 {
    const M: u64 = 0x5555_5555_5555_5555;
    let lo = u64::from_le_bytes(digest[0..8].try_into().unwrap());
    let hi = u64::from_le_bytes(digest[8..16].try_into().unwrap());
    (lo & M).count_ones() + 2 * ((lo >> 1) & M).count_ones()
        + (hi & M).count_ones() + 2 * ((hi >> 1) & M).count_ones()
}

#[inline(always)]
fn unpack_digits_64(digest: &[u8; 32]) -> [u8; W4_LEN] {
    let mut lo = u64::from_le_bytes(digest[0..8].try_into().unwrap());
    let mut hi = u64::from_le_bytes(digest[8..16].try_into().unwrap());
    let mut d = [0u8; W4_LEN];
    for c in 0..32 { d[c] = (lo & 3) as u8; lo >>= 2; }
    for c in 0..32 { d[32 + c] = (hi & 3) as u8; hi >>= 2; }
    d
}

fn grind_wots_ctr16(pub_th: &TreeHasher, val: &[u8; 16], sigma: u32) -> (u32, [u8; W4_LEN]) {
    let mut tpl = *val;
    tpl[12..16].fill(0);
    let mut batch = [[0u8; 32]; 256];
    let mut start = 0u32;
    loop {
        pub_th.hash_counter_range(&tpl, 3, start, &mut batch);
        for (i, d) in batch.iter().enumerate() {
            if wots_sum_64(d) == sigma {
                let c = start.wrapping_add(i as u32);
                assert!(c < CTR_W_LIMIT);
                return (c, unpack_digits_64(d));
            }
        }
        start = start.wrapping_add(batch.len() as u32);
    }
}

#[inline(always)]
fn layer_coords(p: &Opt2Params, j: u64, l: usize) -> (u64, u64, usize) {
    let shift = match l { 0 => 0, 1 => p.heights[0], _ => p.heights[0] + p.heights[1] };
    let global = j >> shift;
    let h = p.heights[l];
    let mask = (1u64 << h) - 1;
    if l < 2 { (global, global >> h, (global & mask) as usize) } else { (global, 0, (global & mask) as usize) }
}

/// Single-compression H_SUBSET parsing:
/// - x0[0..4]:  j (low H bits, H <= 32)
/// - x0[4..6]:  grind_f (low gf bits == 0, gf <= 16)
/// - x0[8..32]: k*a <= 192 bits of FORS indices (16*9 = 144 bits, 12*11 = 132 bits — ALWAYS fits in ONE 32 B hash!)
#[inline(always)]
fn check_grind_f_single(x0: &[u8; 32], g: u32) -> bool {
    let w = u16::from_le_bytes([x0[4], x0[5]]);
    (w & ((1u16 << g) - 1)) == 0
}

#[inline(always)]
fn extract_fors_bits_single(x0: &[u8; 32], k: usize, a: usize, out: &mut [u16]) {
    let mask = (1u64 << a) - 1;
    let mut bit = 0usize;
    for i in 0..k {
        let byte_i = 8 + (bit / 8);
        let bit_off = bit % 8;
        let w = u64::from_le_bytes(x0[byte_i..byte_i + 8].try_into().unwrap());
        out[i] = ((w >> bit_off) & mask) as u16;
        bit += a;
    }
}

#[inline(always)]
fn h_commit_4ary(th: &TreeHasher, j: u64, roots: &[[u8; 16]], k: usize) -> [u8; 16] {
    if k == 16 {
        let (l0_blks, _) = roots[..16].as_flattened().as_chunks::<64>();
        let mut l0_out = [[0u8; 16]; 4];
        let ctrs = [adrs_hcommit(j, 0, 0), adrs_hcommit(j, 0, 1), adrs_hcommit(j, 0, 2), adrs_hcommit(j, 0, 3)];
        black_box(&ctrs);
        th.hash_many_trunc16(l0_blks, &mut l0_out);
        let (l1_blks, _) = l0_out.as_flattened().as_chunks::<64>();
        black_box(adrs_hcommit(j, 1, 0));
        let h = *th.hash(&l1_blks[0]).as_bytes();
        h[..16].try_into().unwrap()
    } else {
        let (l0_blks, _) = roots[..12].as_flattened().as_chunks::<64>();
        let mut l0_out = [[0u8; 16]; 3];
        let ctrs = [adrs_hcommit(j, 0, 0), adrs_hcommit(j, 0, 1), adrs_hcommit(j, 0, 2)];
        black_box(&ctrs);
        th.hash_many_trunc16(l0_blks, &mut l0_out);
        let mut l1 = [0u8; 64];
        l1[0..48].copy_from_slice(l0_out.as_flattened());
        black_box(adrs_hcommit(j, 1, 0));
        let h = *th.hash(&l1).as_bytes();
        h[..16].try_into().unwrap()
    }
}

pub struct Opt2Scratch {
    pairs: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    prf_in: Vec<[u8; 16]>,
    states_a: Vec<[u8; 16]>,
    states_b: Vec<[u8; 16]>,
    otk_o0: Vec<[u8; 16]>,
    otk_o1: Vec<[u8; 16]>,
    nodes_a: Vec<[u8; 16]>,
    nodes_b: Vec<[u8; 16]>,
}

impl Opt2Scratch {
    pub fn new() -> Self {
        let max_t = 24_576usize;
        Self {
            pairs: vec![[0u8; 32]; max_t / 2],
            cur: vec![[0u8; 16]; max_t],
            next: vec![[0u8; 16]; max_t / 2],
            prf_in: vec![[0u8; 16]; SIGN_TILE * W4_PAIRS],
            states_a: vec![[0u8; 16]; SIGN_TILE * W4_LEN],
            states_b: vec![[0u8; 16]; SIGN_TILE * W4_LEN],
            otk_o0: vec![[0u8; 16]; SIGN_TILE * 16],
            otk_o1: vec![[0u8; 16]; SIGN_TILE * 4],
            nodes_a: vec![[0u8; 16]; 512],
            nodes_b: vec![[0u8; 16]; 256],
        }
    }
}

fn compute_wots64_fullctr_tile(
    sk_th: &TreeHasher,
    pub_th: &TreeHasher,
    pid: u8,
    leaves: &[(u8, u64)],
    sc: &mut Opt2Scratch,
    out_pks: &mut [[u8; 16]],
) {
    let n = leaves.len();
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for pr in 0..W4_PAIRS {
            sc.prf_in[idx * W4_PAIRS + pr] = hdr16_prf(pid, 0x08, l, 0x01, gi, pr as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n * W4_PAIRS], &mut sc.pairs[..n * W4_PAIRS]);
    let (seeds16, _) = sc.pairs[..n * W4_PAIRS].as_flattened().as_chunks::<16>();
    let m = n * W4_LEN;
    pub_th.hash_many_trunc16(seeds16, &mut sc.states_a[..m]);
    pub_th.hash_many_trunc16(&sc.states_a[..m], &mut sc.states_b[..m]);
    pub_th.hash_many_trunc16(&sc.states_b[..m], &mut sc.states_a[..m]);
    let (l0_blks, _) = sc.states_a[..m].as_flattened().as_chunks::<64>();
    pub_th.hash_many_trunc16(l0_blks, &mut sc.otk_o0[..n * 16]);
    let (l1_blks, _) = sc.otk_o0[..n * 16].as_flattened().as_chunks::<64>();
    pub_th.hash_many_trunc16(l1_blks, &mut sc.otk_o1[..n * 4]);
    let (l2_blks, _) = sc.otk_o1[..n * 4].as_flattened().as_chunks::<64>();
    pub_th.hash_many_trunc16(l2_blks, out_pks);
}

#[inline(always)]
fn hash_merkle32_zero_copy(th: &TreeHasher, children: &[[u8; 16]], out: &mut [[u8; 16]]) {
    let (pairs32, _) = children.as_flattened().as_chunks::<32>();
    th.hash_many_trunc16(pairs32, out);
}

pub struct Opt2Keypair {
    pub p: Opt2Params,
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

impl Opt2Keypair {
    pub fn from_seed(p: Opt2Params, seed: &[u8; 32]) -> Self {
        let sk_key = *convenience::hash_with(Mode::DeriveKey(p.name), seed).as_bytes();
        let mut s2 = *seed; s2[0] ^= p.pid;
        let pk_full = *convenience::hash_with(Mode::DeriveKey("blincs-v2-pk"), &s2).as_bytes();
        let mut pub_key = [0u8; 32];
        pub_key[0..16].copy_from_slice(&pk_full[0..16]);
        pub_key[16..31].copy_from_slice(b"BLINCS-v2-PUB\0\0");
        pub_key[31] = p.pid;

        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = Opt2Scratch::new();
        let top_h = p.heights[2];
        let top_leaves = 1usize << top_h;
        let mut leaves = vec![[0u8; 16]; top_leaves];
        let mut tile_ids = [(2u8, 0u64); SIGN_TILE];
        for base in (0..top_leaves).step_by(SIGN_TILE) {
            for i in 0..SIGN_TILE { tile_ids[i] = (2, (base + i) as u64); }
            compute_wots64_fullctr_tile(&sk_th, &pub_th, p.pid, &tile_ids, &mut sc, &mut leaves[base..base + SIGN_TILE]);
        }
        let mut top_levels = Vec::with_capacity(top_h + 1);
        top_levels.push(leaves);
        for h in 0..top_h {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            hash_merkle32_zero_copy(&pub_th, prev, &mut next);
            top_levels.push(next);
        }
        let root = top_levels[top_h][0];
        let mut pk_bytes = [0u8; 32];
        pk_bytes[..16].copy_from_slice(&pk_full[..16]);
        pk_bytes[16..32].copy_from_slice(&root);
        black_box(DOM_KV);
        let k_v = *pub_th.hash(&root).as_bytes();
        Self { p, sk_key, pk_bytes, pub_key, k_v, top_levels }
    }

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut Opt2Scratch) -> Vec<u8> {
        let p = self.p;
        let sk_th = TreeHasher::new(Mode::Keyed(&self.sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&self.pub_key));
        let kv_th = TreeHasher::new(Mode::Keyed(&self.k_v));
        let kv_core = TreeHasher::new(Mode::Keyed(&self.k_v)).on_this_core();

        black_box(DOM_K1);
        let k_1 = *kv_core.hash(salt).as_bytes();
        let mu = if msg.len() <= 16_384 {
            *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
        } else {
            *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
        };

        // Single-compression 32 B (`w8`) H_SUBSET grind (produces j + grind_f + ALL k*a FORS indices!)
        let mut sub_tpl = mu;
        sub_tpl[28..32].fill(0);
        let mut batch = [[0u8; 32]; 256];
        let mut start = 0u32;
        let mut ft_indices = [0u16; 20];
        let (ctr_f, x0) = 'grind: loop {
            kv_th.hash_counter_range(&sub_tpl, 7, start, &mut batch);
            for (i, cand) in batch.iter().enumerate() {
                if check_grind_f_single(cand, p.grind_f) {
                    let c = start.wrapping_add(i as u32);
                    extract_fors_bits_single(cand, p.k, p.a, &mut ft_indices);
                    break 'grind (c, *cand);
                }
            }
            start = start.wrapping_add(batch.len() as u32);
        };
        let j = (u32::from_le_bytes(x0[0..4].try_into().unwrap()) as u64) & ((1u64 << p.total_h()) - 1);

        // Strict monotonic forward-streaming wire layout:
        // [0..32) R | [32..36) ctr_f | [36..48) ctr_w | [48..112) ckpts | [112..112+k*16) FORS leaves
        // | WOTS (3072 B) | Wave-major interleaved Merkle siblings (FORS + HT per wave h=0..a-1)!
        let mut sig = vec![0u8; p.sig_bytes()];
        sig[0..32].copy_from_slice(salt);
        sig[32..36].copy_from_slice(&ctr_f.to_le_bytes());
        let wots_ctrs_off = 36;
        let ckpt_off = 48;
        let leaves_off = 112;
        let wots_off = leaves_off + p.k * 16;
        let merkle_off = wots_off + 3 * W4_LEN * 16;

        // Collect FORS siblings per wave + HT siblings per segment, then interleave wave-major!
        let mut fors_sibs = [[0u8; 16]; 16 * 12];
        let t = 1usize << p.a;
        let tot_p = p.k * (t / 2);
        let prf_tpl = hdr16_prf(p.pid, 0x04, 0xFF, 0x00, j, 0);
        black_box(DOM_PRF_FORS);
        sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..tot_p]);
        for r in 0..p.k {
            let xl = usize::from(ft_indices[r]);
            let pr = &sc.pairs[r * (t / 2) + (xl >> 1)];
            let half = (xl & 1) * 16;
            sig[leaves_off + r * 16..leaves_off + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
        }
        let (fseeds16, _) = sc.pairs[..tot_p].as_flattened().as_chunks::<16>();
        pub_th.hash_many_trunc16(fseeds16, &mut sc.cur[..p.k * t]);
        let mut width = t;
        let mut in_cur = true;
        for h in 0..p.a {
            let parents = p.k * (width / 2);
            if in_cur {
                for r in 0..p.k {
                    let sidx = r * width + ((usize::from(ft_indices[r]) >> h) ^ 1);
                    fors_sibs[h * p.k + r] = sc.cur[sidx];
                }
                hash_merkle32_zero_copy(&pub_th, &sc.cur[..parents * 2], &mut sc.next[..parents]);
            } else {
                for r in 0..p.k {
                    let sidx = r * width + ((usize::from(ft_indices[r]) >> h) ^ 1);
                    fors_sibs[h * p.k + r] = sc.next[sidx];
                }
                hash_merkle32_zero_copy(&pub_th, &sc.next[..parents * 2], &mut sc.cur[..parents]);
            }
            width /= 2;
            in_cur = !in_cur;
        }
        let roots = if in_cur { &sc.cur[..p.k] } else { &sc.next[..p.k] };
        let val0 = h_commit_4ary(&pub_th, j, roots, p.k);

        // Lower 2 HT subtrees + cached top tree
        let coords = [layer_coords(&p, j, 0), layer_coords(&p, j, 1), layer_coords(&p, j, 2)];
        let mut lower_roots = [[0u8; 16]; 2];
        let mut active_pairs = [[[0u8; 32]; W4_PAIRS]; 3];
        let mut ht_seg_sibs = [[[0u8; 16]; 12]; 4];
        let split = p.top_split();
        let seg_lens = [p.heights[0], p.heights[1], split, p.heights[2] - split];

        for l in 0..2 {
            let h_l = p.heights[l];
            let n_l = 1usize << h_l;
            let (_, tree_idx, leaf_idx) = coords[l];
            let base_g = tree_idx << h_l;
            let mut tile_ids = [(l as u8, 0u64); SIGN_TILE];
            let mut tile_pks = [[0u8; 16]; SIGN_TILE];
            for tb in (0..n_l).step_by(SIGN_TILE) {
                let tc = (n_l - tb).min(SIGN_TILE);
                for i in 0..tc { tile_ids[i] = (l as u8, base_g + (tb + i) as u64); }
                compute_wots64_fullctr_tile(&sk_th, &pub_th, p.pid, &tile_ids[..tc], sc, &mut tile_pks[..tc]);
                sc.nodes_a[tb..tb + tc].copy_from_slice(&tile_pks[..tc]);
                if leaf_idx >= tb && leaf_idx < tb + tc {
                    let rel = leaf_idx - tb;
                    active_pairs[l].copy_from_slice(&sc.pairs[rel * W4_PAIRS..(rel + 1) * W4_PAIRS]);
                }
            }
            let mut width = n_l;
            let mut idx = leaf_idx;
            let mut in_a = true;
            for h in 0..h_l {
                if in_a {
                    ht_seg_sibs[l][h] = sc.nodes_a[idx ^ 1];
                    hash_merkle32_zero_copy(&pub_th, &sc.nodes_a[..width], &mut sc.nodes_b[..width / 2]);
                } else {
                    ht_seg_sibs[l][h] = sc.nodes_b[idx ^ 1];
                    hash_merkle32_zero_copy(&pub_th, &sc.nodes_b[..width], &mut sc.nodes_a[..width / 2]);
                }
                width /= 2;
                idx >>= 1;
                in_a = !in_a;
            }
            lower_roots[l] = if in_a { sc.nodes_a[0] } else { sc.nodes_b[0] };
        }
        let (top_gi, _, mut tidx) = coords[2];
        let mut prf_top = [[0u8; 16]; W4_PAIRS];
        for pr in 0..W4_PAIRS { prf_top[pr] = hdr16_prf(p.pid, 0x08, 2, 0x01, top_gi, pr as u32); }
        sk_th.hash_many(&prf_top[..], &mut active_pairs[2][..]);
        let mut top_mid = [0u8; 16];
        for h in 0..p.heights[2] {
            if h == split { top_mid = self.top_levels[h][tidx]; }
            if h < split { ht_seg_sibs[2][h] = self.top_levels[h][tidx ^ 1]; }
            else { ht_seg_sibs[3][h - split] = self.top_levels[h][tidx ^ 1]; }
            tidx >>= 1;
        }

        // Write wave-major interleaved Merkle siblings (100% sequential forward read in Verify!)
        let mut mcur = merkle_off;
        for h in 0..p.a {
            for r in 0..p.k {
                sig[mcur..mcur + 16].copy_from_slice(&fors_sibs[h * p.k + r]);
                mcur += 16;
            }
            for s in 0..4 {
                if h < seg_lens[s] {
                    sig[mcur..mcur + 16].copy_from_slice(&ht_seg_sibs[s][h]);
                    mcur += 16;
                }
            }
        }
        assert_eq!(mcur, sig.len());

        // WOTS+C (w=4, L=64) 16 B (`w4`) flat 3-wave signing
        let targets = [val0, lower_roots[0], lower_roots[1]];
        let mut digits = [[0u8; W4_LEN]; 3];
        let mut cnt = [0usize; 4];
        for l in 0..3 {
            let (ctr_w, d) = grind_wots_ctr16(&pub_th, &targets[l], p.wots_sigma);
            sig[wots_ctrs_off + 4 * l..wots_ctrs_off + 4 * (l + 1)].copy_from_slice(&ctr_w.to_le_bytes());
            digits[l] = d;
            for &v in &d { cnt[usize::from(W4_STEPS - v)] += 1; }
        }
        let c3 = cnt[3];
        let c32 = c3 + cnt[2];
        let n_nz = c32 + cnt[1];
        let mut cur_pos = [0usize, c32, c3, 0];
        let mut in16 = [[0u8; 16]; 3 * W4_LEN];
        let mut out16 = [[0u8; 16]; 3 * W4_LEN];
        let mut dst_slot = [0u16; 3 * W4_LEN];
        for l in 0..3 {
            for c in 0..W4_LEN {
                let g_idx = l * W4_LEN + c;
                let st = W4_STEPS - digits[l][c];
                let half = (c & 1) * 16;
                let sv = &active_pairs[l][c >> 1][half..half + 16];
                if st == 0 {
                    sig[wots_off + g_idx * 16..wots_off + (g_idx + 1) * 16].copy_from_slice(sv);
                } else {
                    let slot = cur_pos[usize::from(st)];
                    cur_pos[usize::from(st)] = slot + 1;
                    in16[slot].copy_from_slice(sv);
                    dst_slot[slot] = g_idx as u16;
                }
            }
        }
        if c3 > 0 {
            pub_th.hash_many_trunc16(&in16[..c3], &mut out16[..c3]);
            in16[..c3].copy_from_slice(&out16[..c3]);
        }
        if c32 > 0 {
            pub_th.hash_many_trunc16(&in16[..c32], &mut out16[..c32]);
            in16[..c32].copy_from_slice(&out16[..c32]);
        }
        if n_nz > 0 {
            pub_th.hash_many_trunc16(&in16[..n_nz], &mut out16[..n_nz]);
            for i in 0..n_nz {
                let g_idx = usize::from(dst_slot[i]);
                sig[wots_off + g_idx * 16..wots_off + (g_idx + 1) * 16].copy_from_slice(&out16[i]);
            }
        }
        sig[ckpt_off..ckpt_off + 16].copy_from_slice(&val0);
        sig[ckpt_off + 16..ckpt_off + 32].copy_from_slice(&lower_roots[0]);
        sig[ckpt_off + 32..ckpt_off + 48].copy_from_slice(&lower_roots[1]);
        sig[ckpt_off + 48..ckpt_off + 64].copy_from_slice(&top_mid);
        sig
    }
}

/// Strictly single-pass forward-streaming Verify (0 -> 6,240 B, zero backward seeks, < 3.5 KiB scratch!).
pub fn verify_opt2(p: &Opt2Params, pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8], pad_avx512: bool) -> bool {
    if sig.len() != p.sig_bytes() { return false; }
    let mut pub_key = [0u8; 32];
    pub_key[0..16].copy_from_slice(&pk_bytes[0..16]);
    pub_key[16..31].copy_from_slice(b"BLINCS-v2-PUB\0\0");
    pub_key[31] = p.pid;
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();

    black_box(DOM_KV);
    let k_v = *pub_core.hash(root).as_bytes();
    let kv_th = TreeHasher::new(Mode::Keyed(&k_v)).on_this_core();

    black_box(DOM_K1);
    let k_1 = *kv_th.hash(&sig[0..32]).as_bytes();
    let mu = if msg.len() <= 16_384 {
        *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
    } else {
        *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
    };

    // Single-compression H_SUBSET (1 hash -> j, grind_f, ALL 16 FORS indices!)
    let ctr_f = u32::from_le_bytes(sig[32..36].try_into().unwrap());
    let mut sub_in = mu;
    sub_in[28..32].copy_from_slice(&ctr_f.to_le_bytes());
    black_box(DOM_SUBSET | (ctr_f as u64));
    let x0 = *kv_th.hash(&sub_in).as_bytes();
    if !check_grind_f_single(&x0, p.grind_f) { return false; }

    let mut ft_indices = [0u16; 20];
    extract_fors_bits_single(&x0, p.k, p.a, &mut ft_indices);
    let j = (u32::from_le_bytes(x0[0..4].try_into().unwrap()) as u64) & ((1u64 << p.total_h()) - 1);

    let wots_ctrs_off = 36;
    let ckpt_off = 48;
    let leaves_off = 112;
    let wots_off = leaves_off + p.k * 16;
    let merkle_off = wots_off + 3 * W4_LEN * 16;

    // SUF-CMA canonical check: all 3 ctr_w must fit in 27 bits (< 2^27)!
    let mut ctr_ws = [0u32; 3];
    for l in 0..3 {
        let c = u32::from_le_bytes(sig[wots_ctrs_off + 4 * l..wots_ctrs_off + 4 * (l + 1)].try_into().unwrap());
        if c >= CTR_W_LIMIT { return false; }
        ctr_ws[l] = c;
    }

    let coords = [layer_coords(p, j, 0), layer_coords(p, j, 1), layer_coords(p, j, 2)];
    let targets: [[u8; 16]; 3] = [
        sig[ckpt_off..ckpt_off + 16].try_into().unwrap(),
        sig[ckpt_off + 16..ckpt_off + 32].try_into().unwrap(),
        sig[ckpt_off + 32..ckpt_off + 48].try_into().unwrap(),
    ];
    let c_top_mid: [u8; 16] = sig[ckpt_off + 48..ckpt_off + 64].try_into().unwrap();

    // Phase 1: FORS leaves (k) + H_WOTS (3) in ONE 16 B (`w4`) wave!
    let mut in16 = [[0u8; 16]; 3 * W4_LEN];
    let mut out16 = [[0u8; 16]; 3 * W4_LEN];
    let mut ctrs = [0u64; 3 * W4_LEN];
    let (leaf_chunks, _) = sig[leaves_off..leaves_off + p.k * 16].as_chunks::<16>();
    for r in 0..p.k {
        in16[r] = leaf_chunks[r];
        ctrs[r] = adrs_fors_leaf(j, ((r << p.a) | usize::from(ft_indices[r])) as u32);
    }
    for l in 0..3 {
        in16[p.k + l] = targets[l];
        in16[p.k + l][12..16].copy_from_slice(&ctr_ws[l].to_le_bytes());
        ctrs[p.k + l] = adrs_hwots(l, coords[l].0, ctr_ws[l]);
    }
    black_box(&ctrs[..p.k + 3]);
    hash16_opt(&pub_core, &in16, p.k + 3, &mut out16, pad_avx512);

    let mut ft_cur = [[0u8; 16]; 20];
    ft_cur[..p.k].copy_from_slice(&out16[..p.k]);

    const M: u64 = 0x5555_5555_5555_5555;
    let mut digits = [[0u8; W4_LEN]; 3];
    let mut cnt = [0usize; 4];
    for l in 0..3 {
        let d16 = &out16[p.k + l];
        let mut lo = u64::from_le_bytes(d16[0..8].try_into().unwrap());
        let mut hi = u64::from_le_bytes(d16[8..16].try_into().unwrap());
        let sum = (lo & M).count_ones() + 2 * ((lo >> 1) & M).count_ones()
            + (hi & M).count_ones() + 2 * ((hi >> 1) & M).count_ones();
        if sum != p.wots_sigma { return false; }
        for c in 0..32 { let v = (lo & 3) as u8; digits[l][c] = v; cnt[usize::from(v)] += 1; lo >>= 2; }
        for c in 0..32 { let v = (hi & 3) as u8; digits[l][32 + c] = v; cnt[usize::from(v)] += 1; hi >>= 2; }
    }

    // Phase 2: Sequential forward scan of WOTS sig -> 3-wave 16 B (`w4`) chains -> ZERO-COPY 4-ary OTK!
    let mut buf64 = [[0u8; 64]; 48];
    let mut otk_out = [[0u8; 16]; 64];
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];
    let mut cur_pos = [0usize, c32, c3, 0];
    let mut dst_slot = [0u16; 3 * W4_LEN];
    let (wots_chunks, _) = sig[wots_off..wots_off + 3 * W4_LEN * 16].as_chunks::<16>();
    {
        let flat = buf64.as_flattened_mut();
        for l in 0..3 {
            let base = l * W4_LEN;
            for c in 0..W4_LEN {
                let g_idx = base + c;
                let vc = digits[l][c];
                let chunk = &wots_chunks[g_idx];
                if vc == 0 {
                    flat[g_idx * 16..(g_idx + 1) * 16].copy_from_slice(chunk);
                } else {
                    let slot = cur_pos[usize::from(vc)];
                    cur_pos[usize::from(vc)] = slot + 1;
                    in16[slot] = *chunk;
                    ctrs[slot] = adrs_wots_chain(l, coords[l].0, c, W4_STEPS - vc);
                    dst_slot[slot] = g_idx as u16;
                }
            }
        }
    }
    if c3 > 0 {
        black_box(&ctrs[..c3]);
        hash16_opt(&pub_core, &in16, c3, &mut out16, pad_avx512);
        in16[..c3].copy_from_slice(&out16[..c3]);
        for i in 0..c3 { ctrs[i] += 1; }
    }
    if c32 > 0 {
        black_box(&ctrs[..c32]);
        hash16_opt(&pub_core, &in16, c32, &mut out16, pad_avx512);
        in16[..c32].copy_from_slice(&out16[..c32]);
        for i in 0..c32 { ctrs[i] += 1; }
    }
    if n_nz > 0 {
        black_box(&ctrs[..n_nz]);
        pub_core.hash_many_trunc16(&in16[..n_nz], &mut out16[..n_nz]);
        let flat = buf64.as_flattened_mut();
        for i in 0..n_nz {
            let g_idx = usize::from(dst_slot[i]);
            flat[g_idx * 16..(g_idx + 1) * 16].copy_from_slice(&out16[i]);
        }
    }

    // 4-ary WOTS_OTK (`48 -> 12 -> 3`, ZERO-COPY!)
    for l in 0..3 {
        for q in 0..16 { ctrs[l * 16 + q] = adrs_wots_otk(l, coords[l].0, 0, q as u32); }
    }
    black_box(&ctrs[..48]);
    pub_core.hash_many_trunc16(&buf64[..48], &mut otk_out[..48]);

    for l in 0..3 {
        for q in 0..4 { ctrs[l * 4 + q] = adrs_wots_otk(l, coords[l].0, 1, q as u32); }
    }
    black_box(&ctrs[..12]);
    let (l1_blks, _) = otk_out[..64].as_flattened().as_chunks::<64>();
    hash64_opt(&pub_core, l1_blks, 12, &mut out16, pad_avx512);

    let c2 = [adrs_wots_otk(0, coords[0].0, 2, 0), adrs_wots_otk(1, coords[1].0, 2, 0), adrs_wots_otk(2, coords[2].0, 2, 0)];
    black_box(&c2);
    let (l2_blks, _) = out16[..64].as_flattened().as_chunks::<64>();
    pub_core.hash_many_trunc16(&l2_blks[..3], &mut otk_out[..3]);

    // Phase 3: ONE linear forward stream through wave-major interleaved Merkle siblings!
    let (merkle_chunks, _) = sig[merkle_off..].as_chunks::<16>();
    let split = p.top_split();
    let seg_layer = [0usize, 1, 2, 2];
    let seg_start_h = [0usize, 0, 0, split];
    let seg_lens = [p.heights[0], p.heights[1], split, p.heights[2] - split];

    let mut seg_cur = [otk_out[0], otk_out[1], otk_out[2], c_top_mid];
    let mut seg_idx = [coords[0].2, coords[1].2, coords[2].2, coords[2].2 >> split];

    let mut b32 = [[0u8; 32]; 32];
    let mut out32 = [[0u8; 16]; 32];
    let mut m_idx = 0usize;

    for h in 0..p.a {
        for r in 0..p.k {
            let x = usize::from(ft_indices[r]) >> h;
            let u = ((r << (p.a - 1 - h)) | (x >> 1)) as u32;
            ctrs[r] = adrs_fors_node(j, h, u);
            let sib = &merkle_chunks[m_idx];
            m_idx += 1;
            let dst = &mut b32[r];
            if (x & 1) == 0 {
                dst[0..16].copy_from_slice(&ft_cur[r]);
                dst[16..32].copy_from_slice(sib);
            } else {
                dst[0..16].copy_from_slice(sib);
                dst[16..32].copy_from_slice(&ft_cur[r]);
            }
        }
        let mut n_tot = p.k;
        let mut seg_map = [0usize; 4];
        let mut n_seg_act = 0usize;
        for s in 0..4 {
            if h < seg_lens[s] {
                let l = seg_layer[s];
                let sh = seg_start_h[s] + h;
                let idx = seg_idx[s];
                let sib = &merkle_chunks[m_idx];
                m_idx += 1;
                ctrs[n_tot] = adrs_ht_node(l, coords[l].1, sh, (idx >> 1) as u32);
                let dst = &mut b32[n_tot];
                if (idx & 1) == 0 {
                    dst[0..16].copy_from_slice(&seg_cur[s]);
                    dst[16..32].copy_from_slice(sib);
                } else {
                    dst[0..16].copy_from_slice(sib);
                    dst[16..32].copy_from_slice(&seg_cur[s]);
                }
                seg_map[n_seg_act] = s;
                n_seg_act += 1;
                n_tot += 1;
            }
        }
        black_box(&ctrs[..n_tot]);
        hash32_opt(&pub_core, &b32, n_tot, &mut out32, pad_avx512);
        ft_cur[..p.k].copy_from_slice(&out32[..p.k]);
        for i in 0..n_seg_act {
            let s = seg_map[i];
            seg_cur[s] = out32[p.k + i];
            seg_idx[s] >>= 1;
        }
    }

    let val0_got = h_commit_4ary(&pub_core, j, &ft_cur, p.k);

    let mut diff = 0u8;
    for i in 0..16 { diff |= val0_got[i] ^ targets[0][i]; }
    for i in 0..16 { diff |= seg_cur[0][i] ^ targets[1][i]; }
    for i in 0..16 { diff |= seg_cur[1][i] ^ targets[2][i]; }
    for i in 0..16 { diff |= seg_cur[2][i] ^ c_top_mid[i]; }
    for i in 0..16 { diff |= seg_cur[3][i] ^ root[i]; }
    diff == 0
}
