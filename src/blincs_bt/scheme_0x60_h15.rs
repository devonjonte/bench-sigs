//! Full real-cryptographic `BLINCS-128` (`0x60`) variant with heights `[8, 8, 15]` (`H = 31`,
//! `32,768` top leaves -> halves KeyGen & TopCache vs `[7, 8, 16]` at identical `6,240 B` wire,
//! identical security, identical Verify!) using our Z3-proved `t < 2^58` counter-tweak
//! `blake3-servil-core` API, `0xD KDF_SALT`, `H_SALT`, `H_MSG`, and normative smallest `ctr_f`/`ctr_w`.

use blake3_servil_core::throughput::TreeHasher;
use blake3_servil_core::{Mode, convenience};

pub const SIG_LEN_H15: usize = 6_240;
const PID: u8 = 0x60;
const PID_SHIFT: u64 = (PID as u64) << 46;
const PUB_LABEL: &[u8; 15] = b"BLINCS-128-PUB\0";
const N: usize = 16;

const H_L0: usize = 8;
const H_L1: usize = 8;
const H_L2: usize = 15;
const TOP_LOW_H: usize = 8;
const TOP_HIGH_H: usize = 7; // L2 split at h=8 -> [8, 7] -> waves [20x7, 19, 16] = 175 sibs = 2,800 B!
const L2_LEAVES: usize = 1 << H_L2;
const HYPER_MASK: u32 = (1u32 << 31) - 1;

const FORS_K: usize = 16;
const FORS_A: usize = 9;
const FORS_T: usize = 512;
const WOTS_LEN: usize = 64;
const WOTS_PAIRS: usize = 32;
const WOTS_STEPS: u8 = 3;
const WOTS_SIGMA: u16 = 68;
const CTR_W_LIMIT: u32 = 1u32 << 21;

const fn t_k_v() -> u64 { (0x1 << 54) | PID_SHIFT }
const fn t_k_1() -> u64 { (0x2 << 54) | PID_SHIFT }
const fn t_h_subset(ctr_f: u32) -> u64 { (0x3 << 54) | PID_SHIFT | (ctr_f as u64) }
const fn t_fors_prf(j: u32, pair: u16) -> u64 { (0x4 << 54) | PID_SHIFT | ((j as u64) << 12) | (pair as u64) }
const fn t_fors_leaf(j: u32, leaf: u16) -> u64 { (0x5 << 54) | ((j as u64) << 13) | (leaf as u64) }
const fn t_fors_node(j: u32, h: u8, u: u16) -> u64 { (0x6 << 54) | ((j as u64) << 16) | ((h as u64) << 12) | (u as u64) }
const fn t_h_commit(j: u32, lvl: u8, q: u8) -> u64 { (0x7 << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64) }
const fn t_wots_prf(l: u8, gi: u32, pair: u8) -> u64 { (0x8 << 54) | PID_SHIFT | ((l as u64) << 36) | ((gi as u64) << 5) | (pair as u64) }
const fn t_wots_chain(l: u8, gi: u32, c: u8, step: u8) -> u64 { (0x9 << 54) | ((l as u64) << 39) | ((gi as u64) << 8) | ((c as u64) << 2) | (step as u64) }
const fn t_wots_otk(l: u8, gi: u32, lvl: u8, q: u8) -> u64 { (0xA << 54) | ((l as u64) << 37) | ((gi as u64) << 6) | ((lvl as u64) << 4) | (q as u64) }
const fn t_ht_node(l: u8, tree: u32, h: u8, u: u16) -> u64 { (0xB << 54) | ((l as u64) << 44) | ((tree as u64) << 20) | ((h as u64) << 15) | (u as u64) }
const fn t_h_wots(l: u8, gi: u32, ctr_w: u32) -> u64 { (0xC << 54) | ((l as u64) << 52) | ((gi as u64) << 21) | (ctr_w as u64) }
const fn t_kdf_salt() -> u64 { (0xD << 54) | PID_SHIFT }

#[inline]
const fn heap_slot(h: usize, u: usize) -> usize { (1usize << (H_L2 - h)) + u }

#[inline]
fn expand_pub(pk_seed: &[u8; N]) -> [u8; 32] {
    let mut k = [0u8; 32];
    k[..16].copy_from_slice(pk_seed);
    k[16..31].copy_from_slice(PUB_LABEL);
    k[31] = PID;
    k
}

#[inline]
fn wots_sum(h16: &[u8; N]) -> u16 {
    let lo = u64::from_le_bytes(h16[0..8].try_into().unwrap());
    let hi = u64::from_le_bytes(h16[8..16].try_into().unwrap());
    let s = |x: u64| -> u16 {
        let s0 = (x & 0x3333_3333_3333_3333) + ((x >> 2) & 0x3333_3333_3333_3333);
        let s1 = (s0 & 0x0F0F_0F0F_0F0F_0F0F) + ((s0 >> 4) & 0x0F0F_0F0F_0F0F_0F0F);
        (s1.wrapping_mul(0x0101_0101_0101_0101) >> 56) as u16
    };
    s(lo) + s(hi)
}

#[inline]
fn decode_digits(h16: &[u8; N]) -> ([u8; WOTS_LEN], u16) {
    let mut d = [0u8; WOTS_LEN];
    let mut sum = 0u16;
    for (i, &b) in h16.iter().enumerate() {
        let d0 = b & 3; let d1 = (b >> 2) & 3; let d2 = (b >> 4) & 3; let d3 = (b >> 6) & 3;
        d[4 * i] = d0; d[4 * i + 1] = d1; d[4 * i + 2] = d2; d[4 * i + 3] = d3;
        sum += u16::from(d0) + u16::from(d1) + u16::from(d2) + u16::from(d3);
    }
    (d, sum)
}

#[inline]
fn parse_subset(x0: &[u8; 32]) -> Option<(u32, [u16; FORS_K])> {
    if (u16::from_le_bytes([x0[4], x0[5]]) & 0x3FFF) != 0 { return None; }
    let j = u32::from_le_bytes([x0[0], x0[1], x0[2], x0[3]]) & HYPER_MASK;
    let mut fi = [0u16; FORS_K];
    for m in 0..FORS_K {
        let bit = m * 9; let byte = 8 + (bit >> 3); let sh = bit & 7;
        fi[m] = (u16::from_le_bytes([x0[byte], x0[byte + 1]]) >> sh) & 0x1FF;
    }
    Some((j, fi))
}

#[inline]
fn fold_h_commit(th: &TreeHasher, j: u32, roots: &[[u8; N]; FORS_K]) -> [u8; N] {
    let mut b0 = [[0u8; 64]; 4];
    let mut c0 = [0u64; 4];
    for q in 0..4 {
        b0[q][0..16].copy_from_slice(&roots[4 * q]);
        b0[q][16..32].copy_from_slice(&roots[4 * q + 1]);
        b0[q][32..48].copy_from_slice(&roots[4 * q + 2]);
        b0[q][48..64].copy_from_slice(&roots[4 * q + 3]);
        c0[q] = t_h_commit(j, 0, q as u8);
    }
    let mut mid = [[0u8; N]; 4];
    th.compress_many_at_trunc16(&b0, &c0, &mut mid);
    let mut b1 = [0u8; 64];
    b1[0..16].copy_from_slice(&mid[0]); b1[16..32].copy_from_slice(&mid[1]);
    b1[32..48].copy_from_slice(&mid[2]); b1[48..64].copy_from_slice(&mid[3]);
    th.compress_at(&b1, t_h_commit(j, 1, 0)).as_bytes()[..16].try_into().unwrap()
}

pub struct Scratch0x60H15 {
    prf: Vec<[u8; 32]>,
    ch0: Vec<[u8; N]>,
    ch1: Vec<[u8; N]>,
    ctrs: Vec<u64>,
    blk64: Vec<[u8; 64]>,
    mid: Vec<[u8; N]>,
    pairs32: Vec<[u8; 32]>,
    f_prf: Vec<[u8; 32]>,
    f_lf: Vec<[u8; N]>,
    f_pairs: Vec<[u8; 32]>,
    f_nxt: Vec<[u8; N]>,
}

impl Scratch0x60H15 {
    const TILE: usize = 64;
    pub fn new() -> Self {
        let t = Self::TILE;
        Self {
            prf: vec![[0u8; 32]; t * WOTS_PAIRS],
            ch0: vec![[0u8; N]; t * WOTS_LEN],
            ch1: vec![[0u8; N]; t * WOTS_LEN],
            ctrs: vec![0u64; (t * WOTS_LEN).max(2048)],
            blk64: vec![[0u8; 64]; t * 16],
            mid: vec![[0u8; N]; t * 16],
            pairs32: vec![[0u8; 32]; 256],
            f_prf: vec![[0u8; 32]; 1024],
            f_lf: vec![[0u8; N]; 2048],
            f_pairs: vec![[0u8; 32]; 1024],
            f_nxt: vec![[0u8; N]; 1024],
        }
    }

    fn build_leaves(&mut self, sk_th: &TreeHasher, bulk: &TreeHasher, layer: u8, gi_start: u32, count: usize, out: &mut [[u8; N]]) {
        let tp = count * WOTS_PAIRS;
        let tc = count * WOTS_LEN;
        sk_th.compress_counter_range(&[], t_wots_prf(layer, gi_start, 0), &mut self.prf[..tp]);
        for p in 0..tp {
            self.ch0[2 * p].copy_from_slice(&self.prf[p][..16]);
            self.ch0[2 * p + 1].copy_from_slice(&self.prf[p][16..]);
        }
        for k in 0..count {
            let gi = gi_start + k as u32;
            for c in 0..WOTS_LEN { self.ctrs[k * WOTS_LEN + c] = t_wots_chain(layer, gi, c as u8, 0); }
        }
        for step in 0..WOTS_STEPS {
            if step % 2 == 0 {
                bulk.compress_many_at_trunc16(&self.ch0[..tc], &self.ctrs[..tc], &mut self.ch1[..tc]);
            } else {
                bulk.compress_many_at_trunc16(&self.ch1[..tc], &self.ctrs[..tc], &mut self.ch0[..tc]);
            }
            if step + 1 < WOTS_STEPS { for c in &mut self.ctrs[..tc] { *c += 1; } }
        }
        let n0 = count * 16;
        for k in 0..count {
            let gi = gi_start + k as u32;
            for q in 0..16 {
                let d = k * 16 + q; let s = k * 64 + q * 4;
                self.blk64[d][0..16].copy_from_slice(&self.ch1[s]);
                self.blk64[d][16..32].copy_from_slice(&self.ch1[s + 1]);
                self.blk64[d][32..48].copy_from_slice(&self.ch1[s + 2]);
                self.blk64[d][48..64].copy_from_slice(&self.ch1[s + 3]);
                self.ctrs[d] = t_wots_otk(layer, gi, 0, q as u8);
            }
        }
        bulk.compress_many_at_trunc16(&self.blk64[..n0], &self.ctrs[..n0], &mut self.mid[..n0]);
        let n1 = count * 4;
        for k in 0..count {
            let gi = gi_start + k as u32;
            for q in 0..4 {
                let d = k * 4 + q; let s = k * 16 + q * 4;
                self.blk64[d][0..16].copy_from_slice(&self.mid[s]);
                self.blk64[d][16..32].copy_from_slice(&self.mid[s + 1]);
                self.blk64[d][32..48].copy_from_slice(&self.mid[s + 2]);
                self.blk64[d][48..64].copy_from_slice(&self.mid[s + 3]);
                self.ctrs[d] = t_wots_otk(layer, gi, 1, q as u8);
            }
        }
        bulk.compress_many_at_trunc16(&self.blk64[..n1], &self.ctrs[..n1], &mut self.ch0[..n1]);
        for k in 0..count {
            let gi = gi_start + k as u32;
            let s = k * 4;
            self.blk64[k][0..16].copy_from_slice(&self.ch0[s]);
            self.blk64[k][16..32].copy_from_slice(&self.ch0[s + 1]);
            self.blk64[k][32..48].copy_from_slice(&self.ch0[s + 2]);
            self.blk64[k][48..64].copy_from_slice(&self.ch0[s + 3]);
            self.ctrs[k] = t_wots_otk(layer, gi, 2, 0);
        }
        bulk.compress_many_at_trunc16(&self.blk64[..count], &self.ctrs[..count], out);
    }

    fn fold_ht(&mut self, bulk: &TreeHasher, core: &TreeHasher, l: u8, tree: u32, h: u8, u_base: usize, cur: &[[u8; N]], nxt: &mut [[u8; N]]) {
        let pairs = nxt.len();
        for i in 0..pairs {
            self.pairs32[i][..16].copy_from_slice(&cur[2 * i]);
            self.pairs32[i][16..].copy_from_slice(&cur[2 * i + 1]);
            self.ctrs[i] = t_ht_node(l, tree, h, (u_base + i) as u16);
        }
        if pairs >= 32 { bulk } else { core }.compress_many_at_trunc16(&self.pairs32[..pairs], &self.ctrs[..pairs], nxt);
    }
}

pub struct Keypair0x60H15 {
    sk: [u8; 32],
    pub_key: [u8; 32],
    k_v: [u8; 32],
    pub vk_bytes: [u8; 32],
    top_nodes: Box<[[u8; N]]>,
}

impl Keypair0x60H15 {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let sk = *convenience::hash_with(Mode::DeriveKey("BLINCS-0x60-h15 secret"), seed).as_bytes();
        let pk_seed: [u8; N] = convenience::hash_with(Mode::DeriveKey("BLINCS-0x60-h15 public"), seed).as_bytes()[..16].try_into().unwrap();
        let pub_key = expand_pub(&pk_seed);
        let sk_th = TreeHasher::new(Mode::Keyed(&sk));
        let bulk = TreeHasher::new(Mode::Keyed(&pub_key));
        let core = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();
        let mut sc = Scratch0x60H15::new();
        let mut nodes = vec![[0u8; N]; L2_LEAVES].into_boxed_slice();
        let mut cur = [[0u8; N]; Scratch0x60H15::TILE];
        let mut nxt = [[0u8; N]; Scratch0x60H15::TILE / 2];

        for tile in 0..(L2_LEAVES / Scratch0x60H15::TILE) {
            let gi_start = (tile * Scratch0x60H15::TILE) as u32;
            sc.build_leaves(&sk_th, &bulk, 2, gi_start, Scratch0x60H15::TILE, &mut cur);
            let mut w = Scratch0x60H15::TILE;
            for h in 1..=6 {
                let pairs = w / 2;
                let ub = tile * pairs;
                sc.fold_ht(&bulk, &core, 2, 0, h as u8, ub, &cur[..w], &mut nxt[..pairs]);
                let db = heap_slot(h, ub);
                nodes[db..db + pairs].copy_from_slice(&nxt[..pairs]);
                cur[..pairs].copy_from_slice(&nxt[..pairs]);
                w = pairs;
            }
        }
        let mut pbuf = [[0u8; 32]; 256];
        let mut cbuf = [0u64; 256];
        let mut obuf = [[0u8; N]; 256];
        for h in 7..=H_L2 {
            let pairs = L2_LEAVES >> h;
            let cb = heap_slot(h - 1, 0);
            let db = heap_slot(h, 0);
            for i in 0..pairs {
                pbuf[i][..16].copy_from_slice(&nodes[cb + 2 * i]);
                pbuf[i][16..].copy_from_slice(&nodes[cb + 2 * i + 1]);
                cbuf[i] = t_ht_node(2, 0, h as u8, i as u16);
            }
            (if pairs >= 32 { &bulk } else { &core }).compress_many_at_trunc16(&pbuf[..pairs], &cbuf[..pairs], &mut obuf[..pairs]);
            nodes[db..db + pairs].copy_from_slice(&obuf[..pairs]);
        }
        let root = nodes[heap_slot(H_L2, 0)];
        let k_v = *core.compress_at(&root, t_k_v()).as_bytes();
        let mut vk_bytes = [0u8; 32];
        vk_bytes[..16].copy_from_slice(&pk_seed);
        vk_bytes[16..].copy_from_slice(&root);
        Self { sk, pub_key, k_v, vk_bytes, top_nodes: nodes }
    }

    pub fn sign(&self, msg: &[u8], opt_rand: &[u8; 32], sc: &mut Scratch0x60H15) -> [u8; SIG_LEN_H15] {
        let sk_core = TreeHasher::new(Mode::Keyed(&self.sk)).on_this_core();
        let sk_bulk = TreeHasher::new(Mode::Keyed(&self.sk));
        let kv_bulk = TreeHasher::new(Mode::Keyed(&self.k_v));
        let kv_core = TreeHasher::new(Mode::Keyed(&self.k_v)).on_this_core();
        let bulk = TreeHasher::new(Mode::Keyed(&self.pub_key));
        let core = TreeHasher::new(Mode::Keyed(&self.pub_key)).on_this_core();

        // 0xD KDF_SALT + H_SALT + 0x2 K_1 + H_MSG
        let mut sblk = [0u8; 64];
        sblk[..32].copy_from_slice(&self.vk_bytes);
        sblk[32..].copy_from_slice(opt_rand);
        let k_salt = *sk_core.compress_at(&sblk, t_kdf_salt()).as_bytes();
        let r = *TreeHasher::new(Mode::Keyed(&k_salt)).on_this_core().hash(msg).as_bytes();
        let k_1 = *kv_core.compress_at(&r, t_k_1()).as_bytes();
        let mu = *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes();

        // Normative smallest ctr_f
        let mut sub_out = [[0u8; 32]; 256];
        let mut ctr_f = 0u32;
        let mut j = 0u32;
        let mut fors_idx = [0u16; FORS_K];
        'fgrind: loop {
            kv_bulk.compress_counter_range(&mu, t_h_subset(ctr_f), &mut sub_out);
            for (i, d) in sub_out.iter().enumerate() {
                if let Some((jj, fi)) = parse_subset(d) {
                    ctr_f += i as u32; j = jj; fors_idx = fi; break 'fgrind;
                }
            }
            ctr_f = ctr_f.wrapping_add(256);
        }

        // FORS 16 x 2^9 in 4-tree tiles
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut f_sibs = [[[0u8; N]; FORS_K]; FORS_A];
        let mut f_roots = [[0u8; N]; FORS_K];
        for tile in 0..4 {
            let ts = tile * 4;
            sk_bulk.compress_counter_range(&[], t_fors_prf(j, (tile * 1024) as u16), &mut sc.f_prf);
            for p in 0..1024 {
                sc.f_lf[2 * p].copy_from_slice(&sc.f_prf[p][..16]);
                sc.f_lf[2 * p + 1].copy_from_slice(&sc.f_prf[p][16..]);
            }
            for lt in 0..4 { raw_leaves[ts + lt] = sc.f_lf[lt * 512 + usize::from(fors_idx[ts + lt])]; }
            for i in 0..2048 { sc.ctrs[i] = t_fors_leaf(j, (tile * 2048 + i) as u16); }
            for half in 0..2 {
                let off = half * 1024;
                bulk.compress_many_at_trunc16(&sc.f_lf[off..off + 1024], &sc.ctrs[off..off + 1024], &mut sc.f_nxt);
                sc.f_lf[off..off + 1024].copy_from_slice(&sc.f_nxt);
            }
            let mut cpt = 512usize;
            for h in 0..FORS_A {
                for lt in 0..4 { f_sibs[h][ts + lt] = sc.f_lf[lt * cpt + ((usize::from(fors_idx[ts + lt]) >> h) ^ 1)]; }
                let npt = cpt / 2;
                let cnt = 4 * npt;
                let ub = ts * npt;
                for i in 0..cnt {
                    sc.f_pairs[i][..16].copy_from_slice(&sc.f_lf[2 * i]);
                    sc.f_pairs[i][16..].copy_from_slice(&sc.f_lf[2 * i + 1]);
                    sc.ctrs[i] = t_fors_node(j, (h + 1) as u8, (ub + i) as u16);
                }
                (if cnt >= 32 { &bulk } else { &core }).compress_many_at_trunc16(&sc.f_pairs[..cnt], &sc.ctrs[..cnt], &mut sc.f_nxt[..cnt]);
                sc.f_lf[..cnt].copy_from_slice(&sc.f_nxt[..cnt]);
                cpt = npt;
            }
            f_roots[ts..ts + 4].copy_from_slice(&sc.f_lf[..4]);
        }
        let val0 = fold_h_commit(&core, j, &f_roots);

        // Coords for [8, 8, 15]
        let gi0 = j; let tree0 = gi0 >> H_L0; let leaf0 = (gi0 & 255) as usize;
        let gi1 = tree0; let tree1 = gi1 >> H_L1; let leaf1 = (gi1 & 255) as usize;
        let gi2 = tree1; let leaf2 = (gi2 & 32767) as usize;
        let gi = [gi0, gi1, gi2];

        // Build L0 (256 leaves) & L1 (256 leaves)
        let mut build_h8 = |layer: u8, tree: u32, target: usize| -> ([u8; N], [[u8; N]; 8]) {
            let mut cur = [[0u8; N]; 256];
            let mut nxt = [[0u8; N]; 128];
            let gbase = tree << 8;
            for off in (0..256).step_by(Scratch0x60H15::TILE) {
                sc.build_leaves(&sk_bulk, &bulk, layer, gbase + off as u32, Scratch0x60H15::TILE, &mut cur[off..off + Scratch0x60H15::TILE]);
            }
            let mut sibs = [[0u8; N]; 8];
            let mut w = 256usize;
            for h in 0..8 {
                sibs[h] = cur[(target >> h) ^ 1];
                sc.fold_ht(&bulk, &core, layer, tree, (h + 1) as u8, 0, &cur[..w], &mut nxt[..w / 2]);
                cur[..w / 2].copy_from_slice(&nxt[..w / 2]);
                w /= 2;
            }
            (cur[0], sibs)
        };
        let (root_l0, sibs_l0) = build_h8(0, tree0, leaf0);
        let (root_l1, sibs_l1) = build_h8(1, tree1, leaf1);

        // L2 (height 15, cached h=1..=15): recompute only single h=0 sibling leaf!
        let mut sibs_l2 = [[0u8; N]; H_L2];
        {
            let sib_gi = (leaf2 ^ 1) as u32;
            let mut prf = [[0u8; 32]; WOTS_PAIRS];
            sk_core.compress_counter_range(&[], t_wots_prf(2, sib_gi, 0), &mut prf);
            let mut init = [[0u8; N]; WOTS_LEN];
            let mut bc = [0u64; WOTS_LEN];
            for p in 0..WOTS_PAIRS {
                init[2 * p].copy_from_slice(&prf[p][..16]); init[2 * p + 1].copy_from_slice(&prf[p][16..]);
                bc[2 * p] = t_wots_chain(2, sib_gi, (2 * p) as u8, 0); bc[2 * p + 1] = t_wots_chain(2, sib_gi, (2 * p + 1) as u8, 0);
            }
            let mut pk64 = [[0u8; N]; WOTS_LEN];
            core.compress_chains_16_trunc16(&init, &bc, 3, &mut pk64);
            let mut b0 = [[0u8; 64]; 16]; let mut c0 = [0u64; 16]; let mut m16 = [[0u8; N]; 16];
            for q in 0..16 {
                b0[q][0..16].copy_from_slice(&pk64[4*q]); b0[q][16..32].copy_from_slice(&pk64[4*q+1]);
                b0[q][32..48].copy_from_slice(&pk64[4*q+2]); b0[q][48..64].copy_from_slice(&pk64[4*q+3]);
                c0[q] = t_wots_otk(2, sib_gi, 0, q as u8);
            }
            core.compress_many_at_trunc16(&b0, &c0, &mut m16);
            let mut m4 = [[0u8; N]; 4];
            for q in 0..4 {
                b0[q][0..16].copy_from_slice(&m16[4*q]); b0[q][16..32].copy_from_slice(&m16[4*q+1]);
                b0[q][32..48].copy_from_slice(&m16[4*q+2]); b0[q][48..64].copy_from_slice(&m16[4*q+3]);
                c0[q] = t_wots_otk(2, sib_gi, 1, q as u8);
            }
            core.compress_many_at_trunc16(&b0[..4], &c0[..4], &mut m4);
            b0[0][0..16].copy_from_slice(&m4[0]); b0[0][16..32].copy_from_slice(&m4[1]);
            b0[0][32..48].copy_from_slice(&m4[2]); b0[0][48..64].copy_from_slice(&m4[3]);
            sibs_l2[0] = core.compress_at(&b0[0], t_wots_otk(2, sib_gi, 2, 0)).as_bytes()[..16].try_into().unwrap();
        }
        for h in 1..H_L2 { sibs_l2[h] = self.top_nodes[heap_slot(h, (leaf2 >> h) ^ 1)]; }
        let top_mid = self.top_nodes[heap_slot(TOP_LOW_H, leaf2 >> TOP_LOW_H)];

        // WOTS+C signatures for L0, L1, L2
        let ckpts = [val0, root_l0, root_l1, top_mid];
        let mut ctr_w = [0u32; 3];
        let mut wots = [[[0u8; N]; WOTS_LEN]; 3];
        let mut w_out_g = [[0u8; N]; 128];
        for l in 0..3 {
            let mut cw = 0u32;
            let mut digits = [0u8; WOTS_LEN];
            'wgrind: loop {
                core.compress_counter_range_trunc16(&ckpts[l], t_h_wots(l as u8, gi[l], cw), &mut w_out_g);
                for (i, d) in w_out_g.iter().enumerate() {
                    if wots_sum(d) == WOTS_SIGMA {
                        cw += i as u32; digits = decode_digits(d).0; break 'wgrind;
                    }
                }
                cw += 128;
            }
            ctr_w[l] = cw;
            let mut prf = [[0u8; 32]; WOTS_PAIRS];
            sk_core.compress_counter_range(&[], t_wots_prf(l as u8, gi[l], 0), &mut prf);
            for p in 0..WOTS_PAIRS {
                wots[l][2 * p].copy_from_slice(&prf[p][..16]); wots[l][2 * p + 1].copy_from_slice(&prf[p][16..]);
            }
            let mut ib = [[0u8; N]; 64]; let mut cb = [0u64; 64]; let mut id = [0usize; 64]; let mut ob = [[0u8; N]; 64];
            for step in 0..WOTS_STEPS {
                let max_d = 2 - step; let mut cnt = 0;
                for c in 0..WOTS_LEN {
                    if digits[c] <= max_d {
                        ib[cnt] = wots[l][c]; cb[cnt] = t_wots_chain(l as u8, gi[l], c as u8, step); id[cnt] = c; cnt += 1;
                    }
                }
                if cnt > 0 {
                    core.compress_many_at_trunc16(&ib[..cnt], &cb[..cnt], &mut ob[..cnt]);
                    for k in 0..cnt { wots[l][id[k]] = ob[k]; }
                }
            }
        }

        // Pack exact 6,240 B wave-major wire (waves [20x7, 19, 16]: L2_hi finishes at w=7, L0/L1/L2_lo finish at w=8!)
        let mut out = [0u8; SIG_LEN_H15];
        out[0..32].copy_from_slice(&r);
        out[32..36].copy_from_slice(&ctr_f.to_le_bytes());
        for l in 0..3 { out[36 + 4 * l..40 + 4 * l].copy_from_slice(&ctr_w[l].to_le_bytes()); }
        for c in 0..4 { out[48 + 16 * c..64 + 16 * c].copy_from_slice(&ckpts[c]); }
        for m in 0..16 { out[112 + 16 * m..128 + 16 * m].copy_from_slice(&raw_leaves[m]); }
        for l in 0..3 { for c in 0..64 { out[368 + l * 1024 + c * 16..368 + l * 1024 + (c + 1) * 16].copy_from_slice(&wots[l][c]); } }
        let mut pos = 3440;
        let mut push = |n: &[u8; N]| { out[pos..pos + 16].copy_from_slice(n); pos += 16; };
        for w in 0..FORS_A {
            for m in 0..FORS_K { push(&f_sibs[w][m]); }
            if w < H_L0 { push(&sibs_l0[w]); }
            if w < H_L1 { push(&sibs_l1[w]); }
            if w < TOP_LOW_H { push(&sibs_l2[w]); }
            if w < TOP_HIGH_H { push(&sibs_l2[TOP_LOW_H + w]); }
        }
        assert_eq!(pos, SIG_LEN_H15);
        assert!(verify_0x60_h15(&self.vk_bytes, msg, &out));
        out
    }
}

pub fn verify_0x60_h15(vk: &[u8; 32], msg: &[u8], sig: &[u8; SIG_LEN_H15]) -> bool {
    let pk_seed: [u8; N] = vk[..16].try_into().unwrap();
    let root: [u8; N] = vk[16..].try_into().unwrap();
    let pub_key = expand_pub(&pk_seed);
    let pub_th = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();
    let k_v = *pub_th.compress_at(&root, t_k_v()).as_bytes();
    let kv_th = TreeHasher::new(Mode::Keyed(&k_v)).on_this_core();
    let k_1 = *kv_th.compress_at(&sig[0..32], t_k_1()).as_bytes();
    let mu = *TreeHasher::new(Mode::Keyed(&k_1)).on_this_core().hash(msg).as_bytes();
    let ctr_f = u32::from_le_bytes(sig[32..36].try_into().unwrap());
    let x0 = *kv_th.compress_at(&mu, t_h_subset(ctr_f)).as_bytes();
    let Some((j, fors_idx)) = parse_subset(&x0) else { return false; };
    let gi0 = j; let tree0 = gi0 >> H_L0; let leaf0 = (gi0 & 255) as usize;
    let gi1 = tree0; let tree1 = gi1 >> H_L1; let leaf1 = (gi1 & 255) as usize;
    let gi2 = tree1; let leaf2 = (gi2 & 32767) as usize;
    let gi = [gi0, gi1, gi2];

    let mut ctr_w = [0u32; 3];
    for l in 0..3 {
        ctr_w[l] = u32::from_le_bytes(sig[36 + 4 * l..40 + 4 * l].try_into().unwrap());
        if ctr_w[l] >= CTR_W_LIMIT { return false; }
    }
    let mut ckpts = [[0u8; N]; 4];
    for c in 0..4 { ckpts[c].copy_from_slice(&sig[48 + 16 * c..64 + 16 * c]); }

    let mut p1_in = [[0u8; N]; 19]; let mut p1_ctr = [0u64; 19]; let mut p1_out = [[0u8; N]; 19];
    for m in 0..16 {
        p1_in[m].copy_from_slice(&sig[112 + 16 * m..128 + 16 * m]);
        p1_ctr[m] = t_fors_leaf(j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
    }
    for l in 0..3 { p1_in[16 + l] = ckpts[l]; p1_ctr[16 + l] = t_h_wots(l as u8, gi[l], ctr_w[l]); }
    pub_th.compress_many_at_trunc16(&p1_in, &p1_ctr, &mut p1_out);

    let mut digits = [[0u8; WOTS_LEN]; 3];
    for l in 0..3 {
        let (d, s) = decode_digits(&p1_out[16 + l]);
        if s != WOTS_SIGMA { return false; }
        digits[l] = d;
    }

    let mut chains = [[0u8; N]; 192];
    for i in 0..192 { chains[i].copy_from_slice(&sig[368 + 16 * i..384 + 16 * i]); }
    let mut wi = [[0u8; N]; 64]; let mut wc = [0u64; 64]; let mut wd = [0usize; 64]; let mut wo = [[0u8; N]; 64];
    for step in 0..WOTS_STEPS {
        let min_d = 3 - step; let mut cnt = 0;
        for l in 0..3 {
            for c in 0..64 {
                if digits[l][c] >= min_d {
                    let f = l * 64 + c;
                    wi[cnt] = chains[f]; wc[cnt] = t_wots_chain(l as u8, gi[l], c as u8, step); wd[cnt] = f; cnt += 1;
                    if cnt == 64 {
                        pub_th.compress_many_at_trunc16(&wi, &wc, &mut wo);
                        for k in 0..64 { chains[wd[k]] = wo[k]; }
                        cnt = 0;
                    }
                }
            }
        }
        if cnt > 0 {
            pub_th.compress_many_at_trunc16(&wi[..cnt], &wc[..cnt], &mut wo[..cnt]);
            for k in 0..cnt { chains[wd[k]] = wo[k]; }
        }
    }

    let mut ob = [[0u8; 64]; 48]; let mut oc = [0u64; 48]; let mut om48 = [[0u8; N]; 48];
    for l in 0..3 {
        for q in 0..16 {
            let d = l * 16 + q; let s = l * 64 + q * 4;
            ob[d][0..16].copy_from_slice(&chains[s]); ob[d][16..32].copy_from_slice(&chains[s + 1]);
            ob[d][32..48].copy_from_slice(&chains[s + 2]); ob[d][48..64].copy_from_slice(&chains[s + 3]);
            oc[d] = t_wots_otk(l as u8, gi[l], 0, q as u8);
        }
    }
    pub_th.compress_many_at_trunc16(&ob, &oc, &mut om48);
    let mut om12 = [[0u8; N]; 12];
    for l in 0..3 {
        for q in 0..4 {
            let d = l * 4 + q; let s = l * 16 + q * 4;
            ob[d][0..16].copy_from_slice(&om48[s]); ob[d][16..32].copy_from_slice(&om48[s + 1]);
            ob[d][32..48].copy_from_slice(&om48[s + 2]); ob[d][48..64].copy_from_slice(&om48[s + 3]);
            oc[d] = t_wots_otk(l as u8, gi[l], 1, q as u8);
        }
    }
    pub_th.compress_many_at_trunc16(&ob[..12], &oc[..12], &mut om12);
    let mut htl = [[0u8; N]; 3];
    for l in 0..3 {
        let s = l * 4;
        ob[l][0..16].copy_from_slice(&om12[s]); ob[l][16..32].copy_from_slice(&om12[s + 1]);
        ob[l][32..48].copy_from_slice(&om12[s + 2]); ob[l][48..64].copy_from_slice(&om12[s + 3]);
        oc[l] = t_wots_otk(l as u8, gi[l], 2, 0);
    }
    pub_th.compress_many_at_trunc16(&ob[..3], &oc[..3], &mut htl);

    let mut cur_f = [[0u8; N]; 16]; cur_f.copy_from_slice(&p1_out[..16]);
    let mut cur_l0 = htl[0]; let mut cur_l1 = htl[1]; let mut cur_l2_lo = htl[2]; let mut cur_l2_hi = ckpts[3];
    let mut mi = [[0u8; 32]; 20]; let mut mc = [0u64; 20]; let mut mo = [[0u8; N]; 20];
    let mut sp = 3440usize;
    let ord = |dst: &mut [u8; 32], a: &[u8; N], b: &[u8], right: bool| {
        if !right { dst[..16].copy_from_slice(a); dst[16..].copy_from_slice(b); }
        else { dst[..16].copy_from_slice(b); dst[16..].copy_from_slice(a); }
    };
    for w in 0..FORS_A {
        let mut lane = 0; let hu = (w + 1) as u8;
        for m in 0..16 {
            let sib = &sig[sp..sp + 16]; sp += 16;
            let idx = usize::from(fors_idx[m]) >> w;
            ord(&mut mi[lane], &cur_f[m], sib, (idx & 1) != 0);
            mc[lane] = t_fors_node(j, hu, ((m << (8 - w)) + (idx >> 1)) as u16);
            lane += 1;
        }
        let l0_l = if w < H_L0 {
            let sib = &sig[sp..sp + 16]; sp += 16; let idx = leaf0 >> w;
            ord(&mut mi[lane], &cur_l0, sib, (idx & 1) != 0);
            mc[lane] = t_ht_node(0, tree0, hu, (idx >> 1) as u16); let a = lane; lane += 1; Some(a)
        } else { None };
        let l1_l = if w < H_L1 {
            let sib = &sig[sp..sp + 16]; sp += 16; let idx = leaf1 >> w;
            ord(&mut mi[lane], &cur_l1, sib, (idx & 1) != 0);
            mc[lane] = t_ht_node(1, tree1, hu, (idx >> 1) as u16); let a = lane; lane += 1; Some(a)
        } else { None };
        let l2_lo_l = if w < TOP_LOW_H {
            let sib = &sig[sp..sp + 16]; sp += 16; let idx = leaf2 >> w;
            ord(&mut mi[lane], &cur_l2_lo, sib, (idx & 1) != 0);
            mc[lane] = t_ht_node(2, 0, hu, (idx >> 1) as u16); let a = lane; lane += 1; Some(a)
        } else { None };
        let l2_hi_l = if w < TOP_HIGH_H {
            let sib = &sig[sp..sp + 16]; sp += 16; let hh = TOP_LOW_H + w; let idx = leaf2 >> hh;
            ord(&mut mi[lane], &cur_l2_hi, sib, (idx & 1) != 0);
            mc[lane] = t_ht_node(2, 0, (hh + 1) as u8, (idx >> 1) as u16); let a = lane; lane += 1; Some(a)
        } else { None };
        pub_th.compress_many_at_trunc16(&mi[..lane], &mc[..lane], &mut mo[..lane]);
        cur_f.copy_from_slice(&mo[..16]);
        if let Some(a) = l0_l { cur_l0 = mo[a]; }
        if let Some(a) = l1_l { cur_l1 = mo[a]; }
        if let Some(a) = l2_lo_l { cur_l2_lo = mo[a]; }
        if let Some(a) = l2_hi_l { cur_l2_hi = mo[a]; }
    }
    let val0 = fold_h_commit(&pub_th, j, &cur_f);
    let mut diff = 0u8;
    for i in 0..N {
        diff |= val0[i] ^ ckpts[0][i]; diff |= cur_l0[i] ^ ckpts[1][i];
        diff |= cur_l1[i] ^ ckpts[2][i]; diff |= cur_l2_lo[i] ^ ckpts[3][i]; diff |= cur_l2_hi[i] ^ root[i];
    }
    diff == 0
}
