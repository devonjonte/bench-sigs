//! BLINCS-Turbo v3:
//! - WOTS+C (w=4, L=64, 4-POPCNT zero-table) with 3-WAVE FLAT `hash_many_32` (zero varlen!)
//! - Checkpointed Parallel Verify + Hybrid fused `h_commit` + `WOTS_OTK` (zero wasted NEON lanes!)
//! - Arch-aware SIMD wave padding (`pad16`/`pad32` on AVX-512, `pad20` on AArch64 NEON)
//! - Zero-alloc SignScratch & compact stack Verify (~12 KiB).
use blake3_servil_core::{Mode, convenience, throughput::TreeHasher};

pub const W4_LEN: usize = 64;
pub const W4_PAIRS: usize = 32;
pub const W4_STEPS: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FewTime {
    Fors { k: usize, a: usize },
    Pors { k: usize, big_a: usize, sib_cap: usize },
}

#[derive(Clone, Copy)]
pub struct TurboParams {
    pub name: &'static str,
    pub pid: u8,
    pub d: usize,
    pub heights: [usize; 4],
    pub ft: FewTime,
    pub grind_f: u32,
    pub wots_sigma: u32,
}

impl TurboParams {
    pub const fn total_h(&self) -> usize {
        let mut s = 0;
        let mut i = 0;
        while i < self.d { s += self.heights[i]; i += 1; }
        s
    }
    pub const fn top_split(&self) -> usize { self.heights[self.d - 1] / 2 }
    pub const fn ft_sig_bytes(&self) -> usize {
        match self.ft {
            FewTime::Fors { k, a } => k * (a + 1) * 16,
            FewTime::Pors { k, sib_cap, .. } => (k + sib_cap) * 16,
        }
    }
    /// FORS appends `wpk[0..d]` too (2*d + 1 checkpoints) so `h_commit` and `WOTS_OTK` fuse 100%;
    /// PORS uses d + 1 checkpoints (top-aligned HT onto PORS).
    pub const fn has_wpk_ckpts(&self) -> bool {
        matches!(self.ft, FewTime::Fors { .. })
    }
    pub const fn num_checkpoints(&self) -> usize {
        if self.has_wpk_ckpts() { 2 * self.d + 1 } else { self.d + 1 }
    }
    pub const fn sig_bytes(&self) -> usize {
        32 + 4 + 4 * self.d + self.ft_sig_bytes() + self.d * W4_LEN * 16 + self.total_h() * 16 + self.num_checkpoints() * 16
    }
}

/// Full q=10^10, 136.5b classical, 6,800 B (+4.9%), FORS 16x2^11 (5+6=11 exact NEON, 16-lane top waves!).
pub const TURBO_D3_FORS16_S66: TurboParams = TurboParams {
    name: "turbo_d3_f16_s66",
    pid: 0x67,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime::Fors { k: 16, a: 11 },
    grind_f: 12,
    wots_sigma: 66,
};

/// Full q=10^10, 136.5b classical, 6,800 B (+4.9%), S=64 for minimum verify work.
pub const TURBO_D3_FORS16_S64: TurboParams = TurboParams {
    name: "turbo_d3_f16_s64",
    pid: 0x68,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime::Fors { k: 16, a: 11 },
    grind_f: 12,
    wots_sigma: 64,
};

/// Full q=10^10, 135.8b classical, 6,896 B (+6.4%), FORS 18x2^10 (10 waves), S=66.
pub const TURBO_D3_FORS18_S66: TurboParams = TurboParams {
    name: "turbo_d3_f18_s66",
    pid: 0x61,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime::Fors { k: 18, a: 10 },
    grind_f: 15,
    wots_sigma: 66,
};

/// Full q=10^10, 135.8b classical, 6,896 B (+6.4%), FORS 18x2^10 (10 waves), S=64.
pub const TURBO_D3_FORS18_S64: TurboParams = TurboParams {
    name: "turbo_d3_f18_s64",
    pid: 0x69,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime::Fors { k: 18, a: 10 },
    grind_f: 15,
    wots_sigma: 64,
};

/// Full q=10^10, 137.8b classical (> 0x5F!), 6,720 B (+3.7%), top-aligned PORS+HT.
pub const TURBO_D3_PORS: TurboParams = TurboParams {
    name: "turbo_d3_pors",
    pid: 0x62,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTime::Pors { k: 19, big_a: 14, sib_cap: 171 },
    grind_f: 14,
    wots_sigma: 66,
};

/// Full q=10^10, 138.5b classical (> 0x5F!), -34% FASTER SIGN, 7,380 B (+13.9%).
pub const TURBO_D4_FAST: TurboParams = TurboParams {
    name: "turbo_d4_fast",
    pid: 0x65,
    d: 4,
    heights: [6, 6, 6, 15],
    ft: FewTime::Pors { k: 16, big_a: 14, sib_cap: 148 },
    grind_f: 12,
    wots_sigma: 68,
};

/// q=2^30 (~1B like leanSPHINCS), 137.9b classical, 6,592 B (+1.7%), -26% KeyGen, ultra-fast Verify.
pub const TURBO_D3_Q30: TurboParams = TurboParams {
    name: "turbo_d3_q30",
    pid: 0x63,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTime::Fors { k: 18, a: 9 },
    grind_f: 15,
    wots_sigma: 66,
};

/// q=2^30 (~1B), 137.9b classical, 6,896 B, -40% SIGN + ultra-fast Verify.
pub const TURBO_D3_Q30_FAST: TurboParams = TurboParams {
    name: "turbo_d3_q30_fast",
    pid: 0x64,
    d: 3,
    heights: [7, 7, 15, 0],
    ft: FewTime::Fors { k: 20, a: 9 },
    grind_f: 12,
    wots_sigma: 68,
};

#[inline(always)]
fn hdr16(pid: u8, tag: u8, layer: u8, h: u8, idx: u64, u: u32) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0] = pid; b[1] = tag; b[2] = layer; b[3] = h;
    b[4..12].copy_from_slice(&idx.to_le_bytes());
    b[12..16].copy_from_slice(&u.to_le_bytes());
    b
}

#[inline(always)]
fn pfx12(pid: u8, tag: u8, layer: u8, h: u8, idx: u64) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0] = pid; b[1] = tag; b[2] = layer; b[3] = h;
    b[4..12].copy_from_slice(&idx.to_le_bytes());
    b
}

#[inline(always)]
fn pack32(dst: &mut [u8; 32], hdr: [u8; 16], x: &[u8; 16]) {
    dst[..16].copy_from_slice(&hdr);
    dst[16..32].copy_from_slice(x);
}

#[inline(always)]
fn pack48(dst: &mut [u8; 48], hdr: [u8; 16], a: &[u8; 16], b: &[u8; 16]) {
    dst[..16].copy_from_slice(&hdr);
    dst[16..32].copy_from_slice(a);
    dst[32..48].copy_from_slice(b);
}

#[inline(always)]
fn pack64(dst: &mut [u8; 64], hdr: [u8; 16], a: &[u8; 16], b: &[u8; 16], c: &[u8; 16]) {
    dst[..16].copy_from_slice(&hdr);
    dst[16..32].copy_from_slice(a);
    dst[32..48].copy_from_slice(b);
    dst[48..64].copy_from_slice(c);
}

#[inline(always)]
fn hash32_opt(th: &TreeHasher, inp: &[[u8; 32]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    if n == 0 { return; }
    if pad_avx512 {
        if n >= 2 && n < 16 && inp.len() >= 16 { th.hash_many_trunc16(&inp[..16], &mut out[..16]); return; }
        if n >= 17 && n < 32 && inp.len() >= 32 { th.hash_many_trunc16(&inp[..32], &mut out[..32]); return; }
    }
    #[cfg(target_arch = "aarch64")]
    if (n == 18 || n == 19) && inp.len() >= 20 { th.hash_many_trunc16(&inp[..20], &mut out[..20]); return; }
    th.hash_many_trunc16(&inp[..n], &mut out[..n]);
}

#[inline(always)]
fn hash48_opt(th: &TreeHasher, inp: &[[u8; 48]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    if n == 0 { return; }
    if pad_avx512 {
        if n >= 2 && n < 16 && inp.len() >= 16 { th.hash_many_trunc16(&inp[..16], &mut out[..16]); return; }
        if n >= 17 && n < 32 && inp.len() >= 32 { th.hash_many_trunc16(&inp[..32], &mut out[..32]); return; }
    }
    #[cfg(target_arch = "aarch64")]
    if (n == 18 || n == 19) && inp.len() >= 20 { th.hash_many_trunc16(&inp[..20], &mut out[..20]); return; }
    th.hash_many_trunc16(&inp[..n], &mut out[..n]);
}

#[inline(always)]
fn hash64_opt(th: &TreeHasher, inp: &[[u8; 64]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    if n == 0 { return; }
    if pad_avx512 {
        if n >= 2 && n < 16 && inp.len() >= 16 { th.hash_many_trunc16(&inp[..16], &mut out[..16]); return; }
        if n >= 17 && n < 32 && inp.len() >= 32 { th.hash_many_trunc16(&inp[..32], &mut out[..32]); return; }
    }
    #[cfg(target_arch = "aarch64")]
    if (n == 18 || n == 19) && inp.len() >= 20 { th.hash_many_trunc16(&inp[..20], &mut out[..20]); return; }
    th.hash_many_trunc16(&inp[..n], &mut out[..n]);
}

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

pub struct TurboSignScratch {
    pairs: Vec<[u8; 32]>,
    b32: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    prf_in: Vec<[u8; 16]>,
    states: Vec<[u8; 16]>,
    m64: Vec<[u8; 64]>,
    b21: Vec<[u8; 16]>,
    b7: Vec<[u8; 16]>,
    b2: Vec<[u8; 16]>,
    m48: Vec<[u8; 48]>,
    bp: Vec<[u8; 16]>,
    nodes_a: Vec<[u8; 16]>,
    nodes_b: Vec<[u8; 16]>,
}

impl TurboSignScratch {
    pub fn new() -> Self {
        let max_t = 32768usize;
        let max_tile = 256usize;
        Self {
            pairs: vec![[0u8; 32]; max_t / 2],
            b32: vec![[0u8; 32]; max_t],
            cur: vec![[0u8; 16]; max_t],
            next: vec![[0u8; 16]; max_t / 2],
            prf_in: vec![[0u8; 16]; max_tile * W4_PAIRS],
            states: vec![[0u8; 16]; max_tile * W4_LEN],
            m64: vec![[0u8; 64]; max_tile * 21],
            b21: vec![[0u8; 16]; max_tile * 21],
            b7: vec![[0u8; 16]; max_tile * 7],
            b2: vec![[0u8; 16]; max_tile * 2],
            m48: vec![[0u8; 48]; max_tile],
            bp: vec![[0u8; 16]; max_tile],
            nodes_a: vec![[0u8; 16]; max_tile],
            nodes_b: vec![[0u8; 16]; max_tile / 2],
        }
    }
}

fn compute_wots64_tile(sk_th: &TreeHasher, pub_th: &TreeHasher, pid: u8, leaves: &[(u8, u64)], sc: &mut TurboSignScratch, out_pks: &mut [[u8; 16]]) {
    let n = leaves.len();
    let n_pairs = n * W4_PAIRS;
    let n_chains = n * W4_LEN;
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for p in 0..W4_PAIRS {
            sc.prf_in[idx * W4_PAIRS + p] = hdr16(pid, 0x05, l, 0x01, gi, p as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n_pairs], &mut sc.pairs[..n_pairs]);

    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let pbase = idx * W4_PAIRS;
        for p in 0..W4_PAIRS {
            let c0 = (2 * p) as u8;
            let s0: &[u8; 16] = sc.pairs[pbase + p][..16].try_into().unwrap();
            let s1: &[u8; 16] = sc.pairs[pbase + p][16..32].try_into().unwrap();
            pack32(&mut sc.b32[idx * W4_LEN + 2 * p], hdr16(pid, 0x07, l, c0, gi, 0), s0);
            pack32(&mut sc.b32[idx * W4_LEN + 2 * p + 1], hdr16(pid, 0x07, l, c0 + 1, gi, 0), s1);
        }
    }
    pub_th.hash_chains_32_trunc16(&sc.b32[..n_chains], u32::from(W4_STEPS), &mut sc.states[..n_chains]);

    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let s = idx * W4_LEN;
        let d = idx * 21;
        for u in 0..21 {
            pack64(&mut sc.m64[d + u], hdr16(pid, 0x08, l, 0, gi, u as u32), &sc.states[s + 3 * u], &sc.states[s + 3 * u + 1], &sc.states[s + 3 * u + 2]);
        }
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 21], &mut sc.b21[..n * 21]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let s = idx * 21;
        let d = idx * 7;
        for u in 0..7 {
            pack64(&mut sc.m64[d + u], hdr16(pid, 0x08, l, 1, gi, u as u32), &sc.b21[s + 3 * u], &sc.b21[s + 3 * u + 1], &sc.b21[s + 3 * u + 2]);
        }
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 7], &mut sc.b7[..n * 7]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let s = idx * 7;
        let prom = &sc.states[idx * W4_LEN + 63];
        pack64(&mut sc.m64[idx * 2], hdr16(pid, 0x08, l, 2, gi, 0), &sc.b7[s], &sc.b7[s + 1], &sc.b7[s + 2]);
        pack64(&mut sc.m64[idx * 2 + 1], hdr16(pid, 0x08, l, 2, gi, 1), &sc.b7[s + 3], &sc.b7[s + 4], &sc.b7[s + 5]);
        pack48(&mut sc.m48[idx], hdr16(pid, 0x08, l, 2, gi, 2), &sc.b7[s + 6], prom);
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 2], &mut sc.b2[..n * 2]);
    pub_th.hash_many_trunc16(&sc.m48[..n], &mut sc.bp[..n]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        pack64(&mut sc.m64[idx], hdr16(pid, 0x08, l, 3, gi, 0), &sc.b2[idx * 2], &sc.b2[idx * 2 + 1], &sc.bp[idx]);
    }
    pub_th.hash_many_trunc16(&sc.m64[..n], out_pks);
}

#[inline(always)]
fn layer_coords_turbo(p: &TurboParams, j: u64, l: usize) -> (u64, u64, usize) {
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

fn fold_fors_commit(th: &TreeHasher, pid: u8, j: u64, roots: &[[u8; 16]], k: usize) -> [u8; 16] {
    let mut cur = [[0u8; 16]; 24];
    cur[..k].copy_from_slice(&roots[..k]);
    let mut n = k;
    let mut h = 0u8;
    let mut m64 = [[0u8; 64]; 8];
    let mut out = [[0u8; 16]; 8];
    while n > 2 {
        let g = n / 3;
        let rem = n % 3;
        for u in 0..g {
            pack64(&mut m64[u], hdr16(pid, 0x0A, 0, h, j, u as u32), &cur[3 * u], &cur[3 * u + 1], &cur[3 * u + 2]);
        }
        th.hash_many_trunc16(&m64[..g], &mut out[..g]);
        for u in 0..g { cur[u] = out[u]; }
        for r in 0..rem { cur[g + r] = cur[3 * g + r]; }
        n = g + rem;
        h += 1;
    }
    if n == 1 { cur[0] } else {
        let pfx = pfx12(pid, 0x0A, 0, h, j);
        th.hash_merkle_path_16(&pfx, h, 0, &cur[0], &cur[1..2])
    }
}

pub struct TurboKeypair {
    pub p: TurboParams,
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

impl TurboKeypair {
    pub fn from_seed(p: TurboParams, seed: &[u8; 32]) -> Self {
        let sk_key = *convenience::hash_with(Mode::DeriveKey(p.name), seed).as_bytes();
        let mut s2 = *seed; s2[0] ^= p.pid;
        let pk_full = *convenience::hash_with(Mode::DeriveKey("turbo-pk"), &s2).as_bytes();
        let mut pk_seed = [0u8; 16];
        pk_seed.copy_from_slice(&pk_full[..16]);
        let mut pub_key = [0u8; 32];
        pub_key[..16].copy_from_slice(&pk_seed);

        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = TurboSignScratch::new();
        let top_l = (p.d - 1) as u8;
        let top_h = p.heights[p.d - 1];
        let top_leaves = 1usize << top_h;
        let mut leaves = vec![[0u8; 16]; top_leaves];
        let mut tile_ids = [(top_l, 0u64); 128];
        for base in (0..top_leaves).step_by(128) {
            for i in 0..128 { tile_ids[i] = (top_l, (base + i) as u64); }
            compute_wots64_tile(&sk_th, &pub_th, p.pid, &tile_ids, &mut sc, &mut leaves[base..base + 128]);
        }
        let mut top_levels = Vec::with_capacity(top_h + 1);
        top_levels.push(leaves);
        for h in 0..top_h {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            let pfx = pfx12(p.pid, 0x09, top_l, h as u8, 0);
            pub_th.hash_pairs_16_trunc16(&pfx, 0, prev, &mut next);
            top_levels.push(next);
        }
        let root = top_levels[top_h][0];
        let mut pk_bytes = [0u8; 32];
        pk_bytes[..16].copy_from_slice(&pk_seed);
        pk_bytes[16..32].copy_from_slice(&root);
        let mut kv_in = [0u8; 32];
        pack32(&mut kv_in, hdr16(p.pid, 0x0B, 0, 0, 0, 0), &root);
        let k_v = *pub_th.hash(&kv_in).as_bytes();
        Self { p, sk_key, pk_bytes, pub_key, k_v, top_levels }
    }

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut TurboSignScratch) -> Vec<u8> {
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
                        FewTime::Fors { k, a } => {
                            extract_fors_bits(cand, &cand1, k, a, &mut ft_indices);
                            break 'grind (c, *cand);
                        }
                        FewTime::Pors { k, big_a, sib_cap } => {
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

        let mut sig = vec![0u8; p.sig_bytes()];
        sig[0..32].copy_from_slice(salt);
        sig[32..36].copy_from_slice(&ctr_f.to_le_bytes());
        let wots_ctrs_off = 36;
        let ft_off = wots_ctrs_off + 4 * p.d;
        let wots_off = ft_off + p.ft_sig_bytes();
        let ht_sibs_off = wots_off + p.d * W4_LEN * 16;
        let ckpt_off = ht_sibs_off + p.total_h() * 16;

        let val0 = match p.ft {
            FewTime::Fors { k, a } => {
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
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.cur[..parents * 2], &mut sc.next[..parents]);
                    } else {
                        for r in 0..k {
                            let sidx = r * width + ((usize::from(ft_indices[r]) >> h) ^ 1);
                            sig[soff + r * 16..soff + (r + 1) * 16].copy_from_slice(&sc.next[sidx]);
                        }
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.next[..parents * 2], &mut sc.cur[..parents]);
                    }
                    in_cur = !in_cur;
                    width /= 2;
                }
                let roots = if in_cur { &sc.cur[..k] } else { &sc.next[..k] };
                fold_fors_commit(&pub_th, p.pid, j, roots, k)
            }
            FewTime::Pors { k, big_a, sib_cap } => {
                let t = 1usize << big_a;
                let prf_tpl = hdr16(p.pid, 0x05, 0xFF, 0x00, j, 0);
                sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..t / 2]);
                for r in 0..k {
                    let idx = usize::from(ft_indices[r]);
                    let pr = &sc.pairs[idx >> 1];
                    let half = (idx & 1) * 16;
                    sig[ft_off + r * 16..ft_off + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
                }
                let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
                for pr_i in 0..(t / 2) {
                    let pr = sc.pairs[pr_i];
                    let g0 = (2 * pr_i) as u32;
                    sc.b32[2 * pr_i][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i][12..16].copy_from_slice(&g0.to_le_bytes());
                    sc.b32[2 * pr_i][16..32].copy_from_slice(&pr[..16]);
                    sc.b32[2 * pr_i + 1][..12].copy_from_slice(&leaf_pfx);
                    sc.b32[2 * pr_i + 1][12..16].copy_from_slice(&(g0 + 1).to_le_bytes());
                    sc.b32[2 * pr_i + 1][16..32].copy_from_slice(&pr[16..32]);
                }
                pub_th.hash_many_trunc16(&sc.b32[..t], &mut sc.cur[..t]);
                let mut active = [0u16; 32];
                active[..k].copy_from_slice(&ft_indices[..k]);
                let mut alen = k;
                let mut sib_pos = 0usize;
                let sib_base = ft_off + k * 16;
                let mut width = t;
                let mut in_cur = true;
                for h in 0..big_a {
                    let src_lvl = if in_cur { &sc.cur[..width] } else { &sc.next[..width] };
                    let mut nlen = 0usize;
                    let mut i = 0usize;
                    while i < alen {
                        if i + 1 < alen && (active[i] ^ 1) == active[i + 1] {
                            active[nlen] = active[i] >> 1; nlen += 1; i += 2;
                        } else {
                            let sidx = usize::from(active[i] ^ 1);
                            sig[sib_base + sib_pos * 16..sib_base + (sib_pos + 1) * 16].copy_from_slice(&src_lvl[sidx]);
                            sib_pos += 1;
                            active[nlen] = active[i] >> 1; nlen += 1; i += 1;
                        }
                    }
                    alen = nlen;
                    let npfx = pfx12(p.pid, 0x09, 0xFF, h as u8, j);
                    if in_cur {
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.cur[..width], &mut sc.next[..width / 2]);
                    } else {
                        pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.next[..width], &mut sc.cur[..width / 2]);
                    }
                    in_cur = !in_cur;
                    width /= 2;
                }
                assert!(sib_pos <= sib_cap);
                if in_cur { sc.cur[0] } else { sc.next[0] }
            }
        };

        let mut coords = [(0u64, 0u64, 0usize); 4];
        for l in 0..p.d { coords[l] = layer_coords_turbo(&p, j, l); }
        let mut active_pairs = [[[0u8; 32]; W4_PAIRS]; 4];
        let mut lower_roots = [[0u8; 16]; 3];
        let mut active_wpks = [[0u8; 16]; 4];
        let mut cur_sib_off = ht_sibs_off;
        let mut ids_buf = [(0u8, 0u64); 256];
        for l in 0..(p.d - 1) {
            let h_l = p.heights[l];
            let leaves_l = 1usize << h_l;
            let (_, tree, local) = coords[l];
            let base = tree << h_l;
            for i in 0..leaves_l { ids_buf[i] = (l as u8, base + i as u64); }
            let mut tmp_nodes = [[0u8; 16]; 256];
            compute_wots64_tile(&sk_th, &pub_th, p.pid, &ids_buf[..leaves_l], sc, &mut tmp_nodes[..leaves_l]);
            active_wpks[l] = tmp_nodes[local];
            active_pairs[l].copy_from_slice(&sc.pairs[local * W4_PAIRS..(local + 1) * W4_PAIRS]);
            sc.nodes_a[..leaves_l].copy_from_slice(&tmp_nodes[..leaves_l]);
            let mut w = leaves_l;
            let mut in_a = true;
            for h in 0..h_l {
                let npfx = pfx12(p.pid, 0x09, l as u8, h as u8, tree);
                if in_a {
                    sig[cur_sib_off..cur_sib_off + 16].copy_from_slice(&sc.nodes_a[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.nodes_a[..w], &mut sc.nodes_b[..w / 2]);
                } else {
                    sig[cur_sib_off..cur_sib_off + 16].copy_from_slice(&sc.nodes_b[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&npfx, 0, &sc.nodes_b[..w], &mut sc.nodes_a[..w / 2]);
                }
                cur_sib_off += 16;
                in_a = !in_a;
                w /= 2;
            }
            lower_roots[l] = if in_a { sc.nodes_a[0] } else { sc.nodes_b[0] };
        }
        let top_l = p.d - 1;
        let top_h = p.heights[top_l];
        let (g_top, _, loc_top) = coords[top_l];
        active_wpks[top_l] = self.top_levels[0][loc_top];
        let mut pt_in = [[0u8; 16]; W4_PAIRS];
        for pr in 0..W4_PAIRS { pt_in[pr] = hdr16(p.pid, 0x05, top_l as u8, 0x01, g_top, pr as u32); }
        sk_th.hash_many(pt_in.as_slice(), &mut active_pairs[top_l]);
        for h in 0..top_h {
            sig[cur_sib_off..cur_sib_off + 16].copy_from_slice(&self.top_levels[h][(loc_top >> h) ^ 1]);
            cur_sib_off += 16;
        }
        let split = p.top_split();
        let top_mid = self.top_levels[split][loc_top >> split];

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
        if p.has_wpk_ckpts() {
            for l in 0..p.d {
                let off = ckpt_off + (p.d + 1 + l) * 16;
                sig[off..off + 16].copy_from_slice(&active_wpks[l]);
            }
        }
        sig
    }
}

/// Superwave Parallel Verify v3:
/// - 3-wave flat `hash_many_32` for WOTS+C (w=4) — ZERO `varlen` overhead!
/// - Hybrid fused `WOTS_OTK` + `h_commit` for FORS (with `wpk[0..d]` checkpoints: `bp` rides FREE inside FORS wave, `h_commit` fuses into `WOTS_OTK h=2,3`!).
/// - Arch-aware SIMD wave padding (`pad16`/`pad32` on AVX-512, `pad20` on AArch64 NEON).
pub fn verify_turbo(p: &TurboParams, pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8], use_bulk: bool, pad_avx512: bool) -> bool {
    if sig.len() != p.sig_bytes() { return false; }
    let mut pub_key = [0u8; 32];
    pub_key[..16].copy_from_slice(&pk_bytes[..16]);
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();
    let pub_wide = if use_bulk { TreeHasher::new(Mode::Keyed(&pub_key)) } else { TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core() };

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
        FewTime::Fors { k, a } => { extract_fors_bits(&xs[0], &xs[1], k, a, &mut ft_indices); k }
        FewTime::Pors { k, big_a, .. } => {
            if !extract_pors_distinct(&xs[0], &xs[1], k, big_a, &mut ft_indices) { return false; }
            k
        }
    };
    let j = u64::from_le_bytes(xs[0][0..8].try_into().unwrap()) & ((1u64 << p.total_h()) - 1);

    let wots_ctrs_off = 36;
    let ft_off = wots_ctrs_off + 4 * p.d;
    let wots_off = ft_off + p.ft_sig_bytes();
    let ht_sibs_off = wots_off + p.d * W4_LEN * 16;
    let ckpt_off = ht_sibs_off + p.total_h() * 16;

    let mut coords = [(0u64, 0u64, 0usize); 4];
    let mut targets = [[0u8; 16]; 4];
    for l in 0..p.d {
        coords[l] = layer_coords_turbo(p, j, l);
        targets[l].copy_from_slice(&sig[ckpt_off + l * 16..ckpt_off + (l + 1) * 16]);
    }
    let c_top_mid: [u8; 16] = sig[ckpt_off + p.d * 16..ckpt_off + (p.d + 1) * 16].try_into().unwrap();
    let mut c_wpk = [[0u8; 16]; 4];
    if p.has_wpk_ckpts() {
        for l in 0..p.d {
            let off = ckpt_off + (p.d + 1 + l) * 16;
            c_wpk[l].copy_from_slice(&sig[off..off + 16]);
        }
    }

    // 1. Leaves + H_WOTS in one flat batch
    let mut in32 = [[0u8; 32]; 4 * W4_LEN];
    let mut out32 = [[0u8; 16]; 4 * W4_LEN];
    let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
    let (ft_chunks, _) = sig[ft_off..ft_off + p.ft_sig_bytes()].as_chunks::<16>();
    match p.ft {
        FewTime::Fors { k, a } => {
            for r in 0..k {
                let g = ((r << a) | usize::from(ft_indices[r])) as u32;
                in32[r][..12].copy_from_slice(&leaf_pfx);
                in32[r][12..16].copy_from_slice(&g.to_le_bytes());
                in32[r][16..32].copy_from_slice(&ft_chunks[r]);
            }
        }
        FewTime::Pors { k, .. } => {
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

    // 2. 3-WAVE FLAT `hash_many_32` for WOTS+C (w=4): [0..c3) vc=3, [c3..c3+c2) vc=2, [c3+c2..n_nz) vc=1!
    let total_c = p.d * W4_LEN;
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];
    let mut cur_pos = [0usize, c32, c3, 0]; // index by vc: 3->0, 2->c3, 1->c3+c2
    let mut endpoints = [[0u8; 16]; 4 * W4_LEN];
    let mut dst_idx = [0u8; 4 * W4_LEN];
    let (wots_chunks, _) = sig[wots_off..wots_off + total_c * 16].as_chunks::<16>();
    for l in 0..p.d {
        let cpfx = pfx12(p.pid, 0x07, l as u8, 0, coords[l].0);
        let base = l * W4_LEN;
        for c in 0..W4_LEN {
            let vc = digits[l][c];
            let chunk = &wots_chunks[base + c];
            if vc == 0 {
                endpoints[base + c] = *chunk;
            } else {
                let slot = cur_pos[usize::from(vc)];
                cur_pos[usize::from(vc)] = slot + 1;
                in32[slot][..12].copy_from_slice(&cpfx);
                in32[slot][3] = c as u8;
                in32[slot][12..16].copy_from_slice(&u32::from(W4_STEPS - vc).to_le_bytes());
                in32[slot][16..32].copy_from_slice(chunk);
                dst_idx[slot] = (base + c) as u8;
            }
        }
    }
    if c3 > 0 {
        hash32_opt(&pub_wide, &in32, c3, &mut out32, pad_avx512);
        let one = 1u32.to_le_bytes();
        for i in 0..c3 {
            in32[i][12..16].copy_from_slice(&one);
            in32[i][16..32].copy_from_slice(&out32[i]);
        }
    }
    if c32 > 0 {
        hash32_opt(&pub_wide, &in32, c32, &mut out32, pad_avx512);
        let two = 2u32.to_le_bytes();
        for i in 0..c32 {
            in32[i][12..16].copy_from_slice(&two);
            in32[i][16..32].copy_from_slice(&out32[i]);
        }
    }
    if n_nz > 0 {
        pub_wide.hash_many_trunc16(&in32[..n_nz], &mut out32[..n_nz]);
        for i in 0..n_nz { endpoints[usize::from(dst_idx[i])] = out32[i]; }
    }

    // 3. Fused d-layer WOTS_OTK levels 0 & 1 (64 -> 21 -> 7)
    let mut m64 = [[0u8; 64]; 4 * 21];
    let mut b21 = [[0u8; 16]; 4 * 21];
    for l in 0..p.d {
        let gi = coords[l].0;
        let s = l * W4_LEN;
        let dst = l * 21;
        for u in 0..21 {
            pack64(&mut m64[dst + u], hdr16(p.pid, 0x08, l as u8, 0, gi, u as u32), &endpoints[s + 3 * u], &endpoints[s + 3 * u + 1], &endpoints[s + 3 * u + 2]);
        }
    }
    pub_wide.hash_many_trunc16(&m64[..p.d * 21], &mut b21[..p.d * 21]);

    let mut b7 = [[0u8; 16]; 32];
    for l in 0..p.d {
        let gi = coords[l].0;
        let s = l * 21;
        let dst = l * 7;
        for u in 0..7 {
            pack64(&mut m64[dst + u], hdr16(p.pid, 0x08, l as u8, 1, gi, u as u32), &b21[s + 3 * u], &b21[s + 3 * u + 1], &b21[s + 3 * u + 2]);
        }
    }
    hash64_opt(&pub_core, &m64, p.d * 7, &mut b7, pad_avx512);

    // 4. HT segment descriptors (d + 1 segments)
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
    let mut seg_h = [0usize; 5];
    seg_cur[p.d] = c_top_mid;
    seg_h[p.d] = split;

    let pack_ht_seg = |dst: &mut [u8; 48], s: usize, h: usize, cur_node: [u8; 16]| {
        let l = seg_layer[s];
        let (_, tree, local) = coords[l];
        let pfx = pfx12(p.pid, 0x09, l as u8, h as u8, tree);
        let u = (local >> (h + 1)) as u32;
        let sib = ht_chunks[seg_sib_base[s] + (h - seg_start_h[s])];
        dst[..12].copy_from_slice(&pfx);
        dst[12..16].copy_from_slice(&u.to_le_bytes());
        let mask = 0u128.wrapping_sub(((local >> h) & 1) as u128);
        let cw = u128::from_ne_bytes(cur_node);
        let sw = u128::from_ne_bytes(sib);
        dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
        dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
    };

    let mut diff = 0u8;
    let comp_val0: [u8; 16];
    match p.ft {
        FewTime::Fors { k, a } => {
            // Hybrid FORS+HT with `wpk[0..d]` checkpoints:
            // - All d+1 HT segments start at Wave 0 alongside FORS!
            // - The d `WOTS_OTK h=2` pairs (`bp`) ride FREE on the first wave where HT segments finish (or Wave a-1)!
            // - Then `h_commit` and `WOTS_OTK h=2,3` fuse completely into 2 small 64 B waves + 1 final pair!
            for l in 0..p.d { seg_cur[l] = c_wpk[l]; }
            let fors_npfx = pfx12(p.pid, 0x09, 0xFF, 0, j);
            for r in 0..k { b48[r][..12].copy_from_slice(&fors_npfx); }

            let mut bp = [[0u8; 16]; 4];
            let mut bp_done = false;
            let mut fh = 0usize;
            loop {
                let mut n = 0usize;
                let has_f = fh < a;
                if has_f {
                    let strip_n = (fh + 1) * k;
                    for r in 0..k {
                        let xl = usize::from(ft_indices[r]);
                        let u = (((r << a) | xl) >> (fh + 1)) as u32;
                        let sib = ft_chunks[strip_n + r];
                        let dst = &mut b48[r];
                        dst[3] = fh as u8;
                        dst[12..16].copy_from_slice(&u.to_le_bytes());
                        let mask = 0u128.wrapping_sub(((xl >> fh) & 1) as u128);
                        let cw = u128::from_ne_bytes(ft_cur[r]);
                        let sw = u128::from_ne_bytes(sib);
                        dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
                        dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
                    }
                    n = k;
                }
                let mut seg_map = [0usize; 5];
                let mut n_sm = 0usize;
                for s in 0..n_segs {
                    if seg_h[s] < seg_end_h[s] {
                        pack_ht_seg(&mut b48[n], s, seg_h[s], seg_cur[s]);
                        seg_map[n_sm] = s; n_sm += 1; n += 1;
                    }
                }
                let do_bp = !bp_done && n_sm == 0;
                let bp_base = n;
                if do_bp {
                    for l in 0..p.d {
                        pack48(&mut b48[n + l], hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 2), &b7[l * 7 + 6], &endpoints[l * W4_LEN + 63]);
                    }
                    n += p.d;
                    bp_done = true;
                }
                if n == 0 { break; }
                hash48_opt(&pub_core, &b48, n, &mut out48, pad_avx512);
                let base_s = if has_f { ft_cur[..k].copy_from_slice(&out48[..k]); fh += 1; k } else { 0 };
                for i in 0..n_sm {
                    let s = seg_map[i];
                    seg_cur[s] = out48[base_s + i];
                    seg_h[s] += 1;
                }
                if do_bp {
                    for l in 0..p.d { bp[l] = out48[bp_base + l]; }
                }
            }
            if !bp_done {
                for l in 0..p.d {
                    pack48(&mut b48[l], hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 2), &b7[l * 7 + 6], &endpoints[l * W4_LEN + 63]);
                }
                hash48_opt(&pub_core, &b48, p.d, &mut out48, pad_avx512);
                for l in 0..p.d { bp[l] = out48[l]; }
            }

            // FUSED FINAL FOLD: WOTS_OTK(h=2,3) + h_commit(h=0,1,2) in lockstep!
            // Call 1: g0 = k/3 h_commit(h=0) + 2*d WOTS_OTK(h=2) [for k=16, d=3: 5+6 = 11 EXACT 1x p11 NEON!]
            let g0 = k / 3;
            let rem0 = k % 3;
            for u in 0..g0 {
                pack64(&mut m64[u], hdr16(p.pid, 0x0A, 0, 0, j, u as u32), &ft_cur[3 * u], &ft_cur[3 * u + 1], &ft_cur[3 * u + 2]);
            }
            for l in 0..p.d {
                let gi = coords[l].0;
                let s = l * 7;
                pack64(&mut m64[g0 + l * 2], hdr16(p.pid, 0x08, l as u8, 2, gi, 0), &b7[s], &b7[s + 1], &b7[s + 2]);
                pack64(&mut m64[g0 + l * 2 + 1], hdr16(p.pid, 0x08, l as u8, 2, gi, 1), &b7[s + 3], &b7[s + 4], &b7[s + 5]);
            }
            let mut f1 = [[0u8; 16]; 32];
            hash64_opt(&pub_core, &m64, g0 + 2 * p.d, &mut f1, pad_avx512);

            let mut hc_cur = [[0u8; 16]; 12];
            hc_cur[..g0].copy_from_slice(&f1[..g0]);
            for r in 0..rem0 { hc_cur[g0 + r] = ft_cur[3 * g0 + r]; }
            let mut hc_n = g0 + rem0;
            let mut hc_h = 1u8;

            // Call 2: g1 = hc_n/3 h_commit(h=1) + d WOTS_OTK(h=3) -> comp_wpk[0..d]!
            let g1 = hc_n / 3;
            let rem1 = hc_n % 3;
            for u in 0..g1 {
                pack64(&mut m64[u], hdr16(p.pid, 0x0A, 0, hc_h, j, u as u32), &hc_cur[3 * u], &hc_cur[3 * u + 1], &hc_cur[3 * u + 2]);
            }
            for l in 0..p.d {
                pack64(&mut m64[g1 + l], hdr16(p.pid, 0x08, l as u8, 3, coords[l].0, 0), &f1[g0 + l * 2], &f1[g0 + l * 2 + 1], &bp[l]);
            }
            let mut f2 = [[0u8; 16]; 16];
            hash64_opt(&pub_core, &m64, g1 + p.d, &mut f2, pad_avx512);
            for l in 0..p.d {
                for i in 0..16 { diff |= f2[g1 + l][i] ^ c_wpk[l][i]; }
            }
            for u in 0..g1 { hc_cur[u] = f2[u]; }
            for r in 0..rem1 { hc_cur[g1 + r] = hc_cur[3 * g1 + r]; }
            hc_n = g1 + rem1;
            hc_h += 1;

            while hc_n > 2 {
                let g = hc_n / 3;
                let rem = hc_n % 3;
                for u in 0..g {
                    pack64(&mut m64[u], hdr16(p.pid, 0x0A, 0, hc_h, j, u as u32), &hc_cur[3 * u], &hc_cur[3 * u + 1], &hc_cur[3 * u + 2]);
                }
                hash64_opt(&pub_core, &m64, g, &mut f2, pad_avx512);
                for u in 0..g { hc_cur[u] = f2[u]; }
                for r in 0..rem { hc_cur[g + r] = hc_cur[3 * g + r]; }
                hc_n = g + rem;
                hc_h += 1;
            }
            comp_val0 = if hc_n == 1 {
                hc_cur[0]
            } else {
                let pfx = pfx12(p.pid, 0x0A, 0, hc_h, j);
                pub_core.hash_merkle_path_16(&pfx, hc_h, 0, &hc_cur[0], &hc_cur[1..2])
            };
        }
        FewTime::Pors { k, big_a, sib_cap } => {
            let mut b2 = [[0u8; 16]; 16];
            for l in 0..p.d {
                let gi = coords[l].0;
                let s = l * 7;
                pack64(&mut m64[l * 2], hdr16(p.pid, 0x08, l as u8, 2, gi, 0), &b7[s], &b7[s + 1], &b7[s + 2]);
                pack64(&mut m64[l * 2 + 1], hdr16(p.pid, 0x08, l as u8, 2, gi, 1), &b7[s + 3], &b7[s + 4], &b7[s + 5]);
            }
            hash64_opt(&pub_core, &m64, p.d * 2, &mut b2, pad_avx512);

            let mut active = [0u16; 24];
            active[..k].copy_from_slice(&ft_indices[..k]);
            let mut alen = k;
            let mut sib_pos = 0usize;
            let pors_npfx = pfx12(p.pid, 0x09, 0xFF, 0, j);
            for r in 0..k { b48[r][..12].copy_from_slice(&pors_npfx); }

            let mut seg_trigger = [0usize; 5];
            for s in 0..n_segs {
                let len_s = seg_end_h[s] - seg_start_h[s];
                seg_trigger[s] = big_a.saturating_sub(len_s);
            }

            let mut wots_done = false;
            for ph in 0..big_a {
                let mut next_active = [0u16; 24];
                let mut next_alen = 0usize;
                let mut i = 0usize;
                while i < alen {
                    let u_idx = active[i];
                    let parent = u_idx >> 1;
                    let dst = &mut b48[next_alen];
                    dst[..12].copy_from_slice(&pors_npfx);
                    dst[3] = ph as u8;
                    dst[12..16].copy_from_slice(&u32::from(parent).to_le_bytes());
                    if i + 1 < alen && (u_idx ^ 1) == active[i + 1] {
                        dst[16..32].copy_from_slice(&ft_cur[i]);
                        dst[32..48].copy_from_slice(&ft_cur[i + 1]);
                        i += 2;
                    } else {
                        if sib_pos >= sib_cap { return false; }
                        let sib = ft_chunks[k + sib_pos];
                        sib_pos += 1;
                        let mask = 0u128.wrapping_sub((u_idx & 1) as u128);
                        let cw = u128::from_ne_bytes(ft_cur[i]);
                        let sw = u128::from_ne_bytes(sib);
                        dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
                        dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
                        i += 1;
                    }
                    next_active[next_alen] = parent;
                    next_alen += 1;
                }
                let mut n = next_alen;
                if !wots_done {
                    for l in 0..p.d {
                        pack48(&mut b48[n + l], hdr16(p.pid, 0x08, l as u8, 2, coords[l].0, 2), &b7[l * 7 + 6], &endpoints[l * W4_LEN + 63]);
                    }
                    let base_w = n;
                    n += p.d;
                    hash48_opt(&pub_core, &b48, n, &mut out48, pad_avx512);
                    ft_cur[..next_alen].copy_from_slice(&out48[..next_alen]);
                    active[..next_alen].copy_from_slice(&next_active[..next_alen]);
                    alen = next_alen;
                    let mut wpk_out = [[0u8; 16]; 16];
                    for l in 0..p.d {
                        pack64(&mut m64[l], hdr16(p.pid, 0x08, l as u8, 3, coords[l].0, 0), &b2[l * 2], &b2[l * 2 + 1], &out48[base_w + l]);
                    }
                    hash64_opt(&pub_core, &m64, p.d, &mut wpk_out, pad_avx512);
                    for l in 0..p.d { seg_cur[l] = wpk_out[l]; }
                    wots_done = true;
                } else {
                    let mut seg_map = [0usize; 5];
                    let mut n_sm = 0usize;
                    for s in 0..n_segs {
                        if ph >= seg_trigger[s] && seg_h[s] < seg_end_h[s] {
                            pack_ht_seg(&mut b48[n], s, seg_h[s], seg_cur[s]);
                            seg_map[n_sm] = s; n_sm += 1; n += 1;
                        }
                    }
                    hash48_opt(&pub_core, &b48, n, &mut out48, pad_avx512);
                    ft_cur[..next_alen].copy_from_slice(&out48[..next_alen]);
                    active[..next_alen].copy_from_slice(&next_active[..next_alen]);
                    alen = next_alen;
                    for si in 0..n_sm {
                        let s = seg_map[si];
                        seg_cur[s] = out48[next_alen + si];
                        seg_h[s] += 1;
                    }
                }
            }
            let mut pad_nz = 0u8;
            for ch in &ft_chunks[k + sib_pos..k + sib_cap] {
                for &b in ch { pad_nz |= b; }
            }
            if pad_nz != 0 { return false; }
            comp_val0 = ft_cur[0];
        }
    }

    for i in 0..16 {
        diff |= comp_val0[i] ^ targets[0][i];
        for l in 0..(p.d - 1) { diff |= seg_cur[l][i] ^ targets[l + 1][i]; }
        diff |= seg_cur[top_l][i] ^ c_top_mid[i];
        diff |= seg_cur[p.d][i] ^ root[i];
    }
    std::hint::black_box(diff) == 0
}
