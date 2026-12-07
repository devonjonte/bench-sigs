//! Baseline `BLINCS-128-0x5F` (6,480 B) and `0x5F_par` (6,560 B = +80 B Checkpointed Parallel Verify), v2 zero-alloc + tight stack.
use blake3_servil_core::{Mode, convenience, throughput::TreeHasher};
use super::hc8::{WOTS_LEN, WOTS_STEPS, encode_wots, encode_wots_x4};

pub const FORS_K: usize = 16;
pub const FORS_A: usize = 10;
pub const FORS_T: usize = 1 << FORS_A;
pub const HT_LAYERS: usize = 4;
pub const HT_LOW_H: usize = 7;
pub const HT_LOW_LEAVES: usize = 1 << HT_LOW_H;
pub const HT_TOP_H: usize = 14;
pub const HT_TOP_LEAVES: usize = 1 << HT_TOP_H;
pub const WOTS_PAIRS: usize = WOTS_LEN / 2;

pub const SIG_BASE_LEN: usize = 32 + 11 * 256 + 4 * 768 + 35 * 16; // 6,480 B
pub const SIG_PAR_LEN: usize = SIG_BASE_LEN + 5 * 16; // 6,560 B (+80 B checkpoints)

#[inline]
fn keyed(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    *convenience::hash_with(Mode::Keyed(key), data).as_bytes()
}

#[inline]
fn domain_pfx12(tag: u8, layer: u8, h: u8, idx: u64) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0] = 0x5F; b[1] = tag; b[2] = layer; b[3] = h;
    b[4..12].copy_from_slice(&idx.to_le_bytes());
    b
}

#[inline]
fn domain_hdr16(tag: u8, layer: u8, h: u8, idx: u64, u: u32) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0] = 0x5F; b[1] = tag; b[2] = layer; b[3] = h;
    b[4..12].copy_from_slice(&idx.to_le_bytes());
    b[12..16].copy_from_slice(&u.to_le_bytes());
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

#[inline]
fn ct_eq_16(a: &[u8; 16], b: &[u8; 16]) -> bool {
    let mut d = 0u8;
    for i in 0..16 { d |= a[i] ^ b[i]; }
    std::hint::black_box(d) == 0
}

#[inline]
fn extract_fors_indices(x: &[u8; 32]) -> [u16; FORS_K] {
    let mut out = [0u16; FORS_K];
    let bytes = &x[8..28];
    for g in 0..4 {
        let w = u64::from(bytes[5 * g])
            | (u64::from(bytes[5 * g + 1]) << 8)
            | (u64::from(bytes[5 * g + 2]) << 16)
            | (u64::from(bytes[5 * g + 3]) << 24)
            | (u64::from(bytes[5 * g + 4]) << 32);
        out[4 * g] = (w & 0x3FF) as u16;
        out[4 * g + 1] = ((w >> 10) & 0x3FF) as u16;
        out[4 * g + 2] = ((w >> 20) & 0x3FF) as u16;
        out[4 * g + 3] = ((w >> 30) & 0x3FF) as u16;
    }
    out
}

#[inline]
fn layer_coords(j: u64, l: usize) -> (u64, u64, usize) {
    let shift = l * HT_LOW_H;
    let global = j >> shift;
    if l < 3 {
        (global, global >> HT_LOW_H, (global & 0x7F) as usize)
    } else {
        (global, 0, (global & 0x3FFF) as usize)
    }
}

/// Call `hash_many_trunc16` on `inp[..n]`; when `pad32` is true and `n in 17..=31` (and `inp.len() >= 32`),
/// invoke with 32 slots so Zen 5 takes the single 98 ns `x32` kernel instead of 140 ns `x16+x16`.
#[inline(always)]
fn hash48_opt(th: &TreeHasher, inp: &[[u8; 48]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    if pad_avx512 {
        if n >= 2 && n < 16 && inp.len() >= 16 {
            th.hash_many_trunc16(&inp[..16], &mut out[..16]);
            return;
        }
        if n >= 17 && n < 32 && inp.len() >= 32 {
            th.hash_many_trunc16(&inp[..32], &mut out[..32]);
            return;
        }
    }
    #[cfg(target_arch = "aarch64")]
    if (n == 18 || n == 19) && inp.len() >= 20 {
        th.hash_many_trunc16(&inp[..20], &mut out[..20]);
        return;
    }
    th.hash_many_trunc16(&inp[..n], &mut out[..n]);
}

#[inline(always)]
fn hash64_opt(th: &TreeHasher, inp: &[[u8; 64]], n: usize, out: &mut [[u8; 16]], pad_avx512: bool) {
    if pad_avx512 {
        if n >= 2 && n < 16 && inp.len() >= 16 {
            th.hash_many_trunc16(&inp[..16], &mut out[..16]);
            return;
        }
        if n >= 17 && n < 32 && inp.len() >= 32 {
            th.hash_many_trunc16(&inp[..32], &mut out[..32]);
            return;
        }
    }
    #[cfg(target_arch = "aarch64")]
    if (n == 18 || n == 19) && inp.len() >= 20 {
        th.hash_many_trunc16(&inp[..20], &mut out[..20]);
        return;
    }
    th.hash_many_trunc16(&inp[..n], &mut out[..n]);
}

pub struct SignScratch0x5f {
    pairs: Vec<[u8; 32]>,
    b32: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    m64: Vec<[u8; 64]>,
    b16: Vec<[u8; 16]>,
    b5: Vec<[u8; 16]>,
    b2: Vec<[u8; 16]>,
    m48: Vec<[u8; 48]>,
    prf_in: Vec<[u8; 16]>,
    states: Vec<[u8; 16]>,
}

impl SignScratch0x5f {
    pub fn new() -> Self {
        Self {
            pairs: vec![[0u8; 32]; FORS_K * (FORS_T / 2)],
            b32: vec![[0u8; 32]; FORS_K * FORS_T],
            cur: vec![[0u8; 16]; FORS_K * FORS_T],
            next: vec![[0u8; 16]; FORS_K * (FORS_T / 2)],
            m64: vec![[0u8; 64]; HT_LOW_LEAVES * 16],
            b16: vec![[0u8; 16]; HT_LOW_LEAVES * 16],
            b5: vec![[0u8; 16]; HT_LOW_LEAVES * 5],
            b2: vec![[0u8; 16]; HT_LOW_LEAVES * 2],
            m48: vec![[0u8; 48]; HT_LOW_LEAVES],
            prf_in: vec![[0u8; 16]; HT_LOW_LEAVES * WOTS_PAIRS],
            states: vec![[0u8; 16]; HT_LOW_LEAVES * WOTS_LEN],
        }
    }
}

pub struct Keypair0x5f {
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

fn compute_wots_tile(sk_th: &TreeHasher, pub_th: &TreeHasher, leaves: &[(u8, u64)], sc: &mut SignScratch0x5f, out_pks: &mut [[u8; 16]]) {
    let n = leaves.len();
    let n_pairs = n * WOTS_PAIRS;
    let n_chains = n * WOTS_LEN;
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for p in 0..WOTS_PAIRS {
            sc.prf_in[idx * WOTS_PAIRS + p] = domain_hdr16(0x05, l, 0x01, gi, p as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n_pairs], &mut sc.pairs[..n_pairs]);

    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let pbase = idx * WOTS_PAIRS;
        for p in 0..WOTS_PAIRS {
            let c0 = (2 * p) as u8;
            let s0: &[u8; 16] = sc.pairs[pbase + p][..16].try_into().unwrap();
            let s1: &[u8; 16] = sc.pairs[pbase + p][16..32].try_into().unwrap();
            pack32(&mut sc.b32[idx * WOTS_LEN + 2 * p], domain_hdr16(0x07, l, c0, gi, 0), s0);
            pack32(&mut sc.b32[idx * WOTS_LEN + 2 * p + 1], domain_hdr16(0x07, l, c0 + 1, gi, 0), s1);
        }
    }
    pub_th.hash_chains_32_trunc16(&sc.b32[..n_chains], u32::from(WOTS_STEPS), &mut sc.states[..n_chains]);

    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let src = idx * WOTS_LEN;
        let dst = idx * 16;
        for u in 0..16 {
            pack64(&mut sc.m64[dst + u], domain_hdr16(0x08, l, 0, gi, u as u32), &sc.states[src + 3 * u], &sc.states[src + 3 * u + 1], &sc.states[src + 3 * u + 2]);
        }
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 16], &mut sc.b16[..n * 16]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let src = idx * 16;
        let dst = idx * 5;
        for u in 0..5 {
            pack64(&mut sc.m64[dst + u], domain_hdr16(0x08, l, 1, gi, u as u32), &sc.b16[src + 3 * u], &sc.b16[src + 3 * u + 1], &sc.b16[src + 3 * u + 2]);
        }
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 5], &mut sc.b5[..n * 5]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let src = idx * 5;
        let prom = &sc.b16[idx * 16 + 15];
        pack64(&mut sc.m64[idx * 2], domain_hdr16(0x08, l, 2, gi, 0), &sc.b5[src], &sc.b5[src + 1], &sc.b5[src + 2]);
        pack64(&mut sc.m64[idx * 2 + 1], domain_hdr16(0x08, l, 2, gi, 1), &sc.b5[src + 3], &sc.b5[src + 4], prom);
    }
    pub_th.hash_many_trunc16(&sc.m64[..n * 2], &mut sc.b2[..n * 2]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        pack48(&mut sc.m48[idx], domain_hdr16(0x08, l, 3, gi, 0), &sc.b2[idx * 2], &sc.b2[idx * 2 + 1]);
    }
    pub_th.hash_many_trunc16(&sc.m48[..n], out_pks);
}

impl Keypair0x5f {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let sk_key = *convenience::hash_with(Mode::DeriveKey("0x5f-sk"), seed).as_bytes();
        let pk_seed_full = *convenience::hash_with(Mode::DeriveKey("0x5f-pk"), seed).as_bytes();
        let mut pk_seed = [0u8; 16];
        pk_seed.copy_from_slice(&pk_seed_full[..16]);
        let mut pub_key = [0u8; 32];
        pub_key[..16].copy_from_slice(&pk_seed);

        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = SignScratch0x5f::new();
        let mut leaves = vec![[0u8; 16]; HT_TOP_LEAVES];
        let mut tile_ids = [(3u8, 0u64); 128];
        for base in (0..HT_TOP_LEAVES).step_by(128) {
            for i in 0..128 { tile_ids[i] = (3, (base + i) as u64); }
            compute_wots_tile(&sk_th, &pub_th, &tile_ids, &mut sc, &mut leaves[base..base + 128]);
        }

        let mut top_levels = Vec::with_capacity(HT_TOP_H + 1);
        top_levels.push(leaves);
        for h in 0..HT_TOP_H {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            let pfx = domain_pfx12(0x09, 3, h as u8, 0);
            pub_th.hash_pairs_16_trunc16(&pfx, 0, prev, &mut next);
            top_levels.push(next);
        }
        let root = top_levels[HT_TOP_H][0];
        let mut pk_bytes = [0u8; 32];
        pk_bytes[..16].copy_from_slice(&pk_seed);
        pk_bytes[16..32].copy_from_slice(&root);
        let mut kv_in = [0u8; 32];
        pack32(&mut kv_in, domain_hdr16(0x0B, 0, 0, 0, 0), &root);
        let k_v = keyed(&pub_key, &kv_in);
        Self { sk_key, pk_bytes, pub_key, k_v, top_levels }
    }

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut SignScratch0x5f) -> ([u8; SIG_BASE_LEN], [u8; SIG_PAR_LEN]) {
        let sk_th = TreeHasher::new(Mode::Keyed(&self.sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&self.pub_key));
        let kv_th = TreeHasher::new(Mode::Keyed(&self.k_v)).on_this_core();

        let mut k1_in = [0u8; 64];
        k1_in[..32].copy_from_slice(salt);
        let k_1 = *kv_th.hash(&k1_in).as_bytes();
        let mu = if msg.len() <= 16_384 {
            *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
        } else {
            *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
        };
        let mut sub_in = [0u8; 64];
        sub_in[..16].copy_from_slice(&domain_hdr16(0x04, 0, 0, 0, 0));
        sub_in[32..64].copy_from_slice(&mu);
        let x = *kv_th.hash(&sub_in).as_bytes();
        let j = u64::from_le_bytes(x[0..8].try_into().unwrap()) & ((1u64 << 35) - 1);
        let indices = extract_fors_indices(&x);

        let mut sig = [0u8; SIG_BASE_LEN];
        sig[0..32].copy_from_slice(salt);

        // 1. FORS sign (zero-alloc)
        let prf_tpl = domain_hdr16(0x05, 0xFF, 0x00, j, 0);
        sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..FORS_K * (FORS_T / 2)]);
        let leaf_pfx = domain_pfx12(0x06, 0, 0, j);
        for p in 0..(FORS_K * (FORS_T / 2)) {
            let pr = sc.pairs[p];
            let g0 = (2 * p) as u32;
            sc.b32[2 * p][..12].copy_from_slice(&leaf_pfx);
            sc.b32[2 * p][12..16].copy_from_slice(&g0.to_le_bytes());
            sc.b32[2 * p][16..32].copy_from_slice(&pr[..16]);
            sc.b32[2 * p + 1][..12].copy_from_slice(&leaf_pfx);
            sc.b32[2 * p + 1][12..16].copy_from_slice(&(g0 + 1).to_le_bytes());
            sc.b32[2 * p + 1][16..32].copy_from_slice(&pr[16..32]);
        }
        for r in 0..FORS_K {
            let xl = usize::from(indices[r]);
            let pr = &sc.pairs[r * (FORS_T / 2) + (xl >> 1)];
            let half = (xl & 1) * 16;
            sig[32 + r * 16..32 + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
        }
        pub_th.hash_many_trunc16(&sc.b32[..FORS_K * FORS_T], &mut sc.cur[..FORS_K * FORS_T]);
        let mut width = FORS_T;
        let mut in_cur = true;
        for h in 0..FORS_A {
            let strip_off = 32 + (h + 1) * 256;
            let pfx = domain_pfx12(0x09, 0xFF, h as u8, j);
            let parents = FORS_K * (width / 2);
            if in_cur {
                for r in 0..FORS_K {
                    let sib_idx = r * width + ((usize::from(indices[r]) >> h) ^ 1);
                    sig[strip_off + r * 16..strip_off + (r + 1) * 16].copy_from_slice(&sc.cur[sib_idx]);
                }
                pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.cur[..parents * 2], &mut sc.next[..parents]);
            } else {
                for r in 0..FORS_K {
                    let sib_idx = r * width + ((usize::from(indices[r]) >> h) ^ 1);
                    sig[strip_off + r * 16..strip_off + (r + 1) * 16].copy_from_slice(&sc.next[sib_idx]);
                }
                pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.next[..parents * 2], &mut sc.cur[..parents]);
            }
            in_cur = !in_cur;
            width /= 2;
        }
        let fors_roots: [[u8; 16]; FORS_K] = (if in_cur { &sc.cur[..FORS_K] } else { &sc.next[..FORS_K] }).try_into().unwrap();
        let val0 = h_commit_single(&pub_th, j, &fors_roots);

        // 2. Lower 3 HT layers (zero-alloc)
        let mut coords = [(0u64, 0u64, 0usize); HT_LAYERS];
        for l in 0..HT_LAYERS { coords[l] = layer_coords(j, l); }
        let mut active_pairs = [[[0u8; 32]; WOTS_PAIRS]; HT_LAYERS];
        let mut lower_roots = [[0u8; 16]; 3];
        let mut nodes_a = [[0u8; 16]; HT_LOW_LEAVES];
        let mut nodes_b = [[0u8; 16]; HT_LOW_LEAVES / 2];
        for l in 0..3 {
            let (_, tree, local) = coords[l];
            let base = tree << HT_LOW_H;
            let mut ids = [(l as u8, 0u64); HT_LOW_LEAVES];
            for i in 0..HT_LOW_LEAVES { ids[i] = (l as u8, base + i as u64); }
            compute_wots_tile(&sk_th, &pub_th, &ids, sc, &mut nodes_a);
            active_pairs[l].copy_from_slice(&sc.pairs[local * WOTS_PAIRS..(local + 1) * WOTS_PAIRS]);
            let mut w = HT_LOW_LEAVES;
            let mut in_a = true;
            for h in 0..HT_LOW_H {
                let sib_off = 5920 + l * 112 + h * 16;
                let pfx = domain_pfx12(0x09, l as u8, h as u8, tree);
                if in_a {
                    sig[sib_off..sib_off + 16].copy_from_slice(&nodes_a[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &nodes_a[..w], &mut nodes_b[..w / 2]);
                } else {
                    sig[sib_off..sib_off + 16].copy_from_slice(&nodes_b[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &nodes_b[..w], &mut nodes_a[..w / 2]);
                }
                in_a = !in_a;
                w /= 2;
            }
            lower_roots[l] = if in_a { nodes_a[0] } else { nodes_b[0] };
        }
        let (g3, _, loc3) = coords[3];
        let mut p3_in = [[0u8; 16]; WOTS_PAIRS];
        for p in 0..WOTS_PAIRS { p3_in[p] = domain_hdr16(0x05, 3, 0x01, g3, p as u32); }
        sk_th.hash_many(p3_in.as_slice(), &mut active_pairs[3]);
        for h in 0..HT_TOP_H {
            let sib_off = 5920 + 3 * 112 + h * 16;
            sig[sib_off..sib_off + 16].copy_from_slice(&self.top_levels[h][(loc3 >> h) ^ 1]);
        }
        let l3_h7 = self.top_levels[7][loc3 >> 7];

        // 3. All 192 active WOTS chains
        let targets = [val0, lower_roots[0], lower_roots[1], lower_roots[2]];
        let mut chain_in = [[0u8; 32]; HT_LAYERS * WOTS_LEN];
        let mut steps = [0u32; HT_LAYERS * WOTS_LEN];
        let mut out = [[0u8; 16]; HT_LAYERS * WOTS_LEN];
        for l in 0..HT_LAYERS {
            let (gi, _, _) = coords[l];
            let digits = encode_wots(&targets[l]);
            for c in 0..WOTS_LEN {
                let idx = l * WOTS_LEN + c;
                let half = (c & 1) * 16;
                let sv: &[u8; 16] = active_pairs[l][c >> 1][half..half + 16].try_into().unwrap();
                pack32(&mut chain_in[idx], domain_hdr16(0x07, l as u8, c as u8, gi, 0), sv);
                steps[idx] = u32::from(WOTS_STEPS - digits[c]);
            }
        }
        pub_th.hash_chains_varlen_32_trunc16(&chain_in, &steps, &mut out);
        for l in 0..HT_LAYERS {
            for c in 0..WOTS_LEN {
                let off = 2848 + l * 768 + c * 16;
                sig[off..off + 16].copy_from_slice(&out[l * WOTS_LEN + c]);
            }
        }

        let mut par = [0u8; SIG_PAR_LEN];
        par[..SIG_BASE_LEN].copy_from_slice(&sig);
        par[SIG_BASE_LEN..SIG_BASE_LEN + 16].copy_from_slice(&val0);
        par[SIG_BASE_LEN + 16..SIG_BASE_LEN + 32].copy_from_slice(&lower_roots[0]);
        par[SIG_BASE_LEN + 32..SIG_BASE_LEN + 48].copy_from_slice(&lower_roots[1]);
        par[SIG_BASE_LEN + 48..SIG_BASE_LEN + 64].copy_from_slice(&lower_roots[2]);
        par[SIG_BASE_LEN + 64..SIG_BASE_LEN + 80].copy_from_slice(&l3_h7);
        (sig, par)
    }
}

fn h_commit_single(th: &TreeHasher, j: u64, roots: &[[u8; 16]; FORS_K]) -> [u8; 16] {
    let mut m64 = [[0u8; 64]; 5];
    let mut b6 = [[0u8; 16]; 6];
    for u in 0..5 {
        pack64(&mut m64[u], domain_hdr16(0x0A, 0, 0, j, u as u32), &roots[3 * u], &roots[3 * u + 1], &roots[3 * u + 2]);
    }
    th.hash_many_trunc16(m64.as_slice(), &mut b6[..5]);
    b6[5] = roots[15];
    let mut b2 = [[0u8; 16]; 2];
    for u in 0..2 {
        pack64(&mut m64[u], domain_hdr16(0x0A, 0, 1, j, u as u32), &b6[3 * u], &b6[3 * u + 1], &b6[3 * u + 2]);
    }
    th.hash_many_trunc16(&m64[..2], &mut b2);
    let pfx = domain_pfx12(0x0A, 0, 2, j);
    th.hash_merkle_path_16(&pfx, 2, 0, &b2[0], &b2[1..2])
}

pub fn verify_base(pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8; SIG_BASE_LEN]) -> bool {
    let mut pub_key = [0u8; 32];
    pub_key[..16].copy_from_slice(&pk_bytes[..16]);
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_th = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();
    let mut kv_in = [0u8; 32];
    pack32(&mut kv_in, domain_hdr16(0x0B, 0, 0, 0, 0), root);
    let k_v = *pub_th.hash(&kv_in).as_bytes();
    let kv_th = TreeHasher::new(Mode::Keyed(&k_v)).on_this_core();

    let mut k1_in = [0u8; 64];
    k1_in[..32].copy_from_slice(&sig[0..32]);
    let k_1 = *kv_th.hash(&k1_in).as_bytes();
    let mu = if msg.len() <= 16_384 {
        *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes()
    } else {
        *TreeHasher::new(Mode::Keyed(&k_1)).hash(msg).as_bytes()
    };
    let mut sub_in = [0u8; 64];
    sub_in[..16].copy_from_slice(&domain_hdr16(0x04, 0, 0, 0, 0));
    sub_in[32..64].copy_from_slice(&mu);
    let x = *kv_th.hash(&sub_in).as_bytes();
    let j = u64::from_le_bytes(x[0..8].try_into().unwrap()) & ((1u64 << 35) - 1);
    let indices = extract_fors_indices(&x);

    let leaf_pfx = domain_pfx12(0x06, 0, 0, j);
    let node_pfx = domain_pfx12(0x09, 0xFF, 0, j);
    let mut b32 = [[0u8; 32]; FORS_K];
    for r in 0..FORS_K {
        let g = ((r << FORS_A) | usize::from(indices[r])) as u32;
        b32[r][..12].copy_from_slice(&leaf_pfx);
        b32[r][12..16].copy_from_slice(&g.to_le_bytes());
        b32[r][16..32].copy_from_slice(&sig[32 + r * 16..32 + (r + 1) * 16]);
    }
    let mut cur = [[0u8; 16]; FORS_K];
    pub_th.hash_many_trunc16(b32.as_slice(), &mut cur);
    let mut b48 = [[0u8; 48]; FORS_K];
    for slot in &mut b48 { slot[..12].copy_from_slice(&node_pfx); }
    for h in 0..FORS_A {
        let strip_off = 32 + (h + 1) * 256;
        for r in 0..FORS_K {
            let xl = usize::from(indices[r]);
            let u = (((r << FORS_A) | xl) >> (h + 1)) as u32;
            let sib: [u8; 16] = sig[strip_off + r * 16..strip_off + (r + 1) * 16].try_into().unwrap();
            let dst = &mut b48[r];
            dst[3] = h as u8;
            dst[12..16].copy_from_slice(&u.to_le_bytes());
            let mask = 0u128.wrapping_sub(((xl >> h) & 1) as u128);
            let cw = u128::from_ne_bytes(cur[r]);
            let sw = u128::from_ne_bytes(sib);
            dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
            dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
        }
        pub_th.hash_many_trunc16(b48.as_slice(), &mut cur);
    }
    let mut node = h_commit_single(&pub_th, j, &cur);

    let mut init32 = [[0u8; 32]; WOTS_LEN];
    let mut steps = [0u32; WOTS_LEN];
    let mut endpoints = [[0u8; 16]; WOTS_LEN];
    let mut m64 = [[0u8; 64]; 16];
    let mut b16 = [[0u8; 16]; 16];
    let mut b6 = [[0u8; 16]; 6];
    let mut b2 = [[0u8; 16]; 2];
    for l in 0..HT_LAYERS {
        let (gi, tree, local) = layer_coords(j, l);
        let digits = encode_wots(&node);
        let cpfx = domain_pfx12(0x07, l as u8, 0, gi);
        let woff = 2848 + l * 768;
        for c in 0..WOTS_LEN {
            let vc = digits[c];
            init32[c][..12].copy_from_slice(&cpfx);
            init32[c][3] = c as u8;
            init32[c][12..16].copy_from_slice(&(u32::from(WOTS_STEPS - vc)).to_le_bytes());
            init32[c][16..32].copy_from_slice(&sig[woff + c * 16..woff + (c + 1) * 16]);
            steps[c] = u32::from(vc);
        }
        pub_th.hash_chains_varlen_32_trunc16(&init32, &steps, &mut endpoints);
        for u in 0..16 {
            pack64(&mut m64[u], domain_hdr16(0x08, l as u8, 0, gi, u as u32), &endpoints[3 * u], &endpoints[3 * u + 1], &endpoints[3 * u + 2]);
        }
        pub_th.hash_many_trunc16(m64.as_slice(), &mut b16);
        for u in 0..5 {
            pack64(&mut m64[u], domain_hdr16(0x08, l as u8, 1, gi, u as u32), &b16[3 * u], &b16[3 * u + 1], &b16[3 * u + 2]);
        }
        pub_th.hash_many_trunc16(&m64[..5], &mut b6[..5]);
        b6[5] = b16[15];
        for u in 0..2 {
            pack64(&mut m64[u], domain_hdr16(0x08, l as u8, 2, gi, u as u32), &b6[3 * u], &b6[3 * u + 1], &b6[3 * u + 2]);
        }
        pub_th.hash_many_trunc16(&m64[..2], &mut b2);
        let wpfx = domain_pfx12(0x08, l as u8, 3, gi);
        let wpk = pub_th.hash_merkle_path_16(&wpfx, 3, 0, &b2[0], &b2[1..2]);

        let soff = 5920 + l * 112;
        let slen = if l < 3 { 7 } else { 14 };
        let (sibs, _) = sig[soff..soff + slen * 16].as_chunks::<16>();
        let npfx = domain_pfx12(0x09, l as u8, 0, tree);
        node = pub_th.hash_merkle_path_16(&npfx, 0, local as u64, &wpk, sibs);
    }
    ct_eq_16(&node, root)
}

/// Superwave Checkpointed Parallel Verify v2: tight shared stack workspace (zero 36 KiB memset!), optional Zen-5 `pad32`.
pub fn verify_par(pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8; SIG_PAR_LEN], use_bulk: bool, pad32: bool) -> bool {
    let mut pub_key = [0u8; 32];
    pub_key[..16].copy_from_slice(&pk_bytes[..16]);
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();
    let pub_wide = if use_bulk { TreeHasher::new(Mode::Keyed(&pub_key)) } else { TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core() };

    let mut kv_in = [0u8; 32];
    pack32(&mut kv_in, domain_hdr16(0x0B, 0, 0, 0, 0), root);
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
    let mut sub_in = [0u8; 64];
    sub_in[..16].copy_from_slice(&domain_hdr16(0x04, 0, 0, 0, 0));
    sub_in[32..64].copy_from_slice(&mu);
    let x = *kv_th.hash(&sub_in).as_bytes();
    let j = u64::from_le_bytes(x[0..8].try_into().unwrap()) & ((1u64 << 35) - 1);
    let indices = extract_fors_indices(&x);

    let (sig_n, _) = sig.as_chunks::<16>();
    let c_val0 = sig_n[SIG_BASE_LEN / 16];
    let c_root0 = sig_n[SIG_BASE_LEN / 16 + 1];
    let c_root1 = sig_n[SIG_BASE_LEN / 16 + 2];
    let c_root2 = sig_n[SIG_BASE_LEN / 16 + 3];
    let c_l3h7 = sig_n[SIG_BASE_LEN / 16 + 4];

    // 1. 4-way interleaved HC8 unranking
    let digits4 = encode_wots_x4(&[c_val0, c_root0, c_root1, c_root2]);
    let mut coords = [(0u64, 0u64, 0usize); HT_LAYERS];
    for l in 0..HT_LAYERS { coords[l] = layer_coords(j, l); }

    // Single compact workspace (~13 KiB total instead of 36 KiB!)
    // Exact upper bounds: step==1 <= 192 (actually <= 192), step>=2 <= 192, total s1+ge2 <= 192!
    // Even tighter: partition into ONE shared `in32[208]`!
    //   [0..16): FORS leaves
    //   [16..16+n_s1): step==1 WOTS chains (growing upward from 16)
    //   [208-n_ge2..208): step>=2 WOTS chains (growing downward from 208 -> ZERO OVERLAP GUARANTEED because n_s1 + n_ge2 <= 192!)
    let mut endpoints = [[0u8; 16]; HT_LAYERS * WOTS_LEN];
    let mut in32 = [[0u8; 32]; FORS_K + HT_LAYERS * WOTS_LEN]; // 208 * 32 = 6,656 B (ONLY ONE 32-B BUFFER!)
    let mut out32 = [[0u8; 16]; FORS_K + HT_LAYERS * WOTS_LEN]; // 208 * 16 = 3,328 B
    let mut dst_idx = [0u8; HT_LAYERS * WOTS_LEN]; // 192 B (s1 grows up from 0, ge2 grows down from 192!)
    let mut steps_ge2 = [0u32; HT_LAYERS * WOTS_LEN];

    let leaf_pfx = domain_pfx12(0x06, 0, 0, j);
    for r in 0..FORS_K {
        let g = ((r << FORS_A) | usize::from(indices[r])) as u32;
        in32[r][..12].copy_from_slice(&leaf_pfx);
        in32[r][12..16].copy_from_slice(&g.to_le_bytes());
        in32[r][16..32].copy_from_slice(&sig_n[2 + r]);
    }

    let mut n_s1 = 0usize;
    let mut ge2_lo = FORS_K + HT_LAYERS * WOTS_LEN;
    let mut ge2_dlo = HT_LAYERS * WOTS_LEN;
    for l in 0..HT_LAYERS {
        let (gi, _, _) = coords[l];
        let cpfx = domain_pfx12(0x07, l as u8, 0, gi);
        let woff_n = 2848 / 16 + l * WOTS_LEN;
        let base_ep = l * WOTS_LEN;
        for c in 0..WOTS_LEN {
            let vc = digits4[l][c];
            let chunk = &sig_n[woff_n + c];
            if vc == 0 {
                endpoints[base_ep + c] = *chunk;
            } else if vc == 1 {
                let slot = FORS_K + n_s1;
                in32[slot][..12].copy_from_slice(&cpfx);
                in32[slot][3] = c as u8;
                in32[slot][12..16].copy_from_slice(&6u32.to_le_bytes());
                in32[slot][16..32].copy_from_slice(chunk);
                dst_idx[n_s1] = (base_ep + c) as u8;
                n_s1 += 1;
            } else {
                ge2_lo -= 1;
                ge2_dlo -= 1;
                in32[ge2_lo][..12].copy_from_slice(&cpfx);
                in32[ge2_lo][3] = c as u8;
                in32[ge2_lo][12..16].copy_from_slice(&(u32::from(WOTS_STEPS - vc)).to_le_bytes());
                in32[ge2_lo][16..32].copy_from_slice(chunk);
                steps_ge2[ge2_dlo] = u32::from(vc);
                dst_idx[ge2_dlo] = (base_ep + c) as u8;
            }
        }
    }

    pub_wide.hash_many_trunc16(&in32[..FORS_K + n_s1], &mut out32[..FORS_K + n_s1]);
    for i in 0..n_s1 { endpoints[usize::from(dst_idx[i])] = out32[FORS_K + i]; }

    let n_ge2 = HT_LAYERS * WOTS_LEN - ge2_dlo;
    if n_ge2 > 0 {
        pub_wide.hash_chains_varlen_32_trunc16(&in32[ge2_lo..], &steps_ge2[ge2_dlo..], &mut out32[ge2_lo..]);
        for i in 0..n_ge2 { endpoints[usize::from(dst_idx[ge2_dlo + i])] = out32[ge2_lo + i]; }
    }

    // 2. Fused 4-layer WOTS_OTK fold (64 -> 20 -> 8 -> 4), reusing m64!
    let mut m64 = [[0u8; 64]; 64];
    let mut b16 = [[0u8; 16]; 64];
    for l in 0..HT_LAYERS {
        let gi = coords[l].0;
        let src = l * WOTS_LEN;
        let dst = l * 16;
        for u in 0..16 {
            pack64(&mut m64[dst + u], domain_hdr16(0x08, l as u8, 0, gi, u as u32), &endpoints[src + 3 * u], &endpoints[src + 3 * u + 1], &endpoints[src + 3 * u + 2]);
        }
    }
    pub_wide.hash_many_trunc16(m64.as_slice(), &mut b16);

    let mut b20 = [[0u8; 16]; 32];
    for l in 0..HT_LAYERS {
        let gi = coords[l].0;
        let src = l * 16;
        let dst = l * 5;
        for u in 0..5 {
            pack64(&mut m64[dst + u], domain_hdr16(0x08, l as u8, 1, gi, u as u32), &b16[src + 3 * u], &b16[src + 3 * u + 1], &b16[src + 3 * u + 2]);
        }
    }
    hash64_opt(&pub_core, &m64, 20, &mut b20, pad32);

    let mut b8 = [[0u8; 16]; 16];
    for l in 0..HT_LAYERS {
        let gi = coords[l].0;
        let src = l * 5;
        let prom = &b16[l * 16 + 15];
        pack64(&mut m64[l * 2], domain_hdr16(0x08, l as u8, 2, gi, 0), &b20[src], &b20[src + 1], &b20[src + 2]);
        pack64(&mut m64[l * 2 + 1], domain_hdr16(0x08, l as u8, 2, gi, 1), &b20[src + 3], &b20[src + 4], prom);
    }
    hash64_opt(&pub_core, &m64, 8, &mut b8, pad32);

    // 3. Fused Lockstep Merkle Climb (10 waves total, `b48[32]` allows pad32 on Zen 5!)
    let mut b48 = [[0u8; 48]; 32];
    let mut cur32 = [[0u8; 16]; 32];
    cur32[..FORS_K].copy_from_slice(&out32[..FORS_K]);
    let fors_npfx = domain_pfx12(0x09, 0xFF, 0, j);
    for r in 0..FORS_K { b48[r][..12].copy_from_slice(&fors_npfx); }

    let pack_fors = |b48: &mut [[u8; 48]; 32], cur: &[[u8; 16]; 32], h: usize| {
        let strip_n = 2 + (h + 1) * FORS_K;
        for r in 0..FORS_K {
            let xl = usize::from(indices[r]);
            let u = (((r << FORS_A) | xl) >> (h + 1)) as u32;
            let sib = sig_n[strip_n + r];
            let dst = &mut b48[r];
            dst[3] = h as u8;
            dst[12..16].copy_from_slice(&u.to_le_bytes());
            let mask = 0u128.wrapping_sub(((xl >> h) & 1) as u128);
            let cw = u128::from_ne_bytes(cur[r]);
            let sw = u128::from_ne_bytes(sib);
            dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
            dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
        }
    };
    let pack_ht = |dst: &mut [u8; 48], l: usize, h: usize, tree: u64, local: usize, node: [u8; 16], sib_n: usize| {
        let pfx = domain_pfx12(0x09, l as u8, h as u8, tree);
        let u = (local >> (h + 1)) as u32;
        let sib = sig_n[sib_n];
        dst[..12].copy_from_slice(&pfx);
        dst[12..16].copy_from_slice(&u.to_le_bytes());
        let mask = 0u128.wrapping_sub(((local >> h) & 1) as u128);
        let cw = u128::from_ne_bytes(node);
        let sw = u128::from_ne_bytes(sib);
        dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
        dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
    };

    let ht_base_n = 5920 / 16;
    pack_fors(&mut b48, &cur32, 0);
    for l in 0..HT_LAYERS {
        pack48(&mut b48[16 + l], domain_hdr16(0x08, l as u8, 3, coords[l].0, 0), &b8[l * 2], &b8[l * 2 + 1]);
    }
    let (_, t3, loc3) = coords[3];
    pack_ht(&mut b48[20], 3, 7, t3, loc3, c_l3h7, ht_base_n + 21 + 7);
    hash48_opt(&pub_core, &b48, 21, &mut cur32, pad32);

    for step in 1..=6 {
        pack_fors(&mut b48, &cur32, step);
        let h_lo = step - 1;
        for l in 0..HT_LAYERS {
            let (_, tr, loc) = coords[l];
            pack_ht(&mut b48[16 + l], l, h_lo, tr, loc, cur32[16 + l], ht_base_n + l * 7 + h_lo);
        }
        let h_hi = 7 + step;
        pack_ht(&mut b48[20], 3, h_hi, t3, loc3, cur32[20], ht_base_n + 21 + h_hi);
        hash48_opt(&pub_core, &b48, 21, &mut cur32, pad32);
    }
    let computed_root = cur32[20];

    pack_fors(&mut b48, &cur32, 7);
    for l in 0..HT_LAYERS {
        let (_, tr, loc) = coords[l];
        pack_ht(&mut b48[16 + l], l, 6, tr, loc, cur32[16 + l], ht_base_n + l * 7 + 6);
    }
    hash48_opt(&pub_core, &b48, 20, &mut cur32, pad32);
    let (comp_r0, comp_r1, comp_r2, comp_l3h7) = (cur32[16], cur32[17], cur32[18], cur32[19]);

    for step in 8..FORS_A {
        pack_fors(&mut b48, &cur32, step);
        pub_core.hash_many_trunc16(&b48[..FORS_K], &mut cur32[..FORS_K]);
    }
    let fors_roots: [[u8; 16]; FORS_K] = cur32[..FORS_K].try_into().unwrap();
    let mut hc_out = [[0u8; 16]; 16];
    for u in 0..5 {
        pack64(&mut m64[u], domain_hdr16(0x0A, 0, 0, j, u as u32), &fors_roots[3 * u], &fors_roots[3 * u + 1], &fors_roots[3 * u + 2]);
    }
    hash64_opt(&pub_core, &m64, 5, &mut hc_out, pad32);
    hc_out[5] = fors_roots[15];
    let mut hc2 = [[0u8; 16]; 16];
    for u in 0..2 {
        pack64(&mut m64[u], domain_hdr16(0x0A, 0, 1, j, u as u32), &hc_out[3 * u], &hc_out[3 * u + 1], &hc_out[3 * u + 2]);
    }
    hash64_opt(&pub_core, &m64, 2, &mut hc2, pad32);
    let pfx = domain_pfx12(0x0A, 0, 2, j);
    let comp_val0 = pub_core.hash_merkle_path_16(&pfx, 2, 0, &hc2[0], &hc2[1..2]);

    let mut diff = 0u8;
    for i in 0..16 {
        diff |= comp_val0[i] ^ c_val0[i];
        diff |= comp_r0[i] ^ c_root0[i];
        diff |= comp_r1[i] ^ c_root1[i];
        diff |= comp_r2[i] ^ c_root2[i];
        diff |= comp_l3h7[i] ^ c_l3h7[i];
        diff |= computed_root[i] ^ root[i];
    }
    std::hint::black_box(diff) == 0
}
