//! Pillar 5: Wide-Parallel Split-Chunk WOTS_OTK + Single-Chunk h_commit + Checkpointed Parallel Superwave!
//! - Splits each WOTS key into 3 short multi-block BLAKE3 chunks (`3 x 384 B` = 6 blocks for L=64; `3 x 320 B` = 5 blocks for L=48):
//!   - `d = 3` -> `9` chunks x `6` blocks: hits `1 x x16` AVX-512 on Zen 5 & Ice Lake, `1 x q8_sc1` on Apple M6/M4, `1 x p9` on AmpereOne!
//!   - `d = 4` -> `12` chunks x `5..6` blocks: hits `1 x x16` AVX-512 on Zen 5 & Ice Lake!
//!   - Serial depth drops from 16 blocks -> ONLY 5..6 blocks (2.7x-3.2x shallower!) while keeping -41% compression savings vs 3-ary!
//! - Pure upstream `blake3-servil-core`, zero `unsafe`, crash-only.
use blake3_servil_core::{
    Mode, convenience,
    throughput::{Batch, Block, TreeHasher},
};
use super::hc8::{WOTS_LEN, WOTS_STEPS, encode_wots, encode_wots_x4};

const WOTS_PAIRS: usize = WOTS_LEN / 2;
const FORS_K_5F: usize = 16;
const FORS_A_5F: usize = 10;
const FORS_T_5F: usize = 1 << FORS_A_5F;
const HT_LAYERS_5F: usize = 4;
const HT_LOW_H_5F: usize = 7;
const HT_TOP_H_5F: usize = 14;
const HT_LOW_LEAVES_5F: usize = 1 << HT_LOW_H_5F;
const HT_TOP_LEAVES_5F: usize = 1 << HT_TOP_H_5F;
pub const SIG_5F_SPLIT_LEN: usize = 6480 + 80;

const W4_LEN: usize = 64;
const W4_PAIRS: usize = 32;
const W4_STEPS: u8 = 3;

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

// ============================================================================
// PART A: BLINCS-0x5F-Split (6,560 B = +80 B, ZERO grinding, 3 x 320 B WOTS_OTK = 12 lanes x 5 blocks!)
// ============================================================================

#[inline(always)]
fn extract_fors_5f(x: &[u8; 32]) -> [u16; FORS_K_5F] {
    let mut idx = [0u16; FORS_K_5F];
    let mut bit = 64usize;
    for slot in &mut idx {
        let b = bit / 8;
        let o = bit % 8;
        let w = u32::from_le_bytes([
            x[b],
            x.get(b + 1).copied().unwrap_or(0),
            x.get(b + 2).copied().unwrap_or(0),
            x.get(b + 3).copied().unwrap_or(0),
        ]);
        *slot = ((w >> o) & 0x3FF) as u16;
        bit += 10;
    }
    idx
}

#[inline(always)]
fn layer_coords_5f(j: u64, l: usize) -> (u64, u64, usize) {
    match l {
        0 => (j, j >> 7, (j & 0x7F) as usize),
        1 => (j >> 7, j >> 14, ((j >> 7) & 0x7F) as usize),
        2 => (j >> 14, j >> 21, ((j >> 14) & 0x7F) as usize),
        _ => (j >> 21, 0, ((j >> 21) & 0x3FFF) as usize),
    }
}

#[inline(always)]
fn h_commit_chunk_5f(th: &TreeHasher, j: u64, roots: &[[u8; 16]; FORS_K_5F]) -> [u8; 16] {
    let mut buf = [0u8; 16 + FORS_K_5F * 16];
    buf[..16].copy_from_slice(&hdr16(0x7F, 0x0A, 0, 0, j, 0));
    for r in 0..FORS_K_5F {
        buf[16 + r * 16..32 + r * 16].copy_from_slice(&roots[r]);
    }
    let h = *th.hash(&buf).as_bytes();
    h[..16].try_into().unwrap()
}

pub struct SignScratch5fSplit {
    pairs: Vec<[u8; 32]>,
    b32: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    prf_in: Vec<[u8; 16]>,
    states: Vec<[u8; 16]>,
    otk_blocks: Vec<Block>,
    otk_mid: Vec<[u8; 32]>,
    m64: Vec<[u8; 64]>,
}

impl SignScratch5fSplit {
    pub fn new() -> Self {
        Self {
            pairs: vec![[0u8; 32]; FORS_K_5F * (FORS_T_5F / 2)],
            b32: vec![[0u8; 32]; FORS_K_5F * FORS_T_5F],
            cur: vec![[0u8; 16]; FORS_K_5F * FORS_T_5F],
            next: vec![[0u8; 16]; FORS_K_5F * (FORS_T_5F / 2)],
            prf_in: vec![[0u8; 16]; HT_LOW_LEAVES_5F * WOTS_PAIRS],
            states: vec![[0u8; 16]; HT_LOW_LEAVES_5F * WOTS_LEN],
            otk_blocks: vec![Block::ZERO; HT_LOW_LEAVES_5F * 3 * 5], // 3 chunks x 5 blocks (320 B) per leaf
            otk_mid: vec![[0u8; 32]; HT_LOW_LEAVES_5F * 3],
            m64: vec![[0u8; 64]; HT_LOW_LEAVES_5F],
        }
    }
}

/// 3 x 320 B (5 whole blocks, 16 endpoints each) + 1 x 64 B parent = 16 compressions per L=48 leaf!
fn compute_wots48_split_tile(sk_th: &TreeHasher, pub_th: &TreeHasher, leaves: &[(u8, u64)], sc: &mut SignScratch5fSplit, out_pks: &mut [[u8; 16]]) {
    let n = leaves.len();
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for p in 0..WOTS_PAIRS {
            sc.prf_in[idx * WOTS_PAIRS + p] = hdr16(0x7F, 0x05, l, 0x01, gi, p as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n * WOTS_PAIRS], &mut sc.pairs[..n * WOTS_PAIRS]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let pbase = idx * WOTS_PAIRS;
        for p in 0..WOTS_PAIRS {
            let c0 = (2 * p) as u8;
            let s0: &[u8; 16] = sc.pairs[pbase + p][..16].try_into().unwrap();
            let s1: &[u8; 16] = sc.pairs[pbase + p][16..32].try_into().unwrap();
            pack32(&mut sc.b32[idx * WOTS_LEN + 2 * p], hdr16(0x7F, 0x07, l, c0, gi, 0), s0);
            pack32(&mut sc.b32[idx * WOTS_LEN + 2 * p + 1], hdr16(0x7F, 0x07, l, c0 + 1, gi, 0), s1);
        }
    }
    pub_th.hash_chains_32_trunc16(&sc.b32[..n * WOTS_LEN], u32::from(WOTS_STEPS), &mut sc.states[..n * WOTS_LEN]);

    let blk_slice = &mut sc.otk_blocks[..n * 3 * 5];
    let bytes = Block::bytes_mut(blk_slice);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let ep_base = idx * WOTS_LEN;
        for q in 0..3usize {
            let off = (idx * 3 + q) * 320;
            let dst = &mut bytes[off..off + 320];
            dst[..16].copy_from_slice(&hdr16(0x7F, 0x08, l, 0, gi, q as u32));
            for c in 0..16 {
                dst[16 + c * 16..32 + c * 16].copy_from_slice(&sc.states[ep_base + q * 16 + c]);
            }
            dst[272..320].fill(0);
        }
    }
    let batch = Batch::from_blocks(blk_slice, 320);
    pub_th.hash_many(&batch, &mut sc.otk_mid[..n * 3]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let c0: &[u8; 16] = sc.otk_mid[idx * 3][..16].try_into().unwrap();
        let c1: &[u8; 16] = sc.otk_mid[idx * 3 + 1][..16].try_into().unwrap();
        let c2: &[u8; 16] = sc.otk_mid[idx * 3 + 2][..16].try_into().unwrap();
        pack64(&mut sc.m64[idx], hdr16(0x7F, 0x08, l, 1, gi, 0), c0, c1, c2);
    }
    pub_th.hash_many_trunc16(&sc.m64[..n], out_pks);
}

pub struct Keypair5fSplit {
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

impl Keypair5fSplit {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        super::hc8::ensure_init();
        let sk_key = *convenience::hash_with(Mode::DeriveKey("blincs-5fs-sk"), seed).as_bytes();
        let pk_full = *convenience::hash_with(Mode::DeriveKey("blincs-5fs-pk"), seed).as_bytes();
        let mut pub_key = [0u8; 32];
        pub_key[..16].copy_from_slice(&pk_full[..16]);
        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = SignScratch5fSplit::new();
        let mut leaves = vec![[0u8; 16]; HT_TOP_LEAVES_5F];
        let mut tile_ids = [(3u8, 0u64); HT_LOW_LEAVES_5F];
        for base in (0..HT_TOP_LEAVES_5F).step_by(HT_LOW_LEAVES_5F) {
            for i in 0..HT_LOW_LEAVES_5F { tile_ids[i] = (3, (base + i) as u64); }
            compute_wots48_split_tile(&sk_th, &pub_th, &tile_ids, &mut sc, &mut leaves[base..base + HT_LOW_LEAVES_5F]);
        }
        let mut top_levels = Vec::with_capacity(HT_TOP_H_5F + 1);
        top_levels.push(leaves);
        for h in 0..HT_TOP_H_5F {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            let pfx = pfx12(0x7F, 0x09, 3, h as u8, 0);
            pub_th.hash_pairs_16_trunc16(&pfx, 0, prev, &mut next);
            top_levels.push(next);
        }
        let root = top_levels[HT_TOP_H_5F][0];
        let mut pk_bytes = [0u8; 32];
        pk_bytes[..16].copy_from_slice(&pk_full[..16]);
        pk_bytes[16..32].copy_from_slice(&root);
        let mut kv_in = [0u8; 32];
        pack32(&mut kv_in, hdr16(0x7F, 0x0B, 0, 0, 0, 0), &root);
        let k_v = *pub_th.hash(&kv_in).as_bytes();
        Self { sk_key, pk_bytes, pub_key, k_v, top_levels }
    }

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut SignScratch5fSplit) -> [u8; SIG_5F_SPLIT_LEN] {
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
        sub_in[..16].copy_from_slice(&hdr16(0x7F, 0x04, 0, 0, 0, 0));
        sub_in[32..64].copy_from_slice(&mu);
        let x = *kv_th.hash(&sub_in).as_bytes();
        let j = u64::from_le_bytes(x[0..8].try_into().unwrap()) & ((1u64 << 35) - 1);
        let indices = extract_fors_5f(&x);

        let mut sig = [0u8; SIG_5F_SPLIT_LEN];
        sig[0..32].copy_from_slice(salt);

        let prf_tpl = hdr16(0x7F, 0x05, 0xFF, 0x00, j, 0);
        sk_th.hash_counter_range(&prf_tpl, 3, 0, &mut sc.pairs[..FORS_K_5F * (FORS_T_5F / 2)]);
        let leaf_pfx = pfx12(0x7F, 0x06, 0, 0, j);
        for p in 0..(FORS_K_5F * (FORS_T_5F / 2)) {
            let pr = sc.pairs[p];
            let g0 = (2 * p) as u32;
            sc.b32[2 * p][..12].copy_from_slice(&leaf_pfx);
            sc.b32[2 * p][12..16].copy_from_slice(&g0.to_le_bytes());
            sc.b32[2 * p][16..32].copy_from_slice(&pr[..16]);
            sc.b32[2 * p + 1][..12].copy_from_slice(&leaf_pfx);
            sc.b32[2 * p + 1][12..16].copy_from_slice(&(g0 + 1).to_le_bytes());
            sc.b32[2 * p + 1][16..32].copy_from_slice(&pr[16..32]);
        }
        for r in 0..FORS_K_5F {
            let xl = usize::from(indices[r]);
            let pr = &sc.pairs[r * (FORS_T_5F / 2) + (xl >> 1)];
            let half = (xl & 1) * 16;
            sig[32 + r * 16..32 + (r + 1) * 16].copy_from_slice(&pr[half..half + 16]);
        }
        pub_th.hash_many_trunc16(&sc.b32[..FORS_K_5F * FORS_T_5F], &mut sc.cur[..FORS_K_5F * FORS_T_5F]);
        let mut width = FORS_T_5F;
        let mut in_cur = true;
        for h in 0..FORS_A_5F {
            let strip_off = 32 + (h + 1) * 256;
            let pfx = pfx12(0x7F, 0x09, 0xFF, h as u8, j);
            let parents = FORS_K_5F * (width / 2);
            if in_cur {
                for r in 0..FORS_K_5F {
                    let sidx = r * width + ((usize::from(indices[r]) >> h) ^ 1);
                    sig[strip_off + r * 16..strip_off + (r + 1) * 16].copy_from_slice(&sc.cur[sidx]);
                }
                pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.cur[..parents * 2], &mut sc.next[..parents]);
            } else {
                for r in 0..FORS_K_5F {
                    let sidx = r * width + ((usize::from(indices[r]) >> h) ^ 1);
                    sig[strip_off + r * 16..strip_off + (r + 1) * 16].copy_from_slice(&sc.next[sidx]);
                }
                pub_th.hash_pairs_16_trunc16(&pfx, 0, &sc.next[..parents * 2], &mut sc.cur[..parents]);
            }
            in_cur = !in_cur;
            width /= 2;
        }
        let fors_roots: [[u8; 16]; FORS_K_5F] = (if in_cur { &sc.cur[..FORS_K_5F] } else { &sc.next[..FORS_K_5F] }).try_into().unwrap();
        let val0 = h_commit_chunk_5f(&pub_th, j, &fors_roots);

        let mut coords = [(0u64, 0u64, 0usize); HT_LAYERS_5F];
        for l in 0..HT_LAYERS_5F { coords[l] = layer_coords_5f(j, l); }
        let mut active_pairs = [[[0u8; 32]; WOTS_PAIRS]; HT_LAYERS_5F];
        let mut lower_roots = [[0u8; 16]; 3];
        let mut nodes_a = [[0u8; 16]; HT_LOW_LEAVES_5F];
        let mut nodes_b = [[0u8; 16]; HT_LOW_LEAVES_5F / 2];
        for l in 0..3 {
            let (_, tree, local) = coords[l];
            let base = tree << HT_LOW_H_5F;
            let mut ids = [(l as u8, 0u64); HT_LOW_LEAVES_5F];
            for i in 0..HT_LOW_LEAVES_5F { ids[i] = (l as u8, base + i as u64); }
            compute_wots48_split_tile(&sk_th, &pub_th, &ids, sc, &mut nodes_a);
            active_pairs[l].copy_from_slice(&sc.pairs[local * WOTS_PAIRS..(local + 1) * WOTS_PAIRS]);
            let mut w = HT_LOW_LEAVES_5F;
            let mut in_a = true;
            for h in 0..HT_LOW_H_5F {
                let soff = 5920 + l * 112 + h * 16;
                let pfx = pfx12(0x7F, 0x09, l as u8, h as u8, tree);
                if in_a {
                    sig[soff..soff + 16].copy_from_slice(&nodes_a[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &nodes_a[..w], &mut nodes_b[..w / 2]);
                } else {
                    sig[soff..soff + 16].copy_from_slice(&nodes_b[(local >> h) ^ 1]);
                    pub_th.hash_pairs_16_trunc16(&pfx, 0, &nodes_b[..w], &mut nodes_a[..w / 2]);
                }
                in_a = !in_a;
                w /= 2;
            }
            lower_roots[l] = if in_a { nodes_a[0] } else { nodes_b[0] };
        }
        let (g3, _, loc3) = coords[3];
        let mut p3_in = [[0u8; 16]; WOTS_PAIRS];
        for p in 0..WOTS_PAIRS { p3_in[p] = hdr16(0x7F, 0x05, 3, 0x01, g3, p as u32); }
        sk_th.hash_many(p3_in.as_slice(), &mut active_pairs[3]);
        for h in 0..HT_TOP_H_5F {
            let soff = 5920 + 3 * 112 + h * 16;
            sig[soff..soff + 16].copy_from_slice(&self.top_levels[h][(loc3 >> h) ^ 1]);
        }
        let l3_h7 = self.top_levels[7][loc3 >> 7];

        let targets = [val0, lower_roots[0], lower_roots[1], lower_roots[2]];
        let mut chain_in = [[0u8; 32]; HT_LAYERS_5F * WOTS_LEN];
        let mut steps = [0u32; HT_LAYERS_5F * WOTS_LEN];
        let mut out = [[0u8; 16]; HT_LAYERS_5F * WOTS_LEN];
        for l in 0..HT_LAYERS_5F {
            let (gi, _, _) = coords[l];
            let digits = encode_wots(&targets[l]);
            for c in 0..WOTS_LEN {
                let idx = l * WOTS_LEN + c;
                let half = (c & 1) * 16;
                let sv: &[u8; 16] = active_pairs[l][c >> 1][half..half + 16].try_into().unwrap();
                pack32(&mut chain_in[idx], hdr16(0x7F, 0x07, l as u8, c as u8, gi, 0), sv);
                steps[idx] = u32::from(WOTS_STEPS - digits[c]);
            }
        }
        pub_th.hash_chains_varlen_32_trunc16(&chain_in, &steps, &mut out);
        for l in 0..HT_LAYERS_5F {
            for c in 0..WOTS_LEN {
                let off = 2848 + l * 768 + c * 16;
                sig[off..off + 16].copy_from_slice(&out[l * WOTS_LEN + c]);
            }
        }
        sig[6480..6496].copy_from_slice(&val0);
        sig[6496..6512].copy_from_slice(&lower_roots[0]);
        sig[6512..6528].copy_from_slice(&lower_roots[1]);
        sig[6528..6544].copy_from_slice(&lower_roots[2]);
        sig[6544..6560].copy_from_slice(&l3_h7);
        sig
    }
}

pub fn verify_5f_split(pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8; SIG_5F_SPLIT_LEN], pad_avx512: bool) -> bool {
    let mut pub_key = [0u8; 32];
    pub_key[..16].copy_from_slice(&pk_bytes[..16]);
    let root: &[u8; 16] = pk_bytes[16..32].try_into().unwrap();
    let pub_core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();

    let mut kv_in = [0u8; 32];
    pack32(&mut kv_in, hdr16(0x7F, 0x0B, 0, 0, 0, 0), root);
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
    sub_in[..16].copy_from_slice(&hdr16(0x7F, 0x04, 0, 0, 0, 0));
    sub_in[32..64].copy_from_slice(&mu);
    let x = *kv_th.hash(&sub_in).as_bytes();
    let j = u64::from_le_bytes(x[0..8].try_into().unwrap()) & ((1u64 << 35) - 1);
    let indices = extract_fors_5f(&x);

    let (sig_n, _) = sig.as_chunks::<16>();
    let c_val0 = sig_n[6480 / 16];
    let c_root0 = sig_n[6480 / 16 + 1];
    let c_root1 = sig_n[6480 / 16 + 2];
    let c_root2 = sig_n[6480 / 16 + 3];
    let c_l3h7 = sig_n[6480 / 16 + 4];

    let digits4 = encode_wots_x4(&[c_val0, c_root0, c_root1, c_root2]);
    let mut coords = [(0u64, 0u64, 0usize); HT_LAYERS_5F];
    for l in 0..HT_LAYERS_5F { coords[l] = layer_coords_5f(j, l); }

    // Direct zero-copy scatter into 12 x 320 B (60 Block = 3,840 B) storage!
    let mut otk_blocks = [Block::ZERO; HT_LAYERS_5F * 3 * 5];
    let otk_bytes = Block::bytes_mut(&mut otk_blocks);
    for l in 0..HT_LAYERS_5F {
        for q in 0..3usize {
            let off = (l * 3 + q) * 320;
            otk_bytes[off..off + 16].copy_from_slice(&hdr16(0x7F, 0x08, l as u8, 0, coords[l].0, q as u32));
        }
    }

    let mut in32 = [[0u8; 32]; FORS_K_5F + HT_LAYERS_5F * WOTS_LEN];
    let mut out32 = [[0u8; 16]; FORS_K_5F + HT_LAYERS_5F * WOTS_LEN];
    let mut dst_off = [0u16; HT_LAYERS_5F * WOTS_LEN];
    let mut steps_ge2 = [0u32; HT_LAYERS_5F * WOTS_LEN];

    let leaf_pfx = pfx12(0x7F, 0x06, 0, 0, j);
    for r in 0..FORS_K_5F {
        let g = ((r << FORS_A_5F) | usize::from(indices[r])) as u32;
        in32[r][..12].copy_from_slice(&leaf_pfx);
        in32[r][12..16].copy_from_slice(&g.to_le_bytes());
        in32[r][16..32].copy_from_slice(&sig_n[2 + r]);
    }

    let mut n_s1 = 0usize;
    let mut ge2_lo = FORS_K_5F + HT_LAYERS_5F * WOTS_LEN;
    let mut ge2_dlo = HT_LAYERS_5F * WOTS_LEN;
    for l in 0..HT_LAYERS_5F {
        let (gi, _, _) = coords[l];
        let cpfx = pfx12(0x7F, 0x07, l as u8, 0, gi);
        let woff_n = 2848 / 16 + l * WOTS_LEN;
        for c in 0..WOTS_LEN {
            let q = c >> 4;
            let in_q = c & 15;
            let off = (l * 3 + q) * 320 + 16 + in_q * 16;
            let vc = digits4[l][c];
            let chunk = &sig_n[woff_n + c];
            if vc == 0 {
                otk_bytes[off..off + 16].copy_from_slice(chunk);
            } else if vc == 1 {
                let slot = FORS_K_5F + n_s1;
                in32[slot][..12].copy_from_slice(&cpfx);
                in32[slot][3] = c as u8;
                in32[slot][12..16].copy_from_slice(&6u32.to_le_bytes());
                in32[slot][16..32].copy_from_slice(chunk);
                dst_off[n_s1] = off as u16;
                n_s1 += 1;
            } else {
                ge2_lo -= 1;
                ge2_dlo -= 1;
                in32[ge2_lo][..12].copy_from_slice(&cpfx);
                in32[ge2_lo][3] = c as u8;
                in32[ge2_lo][12..16].copy_from_slice(&(u32::from(WOTS_STEPS - vc)).to_le_bytes());
                in32[ge2_lo][16..32].copy_from_slice(chunk);
                steps_ge2[ge2_dlo] = u32::from(vc);
                dst_off[ge2_dlo] = off as u16;
            }
        }
    }

    pub_core.hash_many_trunc16(&in32[..FORS_K_5F + n_s1], &mut out32[..FORS_K_5F + n_s1]);
    for i in 0..n_s1 {
        let off = usize::from(dst_off[i]);
        otk_bytes[off..off + 16].copy_from_slice(&out32[FORS_K_5F + i]);
    }
    let n_ge2 = HT_LAYERS_5F * WOTS_LEN - ge2_dlo;
    if n_ge2 > 0 {
        pub_core.hash_chains_varlen_32_trunc16(&in32[ge2_lo..], &steps_ge2[ge2_dlo..], &mut out32[ge2_lo..]);
        for i in 0..n_ge2 {
            let off = usize::from(dst_off[ge2_dlo + i]);
            otk_bytes[off..off + 16].copy_from_slice(&out32[ge2_lo + i]);
        }
    }

    // 12 x 320 B (5 blocks!) -> 1 x x16 AVX-512! Then 4 x 64 B -> wpk[0..4]!
    let mut otk_mid = [[0u8; 32]; HT_LAYERS_5F * 3];
    let batch = Batch::from_blocks(&otk_blocks, 320);
    pub_core.hash_many(&batch, &mut otk_mid);
    let mut m64 = [[0u8; 64]; 16];
    let mut wpks = [[0u8; 16]; 16];
    for l in 0..HT_LAYERS_5F {
        let c0: &[u8; 16] = otk_mid[l * 3][..16].try_into().unwrap();
        let c1: &[u8; 16] = otk_mid[l * 3 + 1][..16].try_into().unwrap();
        let c2: &[u8; 16] = otk_mid[l * 3 + 2][..16].try_into().unwrap();
        pack64(&mut m64[l], hdr16(0x7F, 0x08, l as u8, 1, coords[l].0, 0), c0, c1, c2);
    }
    hash64_opt(&pub_core, &m64, HT_LAYERS_5F, &mut wpks, pad_avx512);

    let mut b48 = [[0u8; 48]; 32];
    let mut cur32 = [[0u8; 16]; 32];
    cur32[..FORS_K_5F].copy_from_slice(&out32[..FORS_K_5F]);
    for l in 0..HT_LAYERS_5F { cur32[16 + l] = wpks[l]; }
    cur32[20] = c_l3h7;

    let fors_npfx = pfx12(0x7F, 0x09, 0xFF, 0, j);
    for r in 0..FORS_K_5F { b48[r][..12].copy_from_slice(&fors_npfx); }

    let pack_fors = |b48: &mut [[u8; 48]; 32], cur: &[[u8; 16]; 32], h: usize| {
        let strip_n = 2 + (h + 1) * FORS_K_5F;
        for r in 0..FORS_K_5F {
            let xl = usize::from(indices[r]);
            let u = (((r << FORS_A_5F) | xl) >> (h + 1)) as u32;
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
        let pfx = pfx12(0x7F, 0x09, l as u8, h as u8, tree);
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
    let (_, t3, loc3) = coords[3];
    for step in 0..7 {
        pack_fors(&mut b48, &cur32, step);
        for l in 0..HT_LAYERS_5F {
            let (_, tr, loc) = coords[l];
            pack_ht(&mut b48[16 + l], l, step, tr, loc, cur32[16 + l], ht_base_n + l * 7 + step);
        }
        pack_ht(&mut b48[20], 3, 7 + step, t3, loc3, cur32[20], ht_base_n + 21 + 7 + step);
        hash48_opt(&pub_core, &b48, 21, &mut cur32, pad_avx512);
    }
    let (comp_r0, comp_r1, comp_r2, comp_l3h7, computed_root) = (cur32[16], cur32[17], cur32[18], cur32[19], cur32[20]);

    for step in 7..FORS_A_5F {
        pack_fors(&mut b48, &cur32, step);
        pub_core.hash_many_trunc16(&b48[..FORS_K_5F], &mut cur32[..FORS_K_5F]);
    }
    let fors_roots: [[u8; 16]; FORS_K_5F] = cur32[..FORS_K_5F].try_into().unwrap();
    let comp_val0 = h_commit_chunk_5f(&pub_core, j, &fors_roots);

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

// ============================================================================
// PART B: BLINCS-Turbo-Split (`3 x 384 B` = 6 blocks per WOTS key -> 9 lanes x 6 blocks for d=3!)
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FewTimeS {
    Fors { k: usize, a: usize },
    Pors { k: usize, big_a: usize, sib_cap: usize },
}

#[derive(Clone, Copy)]
pub struct TurboSplitParams {
    pub name: &'static str,
    pub pid: u8,
    pub d: usize,
    pub heights: [usize; 4],
    pub ft: FewTimeS,
    pub grind_f: u32,
    pub wots_sigma: u32,
}

impl TurboSplitParams {
    pub const fn total_h(&self) -> usize {
        let mut s = 0; let mut i = 0;
        while i < self.d { s += self.heights[i]; i += 1; }
        s
    }
    pub const fn top_split(&self) -> usize { self.heights[self.d - 1] / 2 }
    pub const fn ft_sig_bytes(&self) -> usize {
        match self.ft {
            FewTimeS::Fors { k, a } => k * (a + 1) * 16,
            FewTimeS::Pors { k, sib_cap, .. } => (k + sib_cap) * 16,
        }
    }
    pub const fn sig_bytes(&self) -> usize {
        32 + 4 + 4 * self.d + self.ft_sig_bytes() + self.d * W4_LEN * 16 + self.total_h() * 16 + (self.d + 1) * 16
    }
}

/// Full q=10^10, 135.8b classical, 6,848 B (+5.7%), 9 lanes x 6 blocks WOTS_OTK!
pub const TURBO_S_FORS18: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_fors18",
    pid: 0x81,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTimeS::Fors { k: 18, a: 10 },
    grind_f: 15,
    wots_sigma: 66,
};

/// q=2^30 (~1B like leanSPHINCS), 137.9b classical, 6,544 B (+64 B = +1.0%!), -30% KG, 9 lanes x 6 blocks!
pub const TURBO_S_Q30: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_q30",
    pid: 0x82,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTimeS::Fors { k: 18, a: 9 },
    grind_f: 15,
    wots_sigma: 66,
};

/// q=2^30 (~1B), 137.9b classical, 6,544 B (+64 B = +1.0%!), S=64 for absolute minimum verify latency!
pub const TURBO_S_Q30_S64: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_q30_s64",
    pid: 0x83,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTimeS::Fors { k: 18, a: 9 },
    grind_f: 15,
    wots_sigma: 64,
};

/// q=2^30 (~1B), 137.9b classical, 6,544 B (+64 B = +1.0%!), S=64 + Wave-0 64B fused wpk!
pub const TURBO_S_Q30_S64_W0: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_q30_w0",
    pid: 0x85,
    d: 3,
    heights: [8, 8, 14, 0],
    ft: FewTimeS::Fors { k: 18, a: 9 },
    grind_f: 15,
    wots_sigma: 64,
};

/// Full q=10^10, 135.8b classical, 6,848 B (+5.7%), S=64 + Wave-0 64B fused wpk!
pub const TURBO_S_FORS18_S64_W0: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_f18_w0",
    pid: 0x86,
    d: 3,
    heights: [8, 8, 15, 0],
    ft: FewTimeS::Fors { k: 18, a: 10 },
    grind_f: 15,
    wots_sigma: 64,
};

/// Full q=10^10, 138.5b classical (> 0x5F!), -38% SIGN, 7,380 B, 12 lanes x 6 blocks!
pub const TURBO_S_D4_FAST: TurboSplitParams = TurboSplitParams {
    name: "turbo_s_d4_fast",
    pid: 0x84,
    d: 4,
    heights: [6, 6, 6, 15],
    ft: FewTimeS::Pors { k: 16, big_a: 14, sib_cap: 148 },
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
fn layer_coords_ts(p: &TurboSplitParams, j: u64, l: usize) -> (u64, u64, usize) {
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

#[inline(always)]
fn h_commit_chunk_fors(th: &TreeHasher, pid: u8, j: u64, roots: &[[u8; 16]], k: usize) -> [u8; 16] {
    let mut buf = [0u8; 16 + 24 * 16];
    buf[..16].copy_from_slice(&hdr16(pid, 0x0A, 0, 0, j, 0));
    for r in 0..k {
        buf[16 + r * 16..32 + r * 16].copy_from_slice(&roots[r]);
    }
    let h = *th.hash(&buf[..16 + k * 16]).as_bytes();
    h[..16].try_into().unwrap()
}

/// Maps endpoint index `c in 0..64` -> `(chunk_q in 0..3, slot_in_chunk)` for 21 + 21 + 22 = 64!
#[inline(always)]
const fn split64_pos(c: usize) -> (usize, usize) {
    if c < 21 { (0, c) } else if c < 42 { (1, c - 21) } else { (2, c - 42) }
}

pub struct TurboSplitScratch {
    pairs: Vec<[u8; 32]>,
    b32: Vec<[u8; 32]>,
    cur: Vec<[u8; 16]>,
    next: Vec<[u8; 16]>,
    prf_in: Vec<[u8; 16]>,
    states: Vec<[u8; 16]>,
    otk_blocks: Vec<Block>,
    otk_mid: Vec<[u8; 32]>,
    m64: Vec<[u8; 64]>,
    nodes_a: Vec<[u8; 16]>,
    nodes_b: Vec<[u8; 16]>,
}

impl TurboSplitScratch {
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
            otk_blocks: vec![Block::ZERO; max_tile * 3 * 6], // 3 chunks x 6 blocks (384 B) per leaf
            otk_mid: vec![[0u8; 32]; max_tile * 3],
            m64: vec![[0u8; 64]; max_tile],
            nodes_a: vec![[0u8; 16]; max_tile],
            nodes_b: vec![[0u8; 16]; max_tile / 2],
        }
    }
}

fn compute_wots64_split_tile(sk_th: &TreeHasher, pub_th: &TreeHasher, pid: u8, leaves: &[(u8, u64)], sc: &mut TurboSplitScratch, out_pks: &mut [[u8; 16]]) {
    let n = leaves.len();
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        for p in 0..W4_PAIRS {
            sc.prf_in[idx * W4_PAIRS + p] = hdr16(pid, 0x05, l, 0x01, gi, p as u32);
        }
    }
    sk_th.hash_many(&sc.prf_in[..n * W4_PAIRS], &mut sc.pairs[..n * W4_PAIRS]);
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
    pub_th.hash_chains_32_trunc16(&sc.b32[..n * W4_LEN], u32::from(W4_STEPS), &mut sc.states[..n * W4_LEN]);

    let blk_slice = &mut sc.otk_blocks[..n * 3 * 6];
    let bytes = Block::bytes_mut(blk_slice);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let ep_base = idx * W4_LEN;
        let ranges = [(0usize, 21usize), (21, 42), (42, 64)];
        for (q, &(s, e)) in ranges.iter().enumerate() {
            let off = (idx * 3 + q) * 384;
            let dst = &mut bytes[off..off + 384];
            dst[..16].copy_from_slice(&hdr16(pid, 0x08, l, 0, gi, q as u32));
            let cnt = e - s;
            for i in 0..cnt {
                dst[16 + i * 16..32 + i * 16].copy_from_slice(&sc.states[ep_base + s + i]);
            }
            dst[16 + cnt * 16..384].fill(0);
        }
    }
    let batch = Batch::from_blocks(blk_slice, 384);
    pub_th.hash_many(&batch, &mut sc.otk_mid[..n * 3]);
    for (idx, &(l, gi)) in leaves.iter().enumerate() {
        let c0: &[u8; 16] = sc.otk_mid[idx * 3][..16].try_into().unwrap();
        let c1: &[u8; 16] = sc.otk_mid[idx * 3 + 1][..16].try_into().unwrap();
        let c2: &[u8; 16] = sc.otk_mid[idx * 3 + 2][..16].try_into().unwrap();
        pack64(&mut sc.m64[idx], hdr16(pid, 0x08, l, 1, gi, 0), c0, c1, c2);
    }
    pub_th.hash_many_trunc16(&sc.m64[..n], out_pks);
}

pub struct TurboSplitKeypair {
    pub p: TurboSplitParams,
    pub sk_key: [u8; 32],
    pub pk_bytes: [u8; 32],
    pub pub_key: [u8; 32],
    pub k_v: [u8; 32],
    pub top_levels: Vec<Vec<[u8; 16]>>,
}

#[inline(always)]
fn is_w0_64(pid: u8) -> bool { pid == 0x85 || pid == 0x86 }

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

impl TurboSplitKeypair {
    pub fn from_seed(p: TurboSplitParams, seed: &[u8; 32]) -> Self {
        let sk_key = *convenience::hash_with(Mode::DeriveKey(p.name), seed).as_bytes();
        let mut s2 = *seed; s2[0] ^= p.pid;
        let pk_full = *convenience::hash_with(Mode::DeriveKey("turbos-pk"), &s2).as_bytes();
        let mut pub_key = [0u8; 32];
        pub_key[..16].copy_from_slice(&pk_full[..16]);
        let sk_th = TreeHasher::new(Mode::Keyed(&sk_key));
        let pub_th = TreeHasher::new(Mode::Keyed(&pub_key));
        let mut sc = TurboSplitScratch::new();
        let top_l = (p.d - 1) as u8;
        let top_h = p.heights[p.d - 1];
        let top_leaves = 1usize << top_h;
        let mut leaves = vec![[0u8; 16]; top_leaves];
        let mut tile_ids = [(top_l, 0u64); 128];
        for base in (0..top_leaves).step_by(128) {
            for i in 0..128 { tile_ids[i] = (top_l, (base + i) as u64); }
            compute_wots64_split_tile(&sk_th, &pub_th, p.pid, &tile_ids, &mut sc, &mut leaves[base..base + 128]);
        }
        let mut top_levels = Vec::with_capacity(top_h + 1);
        top_levels.push(leaves);
        let split = p.top_split();
        for h in 0..top_h {
            let prev = &top_levels[h];
            let mut next = vec![[0u8; 16]; prev.len() / 2];
            let pfx = pfx12(p.pid, 0x09, top_l, h as u8, 0);
            if is_w0_64(p.pid) && h == split {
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

    pub fn sign(&self, msg: &[u8], salt: &[u8; 32], sc: &mut TurboSplitScratch) -> Vec<u8> {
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
                        FewTimeS::Fors { k, a } => {
                            extract_fors_bits(cand, &cand1, k, a, &mut ft_indices);
                            break 'grind (c, *cand);
                        }
                        FewTimeS::Pors { k, big_a, sib_cap } => {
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
            FewTimeS::Fors { k, a } => {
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
                        if is_w0_64(p.pid) && h == 0 {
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
                    in_cur = !in_cur;
                    width /= 2;
                }
                let roots = if in_cur { &sc.cur[..k] } else { &sc.next[..k] };
                h_commit_chunk_fors(&pub_th, p.pid, j, roots, k)
            }
            FewTimeS::Pors { k, big_a, sib_cap } => {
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
        for l in 0..p.d { coords[l] = layer_coords_ts(&p, j, l); }
        let mut active_pairs = [[[0u8; 32]; W4_PAIRS]; 4];
        let mut lower_roots = [[0u8; 16]; 3];
        let mut cur_sib_off = ht_sibs_off;
        let mut ids_buf = [(0u8, 0u64); 256];
        for l in 0..(p.d - 1) {
            let h_l = p.heights[l];
            let leaves_l = 1usize << h_l;
            let (_, tree, local) = coords[l];
            let base = tree << h_l;
            for i in 0..leaves_l { ids_buf[i] = (l as u8, base + i as u64); }
            let mut tmp_nodes = [[0u8; 16]; 256];
            compute_wots64_split_tile(&sk_th, &pub_th, p.pid, &ids_buf[..leaves_l], sc, &mut tmp_nodes[..leaves_l]);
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
        sig
    }
}

pub fn verify_turbo_split(p: &TurboSplitParams, pk_bytes: &[u8; 32], msg: &[u8], sig: &[u8], pad_avx512: bool) -> bool {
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
        FewTimeS::Fors { k, a } => { extract_fors_bits(&xs[0], &xs[1], k, a, &mut ft_indices); k }
        FewTimeS::Pors { k, big_a, .. } => {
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
        coords[l] = layer_coords_ts(p, j, l);
        targets[l].copy_from_slice(&sig[ckpt_off + l * 16..ckpt_off + (l + 1) * 16]);
    }
    let c_top_mid: [u8; 16] = sig[ckpt_off + p.d * 16..ckpt_off + (p.d + 1) * 16].try_into().unwrap();

    // 1. Leaves + H_WOTS
    let mut in32 = [[0u8; 32]; 4 * W4_LEN];
    let mut out32 = [[0u8; 16]; 4 * W4_LEN];
    let leaf_pfx = pfx12(p.pid, 0x06, 0, 0, j);
    let (ft_chunks, _) = sig[ft_off..ft_off + p.ft_sig_bytes()].as_chunks::<16>();
    match p.ft {
        FewTimeS::Fors { k, a } => {
            for r in 0..k {
                let g = ((r << a) | usize::from(ft_indices[r])) as u32;
                in32[r][..12].copy_from_slice(&leaf_pfx);
                in32[r][12..16].copy_from_slice(&g.to_le_bytes());
                in32[r][16..32].copy_from_slice(&ft_chunks[r]);
            }
        }
        FewTimeS::Pors { k, .. } => {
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

    // 2. Direct zero-copy scatter into `3*d x 384 B` (d=3: 9 chunks x 6 blocks = 3,456 B!)
    let mut otk_blocks = [Block::ZERO; 4 * 3 * 6];
    let otk_bytes = Block::bytes_mut(&mut otk_blocks[..p.d * 3 * 6]);
    for l in 0..p.d {
        for q in 0..3usize {
            let off = (l * 3 + q) * 384;
            otk_bytes[off..off + 16].copy_from_slice(&hdr16(p.pid, 0x08, l as u8, 0, coords[l].0, q as u32));
        }
    }

    let total_c = p.d * W4_LEN;
    let c3 = cnt[3];
    let c32 = c3 + cnt[2];
    let n_nz = c32 + cnt[1];
    let mut cur_pos = [0usize, c32, c3, 0];
    let mut dst_off = [0u16; 4 * W4_LEN];
    let (wots_chunks, _) = sig[wots_off..wots_off + total_c * 16].as_chunks::<16>();
    for l in 0..p.d {
        let cpfx = pfx12(p.pid, 0x07, l as u8, 0, coords[l].0);
        let base = l * W4_LEN;
        for c in 0..W4_LEN {
            let (q, in_q) = split64_pos(c);
            let off = (l * 3 + q) * 384 + 16 + in_q * 16;
            let vc = digits[l][c];
            let chunk = &wots_chunks[base + c];
            if vc == 0 {
                otk_bytes[off..off + 16].copy_from_slice(chunk);
            } else {
                let slot = cur_pos[usize::from(vc)];
                cur_pos[usize::from(vc)] = slot + 1;
                in32[slot][..12].copy_from_slice(&cpfx);
                in32[slot][3] = c as u8;
                in32[slot][12..16].copy_from_slice(&u32::from(W4_STEPS - vc).to_le_bytes());
                in32[slot][16..32].copy_from_slice(chunk);
                dst_off[slot] = off as u16;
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
            let off = usize::from(dst_off[i]);
            otk_bytes[off..off + 16].copy_from_slice(&out32[i]);
        }
    }

    // 3. ONE SINGLE wide call over 3*d x 384 B (d=3: 9 lanes x 6 blocks -> x16 AVX-512 / q8_sc1 NEON!)
    let mut otk_mid = [[0u8; 32]; 4 * 3];
    let batch = Batch::from_blocks(&otk_blocks[..p.d * 3 * 6], 384);
    pub_core.hash_many(&batch, &mut otk_mid[..p.d * 3]);

    let mut m64 = [[0u8; 64]; 32];
    let mut wpks = [[0u8; 16]; 32];
    let w0_fused = is_w0_64(p.pid) && matches!(p.ft, FewTimeS::Fors { .. });
    if !w0_fused {
        for l in 0..p.d {
            let c0: &[u8; 16] = otk_mid[l * 3][..16].try_into().unwrap();
            let c1: &[u8; 16] = otk_mid[l * 3 + 1][..16].try_into().unwrap();
            let c2: &[u8; 16] = otk_mid[l * 3 + 2][..16].try_into().unwrap();
            pack64(&mut m64[l], hdr16(p.pid, 0x08, l as u8, 1, coords[l].0, 0), c0, c1, c2);
        }
        hash64_opt(&pub_core, &m64, p.d, &mut wpks, pad_avx512);
    }

    // 4. HT segment descriptors (d + 1 segments, ALL ready at Wave 0!)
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
    for l in 0..p.d { seg_cur[l] = wpks[l]; }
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

    let comp_val0: [u8; 16];
    match p.ft {
        FewTimeS::Fors { k, a } => {
            let fors_npfx = pfx12(p.pid, 0x09, 0xFF, 0, j);
            for r in 0..k { b48[r][..12].copy_from_slice(&fors_npfx); }

            let mut fh = 0usize;
            if w0_fused {
                // WAVE 0 FUSED 64B: k FORS h=0 (64B zero-padded) | d WOTS_OTK 64B parents -> wpk[0..d] | top_seg h=split (64B zero-padded)!
                // 18 + 3 + 1 = 22 lanes = 2x p11 EXACT on NEON, 1x x32 on AVX-512 — ZERO separate wpk call!
                for r in 0..k {
                    let xl = usize::from(ft_indices[r]);
                    let u = (((r << a) | xl) >> 1) as u32;
                    let sib = ft_chunks[k + r];
                    let dst = &mut m64[r];
                    dst[..12].copy_from_slice(&fors_npfx);
                    dst[3] = 0;
                    dst[12..16].copy_from_slice(&u.to_le_bytes());
                    let mask = 0u128.wrapping_sub((xl & 1) as u128);
                    let cw = u128::from_ne_bytes(ft_cur[r]);
                    let sw = u128::from_ne_bytes(sib);
                    dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
                    dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
                    dst[48..64].fill(0);
                }
                for l in 0..p.d {
                    let c0: &[u8; 16] = otk_mid[l * 3][..16].try_into().unwrap();
                    let c1: &[u8; 16] = otk_mid[l * 3 + 1][..16].try_into().unwrap();
                    let c2: &[u8; 16] = otk_mid[l * 3 + 2][..16].try_into().unwrap();
                    pack64(&mut m64[k + l], hdr16(p.pid, 0x08, l as u8, 1, coords[l].0, 0), c0, c1, c2);
                }
                let w0_has_top = seg_h[p.d] < seg_end_h[p.d];
                let mut w0_n = k + p.d;
                if w0_has_top {
                    let (_, tree, local) = coords[top_l];
                    let h = seg_h[p.d];
                    let pfx = pfx12(p.pid, 0x09, top_l as u8, h as u8, tree);
                    let u = (local >> (h + 1)) as u32;
                    let sib = ht_chunks[seg_sib_base[p.d] + (h - seg_start_h[p.d])];
                    let dst = &mut m64[w0_n];
                    dst[..12].copy_from_slice(&pfx);
                    dst[12..16].copy_from_slice(&u.to_le_bytes());
                    let mask = 0u128.wrapping_sub(((local >> h) & 1) as u128);
                    let cw = u128::from_ne_bytes(seg_cur[p.d]);
                    let sw = u128::from_ne_bytes(sib);
                    dst[16..32].copy_from_slice(&((cw & !mask) | (sw & mask)).to_ne_bytes());
                    dst[32..48].copy_from_slice(&((sw & !mask) | (cw & mask)).to_ne_bytes());
                    dst[48..64].fill(0);
                    w0_n += 1;
                }
                hash64_opt(&pub_core, &m64, w0_n, &mut wpks, pad_avx512);
                ft_cur[..k].copy_from_slice(&wpks[..k]);
                for l in 0..p.d { seg_cur[l] = wpks[k + l]; }
                if w0_has_top { seg_cur[p.d] = wpks[k + p.d]; seg_h[p.d] += 1; }
                fh = 1;
            }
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
                if n == 0 { break; }
                hash48_opt(&pub_core, &b48, n, &mut out48, pad_avx512);
                let base_s = if has_f { ft_cur[..k].copy_from_slice(&out48[..k]); fh += 1; k } else { 0 };
                for i in 0..n_sm {
                    let s = seg_map[i];
                    seg_cur[s] = out48[base_s + i];
                    seg_h[s] += 1;
                }
            }
            comp_val0 = h_commit_chunk_fors(&pub_core, p.pid, j, &ft_cur[..k], k);
        }
        FewTimeS::Pors { k, big_a, sib_cap } => {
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
            let mut pad_nz = 0u8;
            for ch in &ft_chunks[k + sib_pos..k + sib_cap] {
                for &b in ch { pad_nz |= b; }
            }
            if pad_nz != 0 { return false; }
            comp_val0 = ft_cur[0];
        }
    }

    let mut diff = 0u8;
    for i in 0..16 {
        diff |= comp_val0[i] ^ targets[0][i];
        for l in 0..(p.d - 1) { diff |= seg_cur[l][i] ^ targets[l + 1][i]; }
        diff |= seg_cur[top_l][i] ^ c_top_mid[i];
        diff |= seg_cur[p.d][i] ^ root[i];
    }
    std::hint::black_box(diff) == 0
}
