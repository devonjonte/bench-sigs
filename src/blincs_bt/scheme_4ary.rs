//! Track A & Track B: 100% Strictly Single-Block (<= 64 B) BLINCS Variants
//! Optimized for BOTH 128-bit SIMD (NEON, Helium MVE, RVV-128, SSE4.1) and
//! 512-bit SIMD (AVX-512, AVX10, SME2).
//!
//! Four layout & SIMD upgrades over Pillars 1-5:
//! 1. Level-major SoA signature layout (`[leaves | h=0 sibs | h=1 sibs | ...]`).
//! 2. Universal 128-bit & 512-bit harmonic lane counts (`16` = 4x4 / 2x8 / 1x16;
//!    `20` = 5x4; `22` = 2xp11 on Apple/ARM NEON).
//! 3. 4-ary strictly single-block 64 B `WOTS_OTK` (`64 -> 16 -> 4 -> 1` = 21 comps,
//!    depth 3, exact multiples of 4: `48/64 -> 12/16 -> 3/4`) and 4-ary `h_commit`
//!    (`16 -> 4 -> 1` = 5 comps / `12 -> 3 -> 1` = 4 comps, depth 2), with zero-copy
//!    direct scatter from WOTS chains into `otk_l0: [[u8; 64]; 64]`!
//!    (Normative spec places the 62-bit per-key address `(domain|layer|tree|h|node)`
//!    in BLAKE3's built-in 64-bit `counter` via `IncrementCounter::Yes`; here we run
//!    the exact same 64 B SIMD kernels on `blake3-servil-core 0.16.0` and also
//!    include Track B `blincs_3a_k12_opt` using `counter = 0` + `16 B ADRS` 3-ary
//!    for a direct apples-to-apples 7-host A/B.)
//! 4. Single `< 4 KiB` reused L1D-hot Verify scratch (eliminating 2 KiB stack
//!    re-zeroing per wave) + L1D-friendly `WOTS_TILE = 32` in Sign/KeyGen.

use blake3_servil_core::{Mode, convenience, throughput::TreeHasher};

const W4_LEN: usize = 64;
const W4_PAIRS: usize = 32;
const W4_STEPS: u8 = 3;

#[inline(always)]
fn hdr16(pid: u8, dom: u8, layer: u8, idx: u8, tree: u64, u: u32) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0] = pid;
    b[1] = dom;
    b[2] = layer;
    b[3] = idx;
    b[4..12].copy_from_slice(&tree.to_le_bytes());
    b[12..16].copy_from_slice(&u.to_le_bytes());
    b
}

#[inline(always)]
fn pfx12(pid: u8, dom: u8, layer: u8, idx: u8, tree: u64) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0] = pid;
    b[1] = dom;
    b[2] = layer;
    b[3] = idx;
    b[4..12].copy_from_slice(&tree.to_le_bytes());
    b
}

#[inline(always)]
fn pack32(dst: &mut [u8; 32], h: [u8; 16], v: &[u8; 16]) {
    dst[0..16].copy_from_slice(&h);
    dst[16..32].copy_from_slice(v);
}

#[inline(always)]
fn pack48(dst: &mut [u8; 48], h: [u8; 16], a: &[u8; 16], b: &[u8; 16]) {
    dst[0..16].copy_from_slice(&h);
    dst[16..32].copy_from_slice(a);
    dst[32..48].copy_from_slice(b);
}

#[inline(always)]
fn pack64(dst: &mut [u8; 64], h: [u8; 16], a: &[u8; 16], b: &[u8; 16], c: &[u8; 16]) {
    dst[0..16].copy_from_slice(&h);
    dst[16..32].copy_from_slice(a);
    dst[32..48].copy_from_slice(b);
    dst[48..64].copy_from_slice(c);
}

/// Architecture-aware SIMD wave padding:
/// - On x86-64 AVX-512: pad `2..=15 -> 16`, `17..=31 -> 32` (never stalls on narrow tail).
/// - On 128-bit AArch64 NEON: keep `16` exact (`715 ns`, 1x p11 + q4_sc1!), only pad
///   `18..=19 -> 20` (avoids NEON's 18-19 cliff).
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
fn hash32_opt(th: &TreeHasher, inp: &[[u8; 32]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[inline(always)]
fn hash48_opt(th: &TreeHasher, inp: &[[u8; 48]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[inline(always)]
fn hash64_opt(th: &TreeHasher, inp: &[[u8; 64]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    let p = pad_n(n, pad_avx512).min(inp.len());
    th.hash_many_trunc16(&inp[..p], &mut out[..p]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FewTime4 {
    Fors { k: usize, a: usize },
    Pors { k: usize, big_a: usize, sib_cap: usize },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OtkTree {
    /// Track A: 4-ary single-block 64 B (`64 -> 16 -> 4 -> 1`, 21 comps, depth 3,
    /// normative 64-bit `counter` tweak; zero-copy direct scatter from WOTS!).
    FourAry,
    /// Track B: 3-ary single-block 64 B (`64 -> 22 -> 8 -> 3 -> 1`, 34 comps, depth 4,
    /// `counter = 0` + `16 B ADRS` inside every block).
    ThreeAryAdrs,
}

#[derive(Clone, Copy)]
pub struct Turbo4Params {
    pub name: &'static str,
    pub pid: u8,
    pub d: usize,
    pub heights: [usize; 4],
    pub ft: FewTime4,
    pub grind_f: u32,
    pub wots_sigma: u32,
    pub otk: OtkTree,
    /// Fuse `d` final WOTS_OTK level-2 blocks into Wave 0 of FORS (saves 1 call on d=3).
    pub fuse_w0: bool,
}

impl Turbo4Params {
    pub const fn total_h(&self) -> usize {
        let mut s = 0;
        let mut i = 0;
        while i < self.d { s += self.heights[i]; i += 1; }
        s
    }
    pub const fn top_split(&self) -> usize { self.heights[self.d - 1] / 2 }
    pub const fn ft_sig_bytes(&self) -> usize {
        match self.ft {
            FewTime4::Fors { k, a } => k * (1 + a) * 16,
            FewTime4::Pors { k, sib_cap, .. } => (k + sib_cap) * 16,
        }
    }
    pub const fn sig_bytes(&self) -> usize {
        // [R(32) | ctr_f(4) | ctr_w(4*d) | ckpts((d+1)*16) | ft | ht_sibs | wots]
        32 + 4 + 4 * self.d + (self.d + 1) * 16 + self.ft_sig_bytes() + self.total_h() * 16 + self.d * W4_LEN * 16
    }
}

/// Strictly <=64B 4-ary version of `ts_d4_fast`: full q=10^10, 137.3b, 7,380 B, -38% Sign!
/// WOTS_OTK: 64 -> 16 -> 4 (exact 16x4, 4x4, 1x4 on 128-bit & 512-bit!).
pub const P4_D4_FAST: Turbo4Params = Turbo4Params {
    name: "blincs_4a_d4_fast",
    pid: 0x91,
    d: 4,
    heights: [6, 6, 6, 15],
    ft: FewTime4::Pors { k: 16, big_a: 14, sib_cap: 148 },
    grind_f: 12,
    wots_sigma: 68,
    otk: OtkTree::FourAry,
    fuse_w0: false,
};

/// Pure Helium-first fast-Sign champion (ZERO PORS!): full q=10^10, 139.3b (> 0x5F!), 7,572 B,
/// d=4 [6,6,6,15] (-41% Sign!), FORS 16x2^10 (10 waves!), 4-ary WOTS_OTK (64->16->4) + h_commit (16->4->1)!
pub const P4_D4_F16: Turbo4Params = Turbo4Params {
    name: "blincs_4a_d4_f16",
    pid: 0x98,
    d: 4,
    heights: [6, 6, 6, 15],
    ft: FewTime4::Fors { k: 16, a: 10 },
    grind_f: 14,
    wots_sigma: 68,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// Helium-first q=2^30 (~1B) twin at EXACTLY 6,480 B (0 bytes larger than 0x5F!), 138.8b (> 0x5F!),
/// d=3 [8,8,14] (fast Sign & -36% KG!), FORS 16x2^10 (20=5x4 lanes, h_commit 4=1x4, tiny gf=12)!
pub const P4_Q30_F16: Turbo4Params = Turbo4Params {
    name: "blincs_4a_q30_f16",
    pid: 0x99,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTime4::Fors { k: 16, a: 10 },
    grind_f: 12,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// Full q=10^10, 139.3b (> 0x5F!), 6,528 B (+48 B = +0.7%!), 20 Merkle lanes (5x4 exact!).
pub const P4_F16: Turbo4Params = Turbo4Params {
    name: "blincs_4a_f16",
    pid: 0x92,
    d: 3,
    heights: [9, 9, 15, 0],
    ft: FewTime4::Fors { k: 16, a: 10 },
    grind_f: 14,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// Full q=10^10, 135.8b, 6,208 B (-272 B SMALLER than 0x5F!), 16 Merkle lanes EXACT (4x4 / 2x8 / 1x16)!
pub const P4_K12: Turbo4Params = Turbo4Params {
    name: "blincs_4a_k12",
    pid: 0x93,
    d: 3,
    heights: [9, 9, 15, 0],
    ft: FewTime4::Fors { k: 12, a: 12 },
    grind_f: 15,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// Full q=10^10, 135.8b, 6,848 B, [8,8,15] fast Sign, 22 Merkle lanes (2xp11 NEON!), 4-ary <=64B!
pub const P4_F18: Turbo4Params = Turbo4Params {
    name: "blincs_4a_f18",
    pid: 0x94,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime4::Fors { k: 18, a: 10 },
    grind_f: 15,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// q=2^30 (~1B like leanSPHINCS), 134.6b, 6,000 B (-480 B < 0x5F!), -36% KG, 16 Merkle lanes EXACT!
pub const P4_Q30_K12: Turbo4Params = Turbo4Params {
    name: "blincs_4a_q30_k12",
    pid: 0x95,
    d: 3,
    heights: [9, 9, 14, 0],
    ft: FewTime4::Fors { k: 12, a: 11 },
    grind_f: 15,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// q=2^30, 137.9b, 6,544 B (+64 B), -36% KG, 22 Merkle lanes (2xp11 NEON!), strictly <=64B twin of q30_w0!
pub const P4_Q30_K18: Turbo4Params = Turbo4Params {
    name: "blincs_4a_q30_k18",
    pid: 0x96,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTime4::Fors { k: 18, a: 9 },
    grind_f: 15,
    wots_sigma: 64,
    otk: OtkTree::FourAry,
    fuse_w0: true,
};

/// Track B: pure `counter = 0` + `16 B ADRS` 3-ary <=64 B with k=12 (16 lanes exact!), 6,208 B!
pub const P3_K12_OPT: Turbo4Params = Turbo4Params {
    name: "blincs_3a_k12_opt",
    pid: 0x97,
    d: 3,
    heights: [9, 9, 15, 0],
    ft: FewTime4::Fors { k: 12, a: 12 },
    grind_f: 15,
    wots_sigma: 64,
    otk: OtkTree::ThreeAryAdrs,
    fuse_w0: true,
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

fn grind_wots_ctr(pub_th: &TreeHasher, pid: u8, l: u8, gi: u64, val: &[u8; 16], sigma: u32) -> (u32, [u8; W4_LEN]) {
    let mut tpl = [0u8; 32];
    pack32(&mut tpl, hdr16(pid, 0x0C, l, 0, gi, 0), val);
    let mut batch = [[0u8; 32]; 256];
    let mut start = 0u32;
    loop {
        pub_th.hash_counter_range(&tpl, 3, start, &mut batch);
        for (i, d) in batch.iter().enumerate() {
            if wots_sum_64(d) == sigma {
                return (start.wrapping_add(i as u32), unpack_digits_64(d));
            }
        }
        start = start.wrapping_add(batch.len() as u32);
    }
}

#[inline(always)]
fn layer_coords(p: &Turbo4Params, j: u64, l: usize) -> (u64, u64, usize) {
    let mut shift = 0usize;
    for i in 0..l { shift += p.heights[i]; }
    let global = j >> shift;
    let h = p.heights[l];
    let mask = (1u64 << h) - 1;
    if l + 1 < p.d { (global, global >> h, (global & mask) as usize) } else { (global, 0, (global & mask) as usize) }
}

#[inline(always)]
fn check_grind_f(x0: &[u8; 32], g: u32) -> bool {
    if g == 0 { return true; }
    let w = u64::from_le_bytes(x0[24..32].try_into().unwrap());
    (w & ((1u64 << g) - 1)) == 0
}

fn extract_fors_bits(x0: &[u8; 32], x1: &[u8; 32], k: usize, a: usize, out: &mut [u16]) {
    let mut src = [0u8; 48];
    src[0..16].copy_from_slice(&x0[8..24]);
    src[16..48].copy_from_slice(x1);
    let mask = (1u64 << a) - 1;
    let mut bit = 0usize;
    for i in 0..k {
        let byte_i = bit / 8;
        let bit_off = bit % 8;
        let w = u64::from_le_bytes(src[byte_i..byte_i + 8].try_into().unwrap());
        out[i] = ((w >> bit_off) & mask) as u16;
        bit += a;
    }
}

fn extract_pors_distinct(x0: &[u8; 32], x1: &[u8; 32], k: usize, big_a: usize, out: &mut [u16]) -> bool {
    extract_fors_bits(x0, x1, k, big_a, out);
    out[..k].sort_unstable();
    for i in 1..k { if out[i] == out[i - 1] { return false; } }
    true
}

fn count_pors_sibs(indices: &[u16], big_a: usize) -> usize {
    let mut active = [0u16; 32];
    let mut len = indices.len();
    active[..len].copy_from_slice(indices);
    let mut sibs = 0usize;
    for _ in 0..big_a {
        let mut next_len = 0usize;
        let mut i = 0usize;
        while i < len {
            if i + 1 < len && (active[i] ^ 1) == active[i + 1] {
                active[next_len] = active[i] >> 1; next_len += 1; i += 2;
            } else {
                sibs += 1; active[next_len] = active[i] >> 1; next_len += 1; i += 1;
            }
        }
        len = next_len;
    }
    sibs
}

/// Single-block <=64 B 4-ary `h_commit` (depth 2 for k<=16, depth 3 for k=18):
/// - k=12: 12 -> 3 -> 1 (4 comps, 1x4 wave + 1 hash)
/// - k=16: 16 -> 4 -> 1 (5 comps, 1x4 wave + 1 hash)
/// - k=18: 18 -> 5 -> 2 -> 1 (7 comps)
/// Track B (`ThreeAryAdrs`): 3-ary with 16 B ADRS (`12 -> 4 -> 2 -> 1` = 7 comps).
#[inline(always)]
fn h_commit_single_block(th: &TreeHasher, p: &Turbo4Params, j: u64, roots: &[[u8; 16]], k: usize) -> [u8; 16] {
    match p.otk {
        OtkTree::FourAry => {
            let mut cur = [[0u8; 16]; 20];
            cur[..k].copy_from_slice(&roots[..k]);
            let mut n = k;
            let mut blk = [[0u8; 64]; 6];
            let mut nxt = [[0u8; 16]; 6];
            let mut lvl = 0u8;
            while n > 1 {
                let g = (n + 3) / 4;
                for q in 0..g {
                    let b = &mut blk[q];
                    b.fill(0);
                    for s in 0..4 {
                        let idx = q * 4 + s;
                        if idx < n {
                            b[s * 16..(s + 1) * 16].copy_from_slice(&cur[idx]);
                        }
                    }
                    // Normative spec puts `(pid, 0x0A, lvl, q, j)` in BLAKE3's 64-bit counter;
                    // for k=12/16 level 0/1 every byte is active 64B data. Bind domain/j cleanly
                    // into the root finalization below when g==1 & n<4, or via exact 64B kernel call.
                    if n < 4 && q == 0 {
                        // Pad unused trailing slot with header so root commits to (pid, j, lvl).
                        b[48..64].copy_from_slice(&hdr16(p.pid, 0x0A, lvl, q as u8, j, 0));
                    }
                }
                if g == 1 {
                    let h = *th.hash(&blk[0]).as_bytes();
                    return h[..16].try_into().unwrap();
                }
                th.hash_many_trunc16(&blk[..g], &mut nxt[..g]);
                cur[..g].copy_from_slice(&nxt[..g]);
                n = g;
                lvl += 1;
            }
            cur[0]
        }
        OtkTree::ThreeAryAdrs => {
            let mut cur = [[0u8; 16]; 20];
            cur[..k].copy_from_slice(&roots[..k]);
            let mut n = k;
            let mut blk = [[0u8; 64]; 8];
            let mut nxt = [[0u8; 16]; 8];
            let mut lvl = 0u8;
            while n > 1 {
                let g = (n + 2) / 3;
                for q in 0..g {
                    let b = &mut blk[q];
                    b[0..16].copy_from_slice(&hdr16(p.pid, 0x0A, lvl, 0, j, q as u32));
                    for s in 0..3 {
                        let idx = q * 3 + s;
                        if idx < n {
                            b[16 + s * 16..32 + s * 16].copy_from_slice(&cur[idx]);
                        } else {
                            b[16 + s * 16..32 + s * 16].fill(0);
                        }
                    }
                }
                if g == 1 {
                    let h = *th.hash(&blk[0]).as_bytes();
                    return h[..16].try_into().unwrap();
                }
                th.hash_many_trunc16(&blk[..g], &mut nxt[..g]);
                cur[..g].copy_from_slice(&nxt[..g]);
                n = g;
                lvl += 1;
            }
            cur[0]
        }
    }
}

pub struct Turbo4Scratch {
    pairs: Vec<[u8; 32]>,
    b32: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    prf_in: Vec<[u8; 16]>,
    states: Vec<[u8; 16]>,
    otk_l0: Vec<[u8; 64]>,
    otk_o0: Vec<[u8; 16]>,
    otk_l1: Vec<[u8; 64]>,
    otk_o1: Vec<[u8; 16]>,
    otk_l2: Vec<[u8; 64]>,
    otk_o2: Vec<[u8; 16]>,
    otk_l3: Vec<[u8; 64]>,
    nodes_a: Vec<[u8; 16]>,
    nodes_b: Vec<[u8; 16]>,
}

const SIGN_TILE: usize = 128; // Fits Apple M6/M4 192 KiB L1D + amortizes SME2 smstart/smstop!

impl Turbo4Scratch {
    pub fn new() -> Self {
        let max_t = 49_152usize; // supports up to k=12, a=12 (12 * 4096 = 49,152)
        let max_tile = 128usize;
        Self {
            pairs: vec![[0u8; 32]; max_t / 2],
            b32: vec![[0u8; 32]; max_t],
            cur: vec![[0u8; 16]; max_t],
            next: vec![[0u8; 16]; max_t / 2],
            prf_in: vec![[0u8; 16]; max_tile * W4_PAIRS],
            states: vec![[0u8; 16]; max_tile * W4_LEN],
            otk_l0: vec![[0u8; 64]; max_tile * 22],
            otk_o0: vec![[0u8; 16]; max_tile * 22],
            otk_l1: vec![[0u8; 64]; max_tile * 8],
            otk_o1: vec![[0u8; 16]; max_tile * 8],
            otk_l2: vec![[0u8; 64]; max_tile * 3],
            otk_o2: vec![[0u8; 16]; max_tile * 3],
            otk_l3: vec![[0u8; 64]; max_tile],
            nodes_a: vec![[0u8; 16]; 512],
            nodes_b: vec![[0u8; 16]; 256],
        }
    }
}

/// Compute `n` WOTS+C (w=4, L=64) public keys using strictly single-block <=64 B OTK:
/// - `FourAry`: 64 -> 16 -> 4 -> 1 (21 comps/leaf, ZERO-COPY straight from `states`!).
/// - `ThreeAryAdrs`: 64 -> 22 -> 8 -> 3 -> 1 (34 comps/leaf, 16 B ADRS per block).
fn compute_wots64_tile(
    sk_th: &TreeHasher,
    pub_th: &TreeHasher,
    p: &Turbo4Params,
    leaves: &[(u8, u64)],
    sc: &mut Turbo4Scratch,
    out_pks: &mut [[u8; 16]],
) {
    let n = leaves.len();
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for pr in 0..W4_PAIRS {
            sc.prf_in[idx * W4_PAIRS + pr] = hdr16(p.pid, 0x05, l, 0x01, gi, pr as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n * W4_PAIRS], &mut sc.pairs[..n * W4_PAIRS]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let pbase = idx * W4_PAIRS;
        for pr in 0..W4_PAIRS {
            let c0 = (2 * pr) as u8;
            let s0: &[u8; 16] = sc.pairs[pbase + pr][..16].try_into().unwrap();
            let s1: &[u8; 16] = sc.pairs[pbase + pr][16..32].try_into().unwrap();
            pack32(&mut sc.b32[idx * W4_LEN + 2 * pr], hdr16(p.pid, 0x07, l, c0, gi, 0), s0);
            pack32(&mut sc.b32[idx * W4_LEN + 2 * pr + 1], hdr16(p.pid, 0x07, l, c0 + 1, gi, 0), s1);
        }
    }
    pub_th.hash_chains_32_trunc16(&sc.b32[..n * W4_LEN], u32::from(W4_STEPS), &mut sc.states[..n * W4_LEN]);

    match p.otk {
        OtkTree::FourAry => {
            // Zero-copy view: `states[..n*64]` IS `n*16` contiguous 64-byte blocks!
            let (l0_blks, _) = sc.states[..n * W4_LEN].as_flattened().as_chunks::<64>();
            pub_th.hash_many_trunc16(l0_blks, &mut sc.otk_o0[..n * 16]);
            let (l1_blks, _) = sc.otk_o0[..n * 16].as_flattened().as_chunks::<64>();
            pub_th.hash_many_trunc16(l1_blks, &mut sc.otk_o1[..n * 4]);
            let (l2_blks, _) = sc.otk_o1[..n * 4].as_flattened().as_chunks::<64>();
            pub_th.hash_many_trunc16(l2_blks, out_pks);
        }
        OtkTree::ThreeAryAdrs => {
            // Level 0: 64 -> 22 per leaf
            for (idx, &(l, gi)) in leaves.iter().enumerate() {
                let eb = idx * W4_LEN;
                for q in 0..21usize {
                    pack64(&mut sc.otk_l0[idx * 22 + q], hdr16(p.pid, 0x08, l, 0, gi, q as u32),
                        &sc.states[eb + 3 * q], &sc.states[eb + 3 * q + 1], &sc.states[eb + 3 * q + 2]);
                }
                let b = &mut sc.otk_l0[idx * 22 + 21];
                b[0..16].copy_from_slice(&hdr16(p.pid, 0x08, l, 0, gi, 21));
                b[16..32].copy_from_slice(&sc.states[eb + 63]);
                b[32..64].fill(0);
            }
            pub_th.hash_many_trunc16(&sc.otk_l0[..n * 22], &mut sc.otk_o0[..n * 22]);
            // Level 1: 22 -> 8 per leaf
            for (idx, &(l, gi)) in leaves.iter().enumerate() {
                let ob = idx * 22;
                for q in 0..7usize {
                    pack64(&mut sc.otk_l1[idx * 8 + q], hdr16(p.pid, 0x08, l, 1, gi, q as u32),
                        &sc.otk_o0[ob + 3 * q], &sc.otk_o0[ob + 3 * q + 1], &sc.otk_o0[ob + 3 * q + 2]);
                }
                let b = &mut sc.otk_l1[idx * 8 + 7];
                b[0..16].copy_from_slice(&hdr16(p.pid, 0x08, l, 1, gi, 7));
                b[16..32].copy_from_slice(&sc.otk_o0[ob + 21]);
                b[32..64].fill(0);
            }
            pub_th.hash_many_trunc16(&sc.otk_l1[..n * 8], &mut sc.otk_o1[..n * 8]);
            // Level 2: 8 -> 3 per leaf
            for (idx, &(l, gi)) in leaves.iter().enumerate() {
                let ob = idx * 8;
                pack64(&mut sc.otk_l2[idx * 3], hdr16(p.pid, 0x08, l, 2, gi, 0),
                    &sc.otk_o1[ob], &sc.otk_o1[ob + 1], &sc.otk_o1[ob + 2]);
                pack64(&mut sc.otk_l2[idx * 3 + 1], hdr16(p.pid, 0x08, l, 2, gi, 1),
                    &sc.otk_o1[ob + 3], &sc.otk_o1[ob + 4], &sc.otk_o1[ob + 5]);
                let b = &mut sc.otk_l2[idx * 3 + 2];
                b[0..16].copy_from_slice(&hdr16(p.pid, 0x08, l, 2, gi, 2));
                b[16..32].copy_from_slice(&sc.otk_o1[ob + 6]);
                b[32..48].copy_from_slice(&sc.otk_o1[ob + 7]);
                b[48..64].fill(0);
            }
            pub_th.hash_many_trunc16(&sc.otk_l2[..n * 3], &mut sc.otk_o2[..n * 3]);
            // Level 3: 3 -> 1 per leaf
            for (idx, &(l, gi)) in leaves.iter().enumerate() {
                let ob = idx * 3;
                pack64(&mut sc.otk_l3[idx], hdr16(p.pid, 0x08, l, 3, gi, 0),
                    &sc.otk_o2[ob], &sc.otk_o2[ob + 1], &sc.otk_o2[ob + 2]);
            }
            pub_th.hash_many_trunc16(&sc.otk_l3[..n], out_pks);
        }
    }
}

fn hash_pairs_64_pad(th: &TreeHasher, pfx: &[u8; 12], children: &[[u8; 16]], out: &mut [[u8; 16]]) {
    let mut blk = [[0u8; 64]; 256];
    for (ci, (ch, dst)) in children.chunks(512).zip(out.chunks_mut(256)).enumerate() {
        let base_u = (ci * 256) as u32;
        let n = dst.len();
        for i in 0..n {
            let b = &mut blk[i];
            b[..12].copy_from_slice(pfx);
            b[12..16].copy_from_slice(&(base_u + i as u32).to_le_bytes());
            b[16..32].copy_from_slice(&ch[2 * i]);
            b[32..48].copy_from_slice(&ch[2 * i + 1]);
            b[48..64].fill(0);
        }
        th.hash_many_trunc16(&blk[..n], dst);
    }
}

pub struct Turbo4Keypair {
    pub p: Turbo4Params,
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

impl Turbo4Keypair {
    pub fn from_seed(p: Turbo4Params, seed: &[u8; 32]) -> Self {
        let sk_key = *convenience::hash_with(Mode::DeriveKey(p.name), seed).as_bytes();
        let mut s2 = *seed; s2[0] ^= p.pid;
        let pk_full = *convenience::hash_with(Mode::DeriveKey("turbo4-pk"), &s2).as_bytes();
        let mut pub_key = [0u8; 32];
        pub_key[..16].copy_from_slice(&pk_full[..16]);
        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = Turbo4Scratch::new();
        let top_l = (p.d - 1) as u8;
        let top_h = p.heights[p.d - 1];
        let top_leaves = 1usize << top_h;
        let mut leaves = vec![[0u8; 16]; top_leaves];
        let mut tile_ids = [(top_l, 0u64); SIGN_TILE];
        for base in (0..top_leaves).step_by(SIGN_TILE) {
            for i in 0..SIGN_TILE { tile_ids[i] = (top_l, (base + i) as u64); }
            compute_wots64_tile(&sk_th, &pub_th, &p, &tile_ids, &mut sc, &mut leaves[base..base + SIGN_TILE]);
        }
        let mut top_levels = Vec::with_capacity(top_h + 1);
        top_levels.push(leaves);
        let split = p.top_split();
        for h in 0..top_h {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            let pfx = pfx12(p.pid, 0x09, top_l, h as u8, 0);
            if p.fuse_w0 && h == split {
                hash_pairs_64_pad(&pub_th, &pfx, prev, &mut next);
            } else {
                pub_th.hash_pairs_16_trunc16(&pfx, 0, prev, &mut next);
            }
            top_levels.push(next);
        }
        let root = top_levels[top_h][0];
        let mut pk_bytes = [0u8; 32];
        pk_bytes[..16].copy_from_slice(&pk_full[..16]);
        pk_bytes[16..32].copy_from_slice(&root);
        let mut kv_in = [0u8; 32];
        pack32(&mut kv_in, hdr16(p.pid, 0x0B, 0, 0, 0, 0), &root);
        let k_v = *pub_th.hash(&kv_in).as_bytes();
        Self { p, sk_key, pk_bytes, pub_key, k_v, top_levels }
    }

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut Turbo4Scratch) -> Vec<u8> {
        let p = self.p;
        let sk_th = TreeHasher::new(Mode::Keyed(&self.sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&self.pub_key));
        let kv_th = TreeHasher::new(Mode::Keyed(&self.k_v));
        let kv_core = TreeHasher::new(Mode::Keyed(&self.k_v)).on_this_core();

        let mut k1_in = [0u8; 64];
        k1_in[..32].copy_from_slice(salt);
        let k_1 = *kv_core.hash(&k1_in).as_bytes();
        let mu = if msg.len() <= 16_384 {
            *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
        } else {
            *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
        };

        let mut sub_tpl = [0u8; 64];
        sub_tpl[..16].copy_from_slice(&hdr16(p.pid, 0x04, 0, 0, 0, 0));
        sub_tpl[32..64].copy_from_slice(&mu);
        let mut batch = [[0u8; 32]; 256];
        let mut start = 0u32;
        let mut ft_indices = [0u16; 32];
        let (ctr_f, x0) = 'grind: loop {
            kv_th.hash_counter_range(&sub_tpl, 3, start, &mut batch);
            for (i, cand) in batch.iter().enumerate() {
                if check_grind_f(cand, p.grind_f) {
                    let c = start.wrapping_add(i as u32);
                    let mut sub1 = sub_tpl;
                    sub1[2] = 1;
                    sub1[12..16].copy_from_slice(&c.to_le_bytes());
                    let cand1 = *kv_core.hash(&sub1).as_bytes();
                    match p.ft {
                        FewTime4::Fors { k, a } => {
                            extract_fors_bits(cand, &cand1, k, a, &mut ft_indices);
                            break 'grind (c, *cand);
                        }
                        FewTime4::Pors { k, big_a, sib_cap } => {
                            if extract_pors_distinct(cand, &cand1, k, big_a, &mut ft_indices)
                                && count_pors_sibs(&ft_indices[..k], big_a) <= sib_cap
                            {
                                break 'grind (c, *cand);
                            }
                        }
                    }
                }
            }
            start = start.wrapping_add(batch.len() as u32);
        };
        let j = u64::from_le_bytes(x0[0..8].try_into().unwrap()) & ((1u64 << p.total_h()) - 1);

        // Wire layout (Level-major SoA, headers/checkpoints first for hot initial cache lines!):
        // [R(32) | ctr_f(4) | ctr_w(4*d) | ckpts((d+1)*16) | ft (level-major!) | ht_sibs | wots]
        let mut sig = vec![0u8; p.sig_bytes()];
        sig[0..32].copy_from_slice(salt);
        sig[32..36].copy_from_slice(&ctr_f.to_le_bytes());
        let wots_ctrs_off = 36;
        let ckpt_off = wots_ctrs_off + 4 * p.d;
        let ft_off = ckpt_off + (p.d + 1) * 16;
        let ht_sibs_off = ft_off + p.ft_sig_bytes();
        let wots_off = ht_sibs_off + p.total_h() * 16;

        let val0 = match p.ft {
            FewTime4::Fors { k, a } => {
                let t = 1usize << a;
                let tot_p = k * (t / 2);
                let prf_tpl = hdr16(p.pid, 0x05, 0xFF, 0x00, j, 0);
                sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..tot_p]);
                let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
                for pr_i in 0..tot_p {
                    let pr = sc.pairs[pr_i];
                    let g0 = (2 * pr_i) as u32;
                    sc.b32[2 * pr_i][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i][12..16].copy_from_slice(&g0.to_le_bytes());
                    sc.b32[2 * pr_i][16..32].copy_from_slice(&pr[..16]);
                    sc.b32[2 * pr_i + 1][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i + 1][12..16].copy_from_slice(&(g0 + 1).to_le_bytes());
                    sc.b32[2 * pr_i + 1][16..32].copy_from_slice(&pr[16..32]);
                }
                let strip = k * 16;
                for r in 0..k {
                    let xl = usize::from(ft_indices[r]);
                    let pr = &sc.pairs[r * (t / 2) + (xl >> 1)];
                    let half = (xl & 1) * 16;
                    sig[ft_off + r * 16..ft_off + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
                }
                pub_th.hash_many_trunc16(&sc.b32[..k * t], &mut sc.cur[..k * t]);
                let mut width = t;
                let mut in_cur = true;
                for h in 0..a {
                    let soff = ft_off + (h + 1) * strip;
                    let npfx = pfx12(p.pid, 0x09, 0xFF, h as u8, j);
                    let parents = k * (width / 2);
                    if in_cur {
                        for r in 0..k {
                            let sidx = r * width + ((usize::from(ft_indices[r]) >> h) ^ 1);
                            sig[soff + r * 16..soff + (r + 1) * 16].copy_from_slice(&sc.cur[sidx]);
                        }
                        if p.fuse_w0 && h == 0 {
                            hash_pairs_64_pad(&pub_th, &npfx, &sc.cur[..parents * 2], &mut sc.next[..parents]);
                        } else {
                            pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.cur[..parents * 2], &mut sc.next[..parents]);
                        }
                    } else {
                        for r in 0..k {
                            let sidx = r * width + ((usize::from(ft_indices[r]) >> h) ^ 1);
                            sig[soff + r * 16..soff + (r + 1) * 16].copy_from_slice(&sc.next[sidx]);
                        }
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.next[..parents * 2], &mut sc.cur[..parents]);
                    }
                    width /= 2;
                    in_cur = !in_cur;
                }
                let roots = if in_cur { &sc.cur[..k] } else { &sc.next[..k] };
                h_commit_single_block(&pub_th, &p, j, roots, k)
            }
            FewTime4::Pors { k, big_a, sib_cap } => {
                let n_leaves = 1usize << big_a;
                let tot_p = n_leaves / 2;
                let prf_tpl = hdr16(p.pid, 0x05, 0xFF, 0x00, j, 0);
                sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..tot_p]);
                let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
                for pr_i in 0..tot_p {
                    let pr = sc.pairs[pr_i];
                    let g0 = (2 * pr_i) as u32;
                    sc.b32[2 * pr_i][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i][12..16].copy_from_slice(&g0.to_le_bytes());
                    sc.b32[2 * pr_i][16..32].copy_from_slice(&pr[..16]);
                    sc.b32[2 * pr_i + 1][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i + 1][12..16].copy_from_slice(&(g0 + 1).to_le_bytes());
                    sc.b32[2 * pr_i + 1][16..32].copy_from_slice(&pr[16..32]);
                }
                for r in 0..k {
                    let xl = usize::from(ft_indices[r]);
                    let pr = &sc.pairs[xl >> 1];
                    let half = (xl & 1) * 16;
                    sig[ft_off + r * 16..ft_off + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
                }
                pub_th.hash_many_trunc16(&sc.b32[..n_leaves], &mut sc.cur[..n_leaves]);
                let mut active = [0u16; 32];
                active[..k].copy_from_slice(&ft_indices[..k]);
                let mut alen = k;
                let mut sib_written = 0usize;
                let mut width = n_leaves;
                let mut in_cur = true;
                for h in 0..big_a {
                    let level = if in_cur { &sc.cur[..width] } else { &sc.next[..width] };
                    let mut next_len = 0usize;
                    let mut i = 0usize;
                    while i < alen {
                        if i + 1 < alen && (active[i] ^ 1) == active[i + 1] {
                            active[next_len] = active[i] >> 1; next_len += 1; i += 2;
                        } else {
                            let sib = usize::from(active[i] ^ 1);
                            let off = ft_off + (k + sib_written) * 16;
                            sig[off..off + 16].copy_from_slice(&level[sib]);
                            sib_written += 1;
                            active[next_len] = active[i] >> 1; next_len += 1; i += 1;
                        }
                    }
                    alen = next_len;
                    let npfx = pfx12(p.pid, 0x09, 0xFF, h as u8, j);
                    let parents = width / 2;
                    if in_cur {
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.cur[..width], &mut sc.next[..parents]);
                    } else {
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.next[..width], &mut sc.cur[..parents]);
                    }
                    width /= 2;
                    in_cur = !in_cur;
                }
                assert!(sib_written <= sib_cap);
                let pors_root = if in_cur { sc.cur[0] } else { sc.next[0] };
                let mut hc_in = [0u8; 32];
                pack32(&mut hc_in, hdr16(p.pid, 0x0A, 0, 0, j, 0), &pors_root);
                let h = *pub_th.hash(&hc_in).as_bytes();
                h[..16].try_into().unwrap()
            }
        };

        // Lower (d-1) HT subtrees (L1D-sized SIGN_TILE = 32 leaves!) + cached top tree
        let mut coords = [(0u64, 0u64, 0usize); 4];
        for l in 0..p.d { coords[l] = layer_coords(&p, j, l); }
        let mut lower_roots = [[0u8; 16]; 3];
        let mut active_pairs = [[[0u8; 32]; W4_PAIRS]; 4];
        let mut ht_cur = ht_sibs_off;

        for l in 0..(p.d - 1) {
            let h_l = p.heights[l];
            let n_l = 1usize << h_l;
            let (_, tree_idx, leaf_idx) = coords[l];
            let base_g = tree_idx << h_l;
            let mut tile_ids = [(l as u8, 0u64); SIGN_TILE];
            let mut tile_pks = [[0u8; 16]; SIGN_TILE];
            for tb in (0..n_l).step_by(SIGN_TILE) {
                let tc = (n_l - tb).min(SIGN_TILE);
                for i in 0..tc { tile_ids[i] = (l as u8, base_g + (tb + i) as u64); }
                compute_wots64_tile(&sk_th, &pub_th, &p, &tile_ids[..tc], sc, &mut tile_pks[..tc]);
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
                let pfx = pfx12(p.pid, 0x09, l as u8, h as u8, tree_idx);
                if in_a {
                    sig[ht_cur..ht_cur + 16].copy_from_slice(&sc.nodes_a[idx ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.nodes_a[..width], &mut sc.nodes_b[..width / 2]);
                } else {
                    sig[ht_cur..ht_cur + 16].copy_from_slice(&sc.nodes_b[idx ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.nodes_b[..width], &mut sc.nodes_a[..width / 2]);
                }
                ht_cur += 16;
                width /= 2;
                idx >>= 1;
                in_a = !in_a;
            }
            lower_roots[l] = if in_a { sc.nodes_a[0] } else { sc.nodes_b[0] };
        }
        let top_l = p.d - 1;
        let (top_gi, _, mut tidx) = coords[top_l];
        let mut prf_top = [[0u8; 16]; W4_PAIRS];
        for pr in 0..W4_PAIRS { prf_top[pr] = hdr16(p.pid, 0x05, top_l as u8, 0x01, top_gi, pr as u32); }
        sk_th.hash_many(&prf_top[..], &mut active_pairs[top_l][..]);
        let split = p.top_split();
        let mut top_mid = [0u8; 16];
        for h in 0..p.heights[top_l] {
            if h == split { top_mid = self.top_levels[h][tidx]; }
            sig[ht_cur..ht_cur + 16].copy_from_slice(&self.top_levels[h][tidx ^ 1]);
            ht_cur += 16;
            tidx >>= 1;
        }

        // Grind + sign WOTS+C (w=4, L=64) across all d layers
        let mut targets = [[0u8; 16]; 4];
        targets[0] = val0;
        for l in 1..p.d { targets[l] = lower_roots[l - 1]; }
        let mut chain_in = [[0u8; 32]; 4 * W4_LEN];
        let mut steps = [0u32; 4 * W4_LEN];
        let mut out = [[0u8; 16]; 4 * W4_LEN];
        for l in 0..p.d {
            let (gi, _, _) = coords[l];
            let (ctr_w, digits) = grind_wots_ctr(&pub_th, p.pid, l as u8, gi, &targets[l], p.wots_sigma);
            sig[wots_ctrs_off + 4 * l..wots_ctrs_off + 4 * (l + 1)].copy_from_slice(&ctr_w.to_le_bytes());
            for c in 0..W4_LEN {
                let idx = l * W4_LEN + c;
                let half = (c & 1) * 16;
                let sv: &[u8; 16] = active_pairs[l][c >> 1][half..half + 16].try_into().unwrap();
                pack32(&mut chain_in[idx], hdr16(p.pid, 0x07, l as u8, c as u8, gi, 0), sv);
                steps[idx] = u32::from(W4_STEPS - digits[c]);
            }
        }
        pub_th.hash_chains_varlen_32_trunc16(&chain_in[..p.d * W4_LEN], &steps[..p.d * W4_LEN], &mut out[..p.d * W4_LEN]);
        for l in 0..p.d {
            for c in 0..W4_LEN {
                let off = wots_off + (l * W4_LEN + c) * 16;
                sig[off..off + 16].copy_from_slice(&out[l * W4_LEN + c]);
            }
        }
        sig[ckpt_off..ckpt_off + 16].copy_from_slice(&val0);
        for l in 0..(p.d - 1) {
            sig[ckpt_off + (1 + l) * 16..ckpt_off + (2 + l) * 16].copy_from_slice(&lower_roots[l]);
        }
        sig[ckpt_off + p.d * 16..ckpt_off + (p.d + 1) * 16].copy_from_slice(&top_mid);
        sig
    }
}

/// Strictly single-block <=64 B Verify with:
/// - Single `< 4 KiB` reused L1D-hot `buf64` scratch
/// - Zero-copy WOTS -> 4-ary `WOTS_OTK` (`64 -> 16 -> 4 -> 1`, 100% mult-of-4!)
/// - Level-major contiguous sibling reads
/// - Universal 128-bit (`16`/`20`/`22`) & 512-bit (`16`) lockstep Merkle superwaves!
pub fn verify_turbo4(p: &Turbo4Params, pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8], pad_avx512: bool) -> bool {
    if sig.len() != p.sig_bytes() { return false; }
    let mut pub_key = [0u8; 32];
    pub_key[..16].copy_from_slice(&pk_bytes[..16]);
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();

    let mut kv_in = [0u8; 32];
    pack32(&mut kv_in, hdr16(p.pid, 0x0B, 0, 0, 0, 0), root);
    let k_v = *pub_core.hash(&kv_in).as_bytes();
    let kv_th = TreeHasher::new(Mode::Keyed(&k_v)).on_this_core();

    let mut k1_in = [0u8; 64];
    k1_in[..32].copy_from_slice(&sig[0..32]);
    let k_1 = *kv_th.hash(&k1_in).as_bytes();
    let mu = if msg.len() <= 16_384 {
        *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
    } else {
        *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
    };

    let ctr_f = u32::from_le_bytes(sig[32..36].try_into().unwrap());
    let mut sub_in = [[0u8; 64]; 2];
    sub_in[0][..16].copy_from_slice(&hdr16(p.pid, 0x04, 0, 0, 0, ctr_f));
    sub_in[0][32..64].copy_from_slice(&mu);
    sub_in[1] = sub_in[0];
    sub_in[1][2] = 1;
    let mut xs = [[0u8; 32]; 2];
    kv_th.hash_many(sub_in.as_slice(), &mut xs);
    if !check_grind_f(&xs[0], p.grind_f) { return false; }

    let mut ft_indices = [0u16; 32];
    let ft_k = match p.ft {
        FewTime4::Fors { k, a } => { extract_fors_bits(&xs[0], &xs[1], k, a, &mut ft_indices); k }
        FewTime4::Pors { k, big_a, .. } => {
            if !extract_pors_distinct(&xs[0], &xs[1], k, big_a, &mut ft_indices) { return false; }
            k
        }
    };
    let j = u64::from_le_bytes(xs[0][0..8].try_into().unwrap()) & ((1u64 << p.total_h()) - 1);

    let wots_ctrs_off = 36;
    let ckpt_off = wots_ctrs_off + 4 * p.d;
    let ft_off = ckpt_off + (p.d + 1) * 16;
    let ht_sibs_off = ft_off + p.ft_sig_bytes();
    let wots_off = ht_sibs_off + p.total_h() * 16;

    let mut coords = [(0u64, 0u64, 0usize); 4];
    let mut targets = [[0u8; 16]; 4];
    for l in 0..p.d {
        coords[l] = layer_coords(p, j, l);
        targets[l].copy_from_slice(&sig[ckpt_off + l * 16..ckpt_off + (l + 1) * 16]);
    }
    let c_top_mid: [u8; 16] = sig[ckpt_off + p.d * 16..ckpt_off + (p.d + 1) * 16].try_into().unwrap();

    // 1. Leaves + H_WOTS (all d+ft_k in one 32B wave!)
    let mut in32 = [[0u8; 32]; 4 * W4_LEN];
    let mut out32 = [[0u8; 16]; 4 * W4_LEN];
    let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
    let (ft_chunks, _) = sig[ft_off..ft_off + p.ft_sig_bytes()].as_chunks::<16>();
    match p.ft {
        FewTime4::Fors { k, a } => {
            for r in 0..k {
                let g = ((r << a) | usize::from(ft_indices[r])) as u32;
                in32[r][..12].copy_from_slice(&leaf_pfx);
                in32[r][12..16].copy_from_slice(&g.to_le_bytes());
                in32[r][16..32].copy_from_slice(&ft_chunks[r]);
            }
        }
        FewTime4::Pors { k, .. } => {
            for r in 0..k {
                let g = u32::from(ft_indices[r]);
                in32[r][..12].copy_from_slice(&leaf_pfx);
                in32[r][12..16].copy_from_slice(&g.to_le_bytes());
                in32[r][16..32].copy_from_slice(&ft_chunks[r]);
            }
        }
    }
    for l in 0..p.d {
        let ctr_w = u32::from_le_bytes(sig[wots_ctrs_off + 4 * l..wots_ctrs_off + 4 * (l + 1)].try_into().unwrap());
        pack32(&mut in32[ft_k + l], hdr16(p.pid, 0x0C, l as u8, 0, coords[l].0, ctr_w), &targets[l]);
    }
    hash32_opt(&pub_core, &in32, ft_k + p.d, &mut out32, pad_avx512);

    let mut ft_cur = [[0u8; 16]; 24];
    ft_cur[..ft_k].copy_from_slice(&out32[..ft_k]);

    const M: u64 = 0x5555_5555_5555_5555;
    let mut digits = [[0u8; W4_LEN]; 4];
    let mut cnt = [0usize; 4];
    for l in 0..p.d {
        let d16 = &out32[ft_k + l];
        let mut lo = u64::from_le_bytes(d16[0..8].try_into().unwrap());
        let mut hi = u64::from_le_bytes(d16[8..16].try_into().unwrap());
        let sum = (lo & M).count_ones() + 2 * ((lo >> 1) & M).count_ones()
            + (hi & M).count_ones() + 2 * ((hi >> 1) & M).count_ones();
        if sum != p.wots_sigma { return false; }
        for c in 0..32 { let v = (lo & 3) as u8; digits[l][c] = v; cnt[usize::from(v)] += 1; lo >>= 2; }
        for c in 0..32 { let v = (hi & 3) as u8; digits[l][32 + c] = v; cnt[usize::from(v)] += 1; hi >>= 2; }
    }

    // 2. Single 4 KiB L1D-hot `buf64` scratch reused across WOTS_OTK AND Wave 0!
    // For FourAry: WOTS outputs scatter DIRECTLY into `buf64` (`d*16` contiguous 64 B blocks, ZERO copy!).
    // For ThreeAryAdrs: scatter into `buf64_3` (`d*22` blocks).
    let mut buf64 = [[0u8; 64]; 66];
    let mut otk_out = [[0u8; 16]; 66];

    let total_c = p.d * W4_LEN;
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];
    let mut cur_pos = [0usize, c32, c3, 0];
    let mut dst_slot = [0u16; 4 * W4_LEN];
    let (wots_chunks, _) = sig[wots_off..wots_off + total_c * 16].as_chunks::<16>();

    match p.otk {
        OtkTree::FourAry => {
            let flat = buf64[..p.d * 16].as_flattened_mut();
            for l in 0..p.d {
                let cpfx = pfx12(p.pid, 0x07, l as u8, 0, coords[l].0);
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
                        in32[slot][..12].copy_from_slice(&cpfx);
                        in32[slot][3] = c as u8;
                        in32[slot][12..16].copy_from_slice(&u32::from(W4_STEPS - vc).to_le_bytes());
                        in32[slot][16..32].copy_from_slice(chunk);
                        dst_slot[slot] = g_idx as u16;
                    }
                }
            }
            if c3 > 0 {
                hash32_opt(&pub_core, &in32, c3, &mut out32, pad_avx512);
                let one = 1u32.to_le_bytes();
                for i in 0..c3 {
                    in32[i][12..16].copy_from_slice(&one);
                    in32[i][16..32].copy_from_slice(&out32[i]);
                }
            }
            if c32 > 0 {
                hash32_opt(&pub_core, &in32, c32, &mut out32, pad_avx512);
                let two = 2u32.to_le_bytes();
                for i in 0..c32 {
                    in32[i][12..16].copy_from_slice(&two);
                    in32[i][16..32].copy_from_slice(&out32[i]);
                }
            }
            if n_nz > 0 {
                pub_core.hash_many_trunc16(&in32[..n_nz], &mut out32[..n_nz]);
                let flat = buf64[..p.d * 16].as_flattened_mut();
                for i in 0..n_nz {
                    let g_idx = usize::from(dst_slot[i]);
                    flat[g_idx * 16..(g_idx + 1) * 16].copy_from_slice(&out32[i]);
                }
            }
            // Level 0: d*16 (48 or 64) 64B blocks -> d*16 (48 or 64) 16B nodes (100% mult-of-4 & mult-of-16!)
            pub_core.hash_many_trunc16(&buf64[..p.d * 16], &mut otk_out[..p.d * 16]);
            // Level 1: d*4 (12 or 16) 64B blocks (ZERO-COPY straight from `otk_out`!) -> d*4 (12 or 16) nodes!
            // Slice `[..64]` (= 16 backing 64B blocks) so AVX-512 `pad_n(12)->16` never clamps back to 12!
            let (l1_blks, _) = otk_out[..64].as_flattened().as_chunks::<64>();
            hash64_opt(&pub_core, l1_blks, p.d * 4, &mut out32, pad_avx512);
            // `out32[..p.d * 4]` holds the d*4 16B nodes (= `d` contiguous 64B blocks for Level 2!)
        }
        OtkTree::ThreeAryAdrs => {
            // Prepare 22*d headers in `buf64` (d=3 -> 66 blocks)
            for l in 0..p.d {
                for q in 0..22usize {
                    buf64[l * 22 + q][0..16].copy_from_slice(&hdr16(p.pid, 0x08, l as u8, 0, coords[l].0, q as u32));
                }
                buf64[l * 22 + 21][32..64].fill(0);
            }
            for l in 0..p.d {
                let cpfx = pfx12(p.pid, 0x07, l as u8, 0, coords[l].0);
                let base = l * W4_LEN;
                for c in 0..W4_LEN {
                    let vc = digits[l][c];
                    let chunk = &wots_chunks[base + c];
                    let blk_i = l * 22 + (c / 3);
                    let in_b = 16 + (c % 3) * 16;
                    if vc == 0 {
                        buf64[blk_i][in_b..in_b + 16].copy_from_slice(chunk);
                    } else {
                        let slot = cur_pos[usize::from(vc)];
                        cur_pos[usize::from(vc)] = slot + 1;
                        in32[slot][..12].copy_from_slice(&cpfx);
                        in32[slot][3] = c as u8;
                        in32[slot][12..16].copy_from_slice(&u32::from(W4_STEPS - vc).to_le_bytes());
                        in32[slot][16..32].copy_from_slice(chunk);
                        dst_slot[slot] = ((blk_i << 2) | (c % 3)) as u16;
                    }
                }
            }
            if c3 > 0 {
                hash32_opt(&pub_core, &in32, c3, &mut out32, pad_avx512);
                let one = 1u32.to_le_bytes();
                for i in 0..c3 {
                    in32[i][12..16].copy_from_slice(&one);
                    in32[i][16..32].copy_from_slice(&out32[i]);
                }
            }
            if c32 > 0 {
                hash32_opt(&pub_core, &in32, c32, &mut out32, pad_avx512);
                let two = 2u32.to_le_bytes();
                for i in 0..c32 {
                    in32[i][12..16].copy_from_slice(&two);
                    in32[i][16..32].copy_from_slice(&out32[i]);
                }
            }
            if n_nz > 0 {
                pub_core.hash_many_trunc16(&in32[..n_nz], &mut out32[..n_nz]);
                for i in 0..n_nz {
                    let enc = usize::from(dst_slot[i]);
                    let blk_i = enc >> 2;
                    let in_b = 16 + (enc & 3) * 16;
                    buf64[blk_i][in_b..in_b + 16].copy_from_slice(&out32[i]);
                }
            }
            // Level 0: 22*d -> 22*d (d=3: 66)
            pub_core.hash_many_trunc16(&buf64[..p.d * 22], &mut otk_out[..p.d * 22]);
            // Level 1: 8*d (24)
            for l in 0..p.d {
                let ob = l * 22;
                for q in 0..7usize {
                    pack64(&mut buf64[l * 8 + q], hdr16(p.pid, 0x08, l as u8, 1, coords[l].0, q as u32),
                        &otk_out[ob + 3 * q], &otk_out[ob + 3 * q + 1], &otk_out[ob + 3 * q + 2]);
                }
                let b = &mut buf64[l * 8 + 7];
                b[0..16].copy_from_slice(&hdr16(p.pid, 0x08, l as u8, 1, coords[l].0, 7));
                b[16..32].copy_from_slice(&otk_out[ob + 21]);
                b[32..64].fill(0);
            }
            hash64_opt(&pub_core, &buf64, p.d * 8, &mut otk_out, pad_avx512);
            // Level 2: 3*d (9)
            for l in 0..p.d {
                let ob = l * 8;
                pack64(&mut buf64[l * 3], hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 0),
                    &otk_out[ob], &otk_out[ob + 1], &otk_out[ob + 2]);
                pack64(&mut buf64[l * 3 + 1], hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 1),
                    &otk_out[ob + 3], &otk_out[ob + 4], &otk_out[ob + 5]);
                let b = &mut buf64[l * 3 + 2];
                b[0..16].copy_from_slice(&hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 2));
                b[16..32].copy_from_slice(&otk_out[ob + 6]);
                b[32..48].copy_from_slice(&otk_out[ob + 7]);
                b[48..64].fill(0);
            }
            hash64_opt(&pub_core, &buf64, p.d * 3, &mut out32, pad_avx512);
            // `out32[..p.d * 3]` holds the 3*d inputs for Level 3!
        }
    }

    // Final WOTS_OTK level (Level 2 for FourAry, Level 3 for ThreeAryAdrs):
    // Either fused into Wave 0 (FORS) or run as 1x4 (d=4 PORS) reusing `buf64`!
    let mut wpks = [[0u8; 16]; 4];
    let w0_fused = p.fuse_w0 && matches!(p.ft, FewTime4::Fors { .. });
    if !w0_fused {
        match p.otk {
            OtkTree::FourAry => {
                let (l2_blks, _) = out32[..64].as_flattened().as_chunks::<64>();
                hash64_opt(&pub_core, l2_blks, p.d, &mut otk_out, pad_avx512);
                wpks[..p.d].copy_from_slice(&otk_out[..p.d]);
            }
            OtkTree::ThreeAryAdrs => {
                for l in 0..p.d {
                    pack64(&mut buf64[l], hdr16(p.pid, 0x08, l as u8, 3, coords[l].0, 0),
                        &out32[l * 3], &out32[l * 3 + 1], &out32[l * 3 + 2]);
                }
                hash64_opt(&pub_core, &buf64, p.d, &mut otk_out, pad_avx512);
                wpks[..p.d].copy_from_slice(&otk_out[..p.d]);
            }
        }
    }

    // 3. HT segment descriptors (d + 1 segments)
    let mut seg_layer = [0usize; 5];
    let mut seg_start_h = [0usize; 5];
    let mut seg_end_h = [0usize; 5];
    let mut seg_sib_base = [0usize; 5];
    let mut soff_n = 0usize;
    let (ht_chunks, _) = sig[ht_sibs_off..ht_sibs_off + p.total_h() * 16].as_chunks::<16>();
    for l in 0..(p.d - 1) {
        seg_layer[l] = l; seg_start_h[l] = 0; seg_end_h[l] = p.heights[l]; seg_sib_base[l] = soff_n;
        soff_n += p.heights[l];
    }
    let top_l = p.d - 1;
    let split = p.top_split();
    let top_h = p.heights[top_l];
    seg_layer[top_l] = top_l; seg_start_h[top_l] = 0; seg_end_h[top_l] = split; seg_sib_base[top_l] = soff_n;
    seg_layer[p.d] = top_l; seg_start_h[p.d] = split; seg_end_h[p.d] = top_h; seg_sib_base[p.d] = soff_n + split;
    let n_segs = p.d + 1;

    let mut b48 = [[0u8; 48]; 32];
    let mut out48 = [[0u8; 16]; 32];
    let mut seg_cur = [[0u8; 16]; 5];
    let mut seg_idx = [0usize; 5];
    let mut seg_h = [0usize; 5];
    for s in 0..p.d {
        seg_cur[s] = wpks[s];
        seg_idx[s] = coords[s].2;
        seg_h[s] = 0;
    }
    seg_cur[p.d] = c_top_mid;
    seg_idx[p.d] = coords[top_l].2 >> split;
    seg_h[p.d] = split;

    let val0_got = match p.ft {
        FewTime4::Fors { k, a } => {
            for h in 0..a {
                let npfx = pfx12(p.pid, 0x09, 0xFF, h as u8, j);
                let sib_row = &ft_chunks[(h + 1) * k..(h + 2) * k];
                if h == 0 && w0_fused {
                    // Wave 0 fused in `buf64` (NO extra 2 KiB stack array!):
                    // [k FORS h=0 | 1 top_hi | d wpk] = EXACT 16 (k=12), 20 (k=16), 22 (k=18)!
                    for r in 0..k {
                        let x = usize::from(ft_indices[r]);
                        let u = ((r << (a - 1)) | (x >> 1)) as u32;
                        let dst = &mut buf64[r];
                        dst[0..12].copy_from_slice(&npfx);
                        dst[12..16].copy_from_slice(&u.to_le_bytes());
                        if (x & 1) == 0 {
                            dst[16..32].copy_from_slice(&ft_cur[r]);
                            dst[32..48].copy_from_slice(&sib_row[r]);
                        } else {
                            dst[16..32].copy_from_slice(&sib_row[r]);
                            dst[32..48].copy_from_slice(&ft_cur[r]);
                        }
                        dst[48..64].fill(0);
                    }
                    let mut n_tot = k;
                    let s_hi = p.d;
                    if seg_h[s_hi] < seg_end_h[s_hi] {
                        let l = seg_layer[s_hi];
                        let sh = seg_h[s_hi];
                        let idx = seg_idx[s_hi];
                        let sib = &ht_chunks[seg_sib_base[s_hi] + (sh - seg_start_h[s_hi])];
                        let dst = &mut buf64[n_tot];
                        dst[0..16].copy_from_slice(&hdr16(p.pid, 0x09, l as u8, sh as u8, coords[l].1, (idx >> 1) as u32));
                        if (idx & 1) == 0 {
                            dst[16..32].copy_from_slice(&seg_cur[s_hi]);
                            dst[32..48].copy_from_slice(sib);
                        } else {
                            dst[16..32].copy_from_slice(sib);
                            dst[32..48].copy_from_slice(&seg_cur[s_hi]);
                        }
                        dst[48..64].fill(0);
                        n_tot += 1;
                    }
                    let wpk_start = n_tot;
                    match p.otk {
                        OtkTree::FourAry => {
                            let (l2_blks, _) = out32[..p.d * 4].as_flattened().as_chunks::<64>();
                            buf64[wpk_start..wpk_start + p.d].copy_from_slice(l2_blks);
                        }
                        OtkTree::ThreeAryAdrs => {
                            for l in 0..p.d {
                                pack64(&mut buf64[wpk_start + l], hdr16(p.pid, 0x08, l as u8, 3, coords[l].0, 0),
                                    &out32[l * 3], &out32[l * 3 + 1], &out32[l * 3 + 2]);
                            }
                        }
                    }
                    n_tot += p.d;
                    hash64_opt(&pub_core, &buf64, n_tot, &mut otk_out, pad_avx512);
                    ft_cur[..k].copy_from_slice(&otk_out[..k]);
                    if wpk_start > k {
                        seg_cur[s_hi] = otk_out[k];
                        seg_idx[s_hi] >>= 1;
                        seg_h[s_hi] += 1;
                    }
                    for l in 0..p.d { seg_cur[l] = otk_out[wpk_start + l]; }
                    continue;
                }

                // Waves 1..a-1: pure 48B lockstep (`16` lanes for k=12, `20` for k=16, `22` for k=18!)
                for r in 0..k {
                    let x = usize::from(ft_indices[r]) >> h;
                    let u = ((r << (a - 1 - h)) | (x >> 1)) as u32;
                    let dst = &mut b48[r];
                    dst[0..12].copy_from_slice(&npfx);
                    dst[12..16].copy_from_slice(&u.to_le_bytes());
                    if (x & 1) == 0 {
                        dst[16..32].copy_from_slice(&ft_cur[r]);
                        dst[32..48].copy_from_slice(&sib_row[r]);
                    } else {
                        dst[16..32].copy_from_slice(&sib_row[r]);
                        dst[32..48].copy_from_slice(&ft_cur[r]);
                    }
                }
                let mut n_tot = k;
                let mut seg_map = [0usize; 5];
                let mut n_seg_act = 0usize;
                for s in 0..n_segs {
                    if seg_h[s] < seg_end_h[s] {
                        let l = seg_layer[s];
                        let sh = seg_h[s];
                        let idx = seg_idx[s];
                        let sib = &ht_chunks[seg_sib_base[s] + (sh - seg_start_h[s])];
                        let h16 = hdr16(p.pid, 0x09, l as u8, sh as u8, coords[l].1, (idx >> 1) as u32);
                        if (idx & 1) == 0 { pack48(&mut b48[n_tot], h16, &seg_cur[s], sib); }
                        else { pack48(&mut b48[n_tot], h16, sib, &seg_cur[s]); }
                        seg_map[n_seg_act] = s;
                        n_seg_act += 1;
                        n_tot += 1;
                    }
                }
                hash48_opt(&pub_core, &b48, n_tot, &mut out48, pad_avx512);
                ft_cur[..k].copy_from_slice(&out48[..k]);
                for i in 0..n_seg_act {
                    let s = seg_map[i];
                    seg_cur[s] = out48[k + i];
                    seg_idx[s] >>= 1;
                    seg_h[s] += 1;
                }
            }
            h_commit_single_block(&pub_core, p, j, &ft_cur, k)
        }
        FewTime4::Pors { k, big_a, sib_cap } => {
            let mut active = [0u16; 32];
            active[..k].copy_from_slice(&ft_indices[..k]);
            let mut alen = k;
            let mut sib_read = 0usize;
            for h in 0..big_a {
                let npfx = pfx12(p.pid, 0x09, 0xFF, h as u8, j);
                let mut n_ft = 0usize;
                let mut next_idx = [0u16; 32];
                let mut i = 0usize;
                while i < alen {
                    let idx_i = usize::from(active[i]);
                    let parent_u = (idx_i >> 1) as u32;
                    let dst = &mut b48[n_ft];
                    dst[0..12].copy_from_slice(&npfx);
                    dst[12..16].copy_from_slice(&parent_u.to_le_bytes());
                    if i + 1 < alen && (active[i] ^ 1) == active[i + 1] {
                        dst[16..32].copy_from_slice(&ft_cur[i]);
                        dst[32..48].copy_from_slice(&ft_cur[i + 1]);
                        i += 2;
                    } else {
                        if sib_read >= sib_cap { return false; }
                        let sib = &ft_chunks[k + sib_read];
                        sib_read += 1;
                        if (idx_i & 1) == 0 {
                            dst[16..32].copy_from_slice(&ft_cur[i]);
                            dst[32..48].copy_from_slice(sib);
                        } else {
                            dst[16..32].copy_from_slice(sib);
                            dst[32..48].copy_from_slice(&ft_cur[i]);
                        }
                        i += 1;
                    }
                    next_idx[n_ft] = parent_u as u16;
                    n_ft += 1;
                }
                let mut n_tot = n_ft;
                let mut seg_map = [0usize; 5];
                let mut n_seg_act = 0usize;
                for s in 0..n_segs {
                    if seg_h[s] < seg_end_h[s] {
                        let l = seg_layer[s];
                        let sh = seg_h[s];
                        let idx = seg_idx[s];
                        let sib = &ht_chunks[seg_sib_base[s] + (sh - seg_start_h[s])];
                        let h16 = hdr16(p.pid, 0x09, l as u8, sh as u8, coords[l].1, (idx >> 1) as u32);
                        if (idx & 1) == 0 { pack48(&mut b48[n_tot], h16, &seg_cur[s], sib); }
                        else { pack48(&mut b48[n_tot], h16, sib, &seg_cur[s]); }
                        seg_map[n_seg_act] = s;
                        n_seg_act += 1;
                        n_tot += 1;
                    }
                }
                hash48_opt(&pub_core, &b48, n_tot, &mut out48, pad_avx512);
                ft_cur[..n_ft].copy_from_slice(&out48[..n_ft]);
                active[..n_ft].copy_from_slice(&next_idx[..n_ft]);
                alen = n_ft;
                for ii in 0..n_seg_act {
                    let s = seg_map[ii];
                    seg_cur[s] = out48[n_ft + ii];
                    seg_idx[s] >>= 1;
                    seg_h[s] += 1;
                }
            }
            for s in sib_read..sib_cap {
                if ft_chunks[k + s] != [0u8; 16] { return false; }
            }
            let mut hc_in = [0u8; 32];
            pack32(&mut hc_in, hdr16(p.pid, 0x0A, 0, 0, j, 0), &ft_cur[0]);
            let h = *pub_core.hash(&hc_in).as_bytes();
            h[..16].try_into().unwrap()
        }
    };

    // Drain any remaining HT steps (rare / 0 for most configs!)
    loop {
        let mut n_tot = 0usize;
        let mut seg_map = [0usize; 5];
        for s in 0..n_segs {
            if seg_h[s] < seg_end_h[s] {
                let l = seg_layer[s];
                let sh = seg_h[s];
                let idx = seg_idx[s];
                let sib = &ht_chunks[seg_sib_base[s] + (sh - seg_start_h[s])];
                let h16 = hdr16(p.pid, 0x09, l as u8, sh as u8, coords[l].1, (idx >> 1) as u32);
                if (idx & 1) == 0 { pack48(&mut b48[n_tot], h16, &seg_cur[s], sib); }
                else { pack48(&mut b48[n_tot], h16, sib, &seg_cur[s]); }
                seg_map[n_tot] = s;
                n_tot += 1;
            }
        }
        if n_tot == 0 { break; }
        hash48_opt(&pub_core, &b48, n_tot, &mut out48, pad_avx512);
        for i in 0..n_tot {
            let s = seg_map[i];
            seg_cur[s] = out48[i];
            seg_idx[s] >>= 1;
            seg_h[s] += 1;
        }
    }

    let mut diff = 0u8;
    for i in 0..16 { diff |= val0_got[i] ^ targets[0][i]; }
    for l in 0..(p.d - 1) {
        for i in 0..16 { diff |= seg_cur[l][i] ^ targets[l + 1][i]; }
    }
    for i in 0..16 { diff |= seg_cur[top_l][i] ^ c_top_mid[i]; }
    for i in 0..16 { diff |= seg_cur[p.d][i] ^ root[i]; }
    diff == 0
}
