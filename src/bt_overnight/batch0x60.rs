//! ZERO-SPEC-CHANGE single-core SIMD-interleaved batch verifier for `BLINCS-128` (`PID = 0x60`).
//!
//! Verifies `N` wire signatures (`6,240 B` each, bit-exact with upstream `blincs::Signet::imprint`)
//! under a 32-byte `SignetId` in chunks of `32` signatures on `Dispatch::Bulk` (`x32` AVX-512,
//! `x16` Apple SME2, `x8` AVX2, `x4` NEON), filling 100% of SIMD lanes across every phase!

use super::{
    DOM_FORS_LEAF, DOM_FORS_NODE, DOM_H_COMMIT, DOM_H_SUBSET, DOM_H_WOTS, DOM_HT_NODE, DOM_K_1, DOM_K_V, DOM_WOTS_CHAIN, DOM_WOTS_OTK, Dispatch, HashEngine, N,
    SALT_LEN, SIGNET_ID_LEN, WOTS_LAYER_LEN, WOTS_LEN, WOTS_SIGMA, WOTS_STEPS, ct_eq_nodes, decode_wots_digits, ensure_init, expand_pub_key, hash_message_slice,
};
use blincs::IMPRINT_LEN;

const PID_0X60: u8 = 0x60;
const PID_SH: u64 = (PID_0X60 as u64) << 46;
const HT_LAYERS: usize = 3;
const H_L0: usize = 7;
const H_L1: usize = 8;
const H_L2: usize = 16;
const TOP_LOW_H: usize = 8;
const TOP_HIGH_H: usize = 8;
const HYPER_MASK: u32 = (1u32 << 31) - 1;
const CTR_W_LIMIT_0X60: u32 = 1u32 << 21;

const FORS_K: usize = 16;
const FORS_A: usize = 9;
const FORS_T: usize = 1 << FORS_A;
const FORS_MASK: u16 = (1u16 << FORS_A) - 1;
const GRIND_F_MASK: u16 = (1u16 << 14) - 1;
const CKPT_COUNT: usize = 4;

const WIRE_SALT_OFF: usize = 0;
const WIRE_CTR_F_OFF: usize = 32;
const WIRE_CTR_W_OFF: usize = 36;
const WIRE_CKPTS_OFF: usize = 48;
const WIRE_FORS_LEAVES_OFF: usize = 112;
const WIRE_WOTS_OFF: usize = 368;
const WIRE_MERKLE_OFF: usize = 3440;
const WAVE_LANES: [usize; FORS_A] = [20, 20, 20, 20, 20, 20, 20, 19, 16];

// Exact 0x60 counter tweaks (bit-exact with servil-software-factory/blincs@bfad6aa3).
#[inline]
const fn t_k_v_60() -> u64 {
    (DOM_K_V << 54) | PID_SH
}
#[inline]
const fn t_k_1_60() -> u64 {
    (DOM_K_1 << 54) | PID_SH
}
#[inline]
const fn t_h_subset_60(ctr_f: u32) -> u64 {
    (DOM_H_SUBSET << 54) | PID_SH | (ctr_f as u64)
}
#[inline]
const fn t_fors_leaf_60(j: u32, leaf: u16) -> u64 {
    (DOM_FORS_LEAF << 54) | ((j as u64) << 13) | (leaf as u64)
}
#[inline]
const fn t_fors_node_60(j: u32, h: u8, u: u16) -> u64 {
    (DOM_FORS_NODE << 54) | ((j as u64) << 16) | ((h as u64) << 12) | (u as u64)
}
#[inline]
const fn t_h_commit_60(j: u32, lvl: u8, q: u8) -> u64 {
    (DOM_H_COMMIT << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64)
}
#[inline]
const fn t_wots_chain_60(layer: u8, gi: u32, c: u8, step: u8) -> u64 {
    (DOM_WOTS_CHAIN << 54) | ((layer as u64) << 39) | ((gi as u64) << 8) | ((c as u64) << 2) | (step as u64)
}
#[inline]
const fn t_wots_otk_60(layer: u8, gi: u32, lvl: u8, q: u8) -> u64 {
    (DOM_WOTS_OTK << 54) | ((layer as u64) << 37) | ((gi as u64) << 6) | ((lvl as u64) << 4) | (q as u64)
}
#[inline]
const fn t_ht_node_60(layer: u8, tree: u32, h: u8, u: u16) -> u64 {
    (DOM_HT_NODE << 54) | ((layer as u64) << 44) | ((tree as u64) << 20) | ((h as u64) << 15) | (u as u64)
}
#[inline]
const fn t_h_wots_60(layer: u8, gi: u32, ctr_w: u32) -> u64 {
    (DOM_H_WOTS << 54) | ((layer as u64) << 52) | ((gi as u64) << 21) | (ctr_w as u64)
}

#[derive(Clone, Copy)]
struct Coords60 {
    j: u32,
    tree: [u32; HT_LAYERS],
    leaf: [u16; HT_LAYERS],
    gi: [u32; HT_LAYERS],
}

impl Coords60 {
    #[inline]
    fn from_j(j: u32) -> Self {
        let leaf0 = (j & ((1 << H_L0) - 1)) as u16;
        let tree0 = j >> H_L0;
        let leaf1 = (tree0 & ((1 << H_L1) - 1)) as u16;
        let tree1 = tree0 >> H_L1;
        let leaf2 = (tree1 & ((1 << H_L2) - 1)) as u16;
        let tree2 = 0u32;
        Self {
            j,
            tree: [tree0, tree1, tree2],
            leaf: [leaf0, leaf1, leaf2],
            gi: [j, tree0, tree1],
        }
    }
}

#[inline]
fn parse_subset_60(x0: &[u8; 32]) -> Option<(u32, [u16; FORS_K])> {
    let gf = u16::from_le_bytes([x0[4], x0[5]]) & GRIND_F_MASK;
    if gf != 0 {
        return None;
    }
    let j = u32::from_le_bytes([x0[0], x0[1], x0[2], x0[3]]) & HYPER_MASK;
    let mut fors_idx = [0u16; FORS_K];
    for (m, slot) in fors_idx.iter_mut().enumerate() {
        let bit = m * 9;
        let byte = 8 + (bit >> 3);
        let shift = bit & 7;
        *slot = (u16::from_le_bytes([x0[byte], x0[byte + 1]]) >> shift) & FORS_MASK;
    }
    Some((j, fors_idx))
}

/// Reusable scratch buffers for zero-allocation batch verification of up to `CHUNK = 32` `0x60` sigs.
pub struct BatchScratch {
    p1_in: Vec<[u8; N]>,       // 32 * 19 = 608
    p1_ctr: Vec<u64>,          // 608
    p1_out: Vec<[u8; N]>,      // 608
    w_in: [Vec<[u8; N]>; 3],   // up to 32 * 192 = 6,144 each
    w_ctr: [Vec<u64>; 3],
    w_pos: [Vec<(u8, u8, u8)>; 3],
    w_out: Vec<[u8; N]>,       // 6,144
    otk0_in: Vec<[u8; 64]>,    // 32 * 48 = 1,536
    otk0_ctr: Vec<u64>,
    otk0_out: Vec<[u8; N]>,
    otk1_in: Vec<[u8; 64]>,    // 32 * 12 = 384
    otk1_ctr: Vec<u64>,
    otk1_out: Vec<[u8; N]>,
    otk2_in: Vec<[u8; 64]>,    // 32 * 3 = 96
    otk2_ctr: Vec<u64>,
    otk2_out: Vec<[u8; N]>,
    m_in: Vec<[u8; 32]>,       // 32 * 20 = 640
    m_ctr: Vec<u64>,
    m_out: Vec<[u8; N]>,
    hc0_in: Vec<[u8; 64]>,     // 32 * 4 = 128
    hc0_ctr: Vec<u64>,
    hc0_out: Vec<[u8; N]>,
    hc1_in: Vec<[u8; 64]>,     // 32
    hc1_ctr: Vec<u64>,
    hc1_out: Vec<[u8; N]>,
}

const MAX_CHUNK: usize = 32;

impl BatchScratch {
    pub fn new() -> Self {
        Self {
            p1_in: vec![[0u8; N]; MAX_CHUNK * 19],
            p1_ctr: vec![0u64; MAX_CHUNK * 19],
            p1_out: vec![[0u8; N]; MAX_CHUNK * 19],
            w_in: [vec![[0u8; N]; MAX_CHUNK * 192], vec![[0u8; N]; MAX_CHUNK * 192], vec![[0u8; N]; MAX_CHUNK * 192]],
            w_ctr: [vec![0u64; MAX_CHUNK * 192], vec![0u64; MAX_CHUNK * 192], vec![0u64; MAX_CHUNK * 192]],
            w_pos: [vec![(0, 0, 0); MAX_CHUNK * 192], vec![(0, 0, 0); MAX_CHUNK * 192], vec![(0, 0, 0); MAX_CHUNK * 192]],
            w_out: vec![[0u8; N]; MAX_CHUNK * 192],
            otk0_in: vec![[0u8; 64]; MAX_CHUNK * 48],
            otk0_ctr: vec![0u64; MAX_CHUNK * 48],
            otk0_out: vec![[0u8; N]; MAX_CHUNK * 48],
            otk1_in: vec![[0u8; 64]; MAX_CHUNK * 12],
            otk1_ctr: vec![0u64; MAX_CHUNK * 12],
            otk1_out: vec![[0u8; N]; MAX_CHUNK * 12],
            otk2_in: vec![[0u8; 64]; MAX_CHUNK * 3],
            otk2_ctr: vec![0u64; MAX_CHUNK * 3],
            otk2_out: vec![[0u8; N]; MAX_CHUNK * 3],
            m_in: vec![[0u8; 32]; MAX_CHUNK * 20],
            m_ctr: vec![0u64; MAX_CHUNK * 20],
            m_out: vec![[0u8; N]; MAX_CHUNK * 20],
            hc0_in: vec![[0u8; 64]; MAX_CHUNK * 4],
            hc0_ctr: vec![0u64; MAX_CHUNK * 4],
            hc0_out: vec![[0u8; N]; MAX_CHUNK * 4],
            hc1_in: vec![[0u8; 64]; MAX_CHUNK],
            hc1_ctr: vec![0u64; MAX_CHUNK],
            hc1_out: vec![[0u8; N]; MAX_CHUNK],
        }
    }
}

/// Verify a batch of `0x60` signatures under the same raw 32-byte `pk_bytes` (`pk_seed || root`).
/// Writes per-signature validity into `results` (`results.len() == sigs.len() == messages.len()`).
/// Starts from raw `pk_bytes` (deriving `K_V` inside the call, matching single-verify's contract!).
pub fn verify_batch_same_key(
    pk_bytes: &[u8; SIGNET_ID_LEN],
    messages: &[&[u8]],
    sigs: &[&[u8; IMPRINT_LEN]],
    scratch: &mut BatchScratch,
    results: &mut [bool],
) {
    ensure_init();
    let total = sigs.len();
    assert_eq!(messages.len(), total);
    assert_eq!(results.len(), total);
    if total == 0 {
        return;
    }

    let mut pk_seed = [0u8; N];
    let mut root = [0u8; N];
    pk_seed.copy_from_slice(&pk_bytes[..N]);
    root.copy_from_slice(&pk_bytes[N..]);
    let pub_key = expand_pub_key(&pk_seed, PID_0X60);
    let pub_on_core = HashEngine::new(pub_key, Dispatch::OnCore);
    let k_v = pub_on_core.compress_at(&root, t_k_v_60());
    let kv_bulk = HashEngine::new(k_v, Dispatch::Bulk);
    let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);

    let mut offset = 0usize;
    while offset < total {
        let b = (total - offset).min(MAX_CHUNK);
        verify_chunk_same_key(
            &root,
            &kv_bulk,
            &pub_bulk,
            &messages[offset..offset + b],
            &sigs[offset..offset + b],
            scratch,
            &mut results[offset..offset + b],
        );
        offset += b;
    }
}

fn verify_chunk_same_key(
    root: &[u8; N],
    kv_bulk: &HashEngine,
    pub_bulk: &HashEngine,
    messages: &[&[u8]],
    sigs: &[&[u8; IMPRINT_LEN]],
    sc: &mut BatchScratch,
    results: &mut [bool],
) {
    let b = sigs.len();
    assert!(b <= MAX_CHUNK);

    // Phase 0a: Derive K_1 for all B salts in ONE bulk SIMD call!
    let mut salts = [[0u8; SALT_LEN]; MAX_CHUNK];
    let mut k1_ctrs = [t_k_1_60(); MAX_CHUNK];
    let mut k1s = [[0u8; 32]; MAX_CHUNK];
    for i in 0..b {
        salts[i].copy_from_slice(&sigs[i][WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
        k1_ctrs[i] = t_k_1_60();
    }
    kv_bulk.compress_many_32_full(&salts[..b], &k1_ctrs[..b], &mut k1s[..b]);

    // Phase 0b: Message digest mu_i = BLAKE3_keyed(K_1_i, msg_i) for each sig i.
    let mut mus = [[0u8; 32]; MAX_CHUNK];
    let mut sub_ctrs = [0u64; MAX_CHUNK];
    for i in 0..b {
        mus[i] = hash_message_slice(&k1s[i], messages[i]);
        let ctr_f = u32::from_le_bytes(sigs[i][WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
        sub_ctrs[i] = t_h_subset_60(ctr_f);
    }

    // Phase 0c: H_SUBSET for all B sigs in ONE bulk SIMD call!
    let mut x0s = [[0u8; 32]; MAX_CHUNK];
    kv_bulk.compress_many_32_full(&mus[..b], &sub_ctrs[..b], &mut x0s[..b]);

    let mut alive = [true; MAX_CHUNK];
    let mut coords = [Coords60::from_j(0); MAX_CHUNK];
    let mut fors_idx = [[0u16; FORS_K]; MAX_CHUNK];
    let mut ckpts = [[[0u8; N]; CKPT_COUNT]; MAX_CHUNK];
    let mut ctr_w = [[0u32; HT_LAYERS]; MAX_CHUNK];

    let mut active_count = 0usize;
    let mut active_map = [0usize; MAX_CHUNK];
    for i in 0..b {
        let Some((j, fidx)) = parse_subset_60(&x0s[i]) else {
            alive[i] = false;
            results[i] = false;
            continue;
        };
        let mut cw_ok = true;
        for l in 0..HT_LAYERS {
            let off = WIRE_CTR_W_OFF + l * 4;
            let cw = u32::from_le_bytes(sigs[i][off..off + 4].try_into().unwrap());
            if cw >= CTR_W_LIMIT_0X60 {
                cw_ok = false;
            }
            ctr_w[i][l] = cw;
        }
        if !cw_ok {
            alive[i] = false;
            results[i] = false;
            continue;
        }
        coords[i] = Coords60::from_j(j);
        fors_idx[i] = fidx;
        for c in 0..CKPT_COUNT {
            let off = WIRE_CKPTS_OFF + c * N;
            ckpts[i][c].copy_from_slice(&sigs[i][off..off + N]);
        }
        active_map[active_count] = i;
        active_count += 1;
    }
    if active_count == 0 {
        return;
    }

    // Phase 1: 19 * active_count lanes (16 FORS leaves + 3 H_WOTS) in ONE HUGE bulk call!
    let p1_n = active_count * 19;
    for (ai, &i) in active_map[..active_count].iter().enumerate() {
        let base = ai * 19;
        let sig = sigs[i];
        let co = coords[i];
        for m in 0..FORS_K {
            let off = WIRE_FORS_LEAVES_OFF + m * N;
            sc.p1_in[base + m].copy_from_slice(&sig[off..off + N]);
            let leaf = (m * FORS_T + usize::from(fors_idx[i][m])) as u16;
            sc.p1_ctr[base + m] = t_fors_leaf_60(co.j, leaf);
        }
        for l in 0..HT_LAYERS {
            sc.p1_in[base + FORS_K + l] = ckpts[i][l];
            sc.p1_ctr[base + FORS_K + l] = t_h_wots_60(l as u8, co.gi[l], ctr_w[i][l]);
        }
    }
    pub_bulk.compress_many_16(&sc.p1_in[..p1_n], &sc.p1_ctr[..p1_n], &mut sc.p1_out[..p1_n]);

    // Decode WOTS digits & filter any sig whose digit sum != 68
    let mut digits = [[[0u8; WOTS_LEN]; HT_LAYERS]; MAX_CHUNK];
    let mut cur_fors = [[[0u8; N]; FORS_K]; MAX_CHUNK];
    let mut next_active = 0usize;
    let mut next_map = [0usize; MAX_CHUNK];
    for (ai, &i) in active_map[..active_count].iter().enumerate() {
        let base = ai * 19;
        let mut ok = true;
        for l in 0..HT_LAYERS {
            let (d, sum) = decode_wots_digits(&sc.p1_out[base + FORS_K + l]);
            if sum != WOTS_SIGMA {
                ok = false;
            }
            digits[i][l] = d;
        }
        if !ok {
            alive[i] = false;
            results[i] = false;
            continue;
        }
        cur_fors[i].copy_from_slice(&sc.p1_out[base..base + FORS_K]);
        next_map[next_active] = i;
        next_active += 1;
    }
    if next_active == 0 {
        return;
    }
    let act = &next_map[..next_active];

    // Phase 2: ALL WOTS chains across ALL active sigs bucketed into 3 MASSIVE bulk calls!
    let mut endpoints = [[[[0u8; N]; WOTS_LEN]; HT_LAYERS]; MAX_CHUNK];
    let mut w_len = [0usize; 3];
    for &i in act {
        let sig = sigs[i];
        let co = coords[i];
        for l in 0..HT_LAYERS {
            let base_off = WIRE_WOTS_OFF + l * WOTS_LAYER_LEN;
            for c in 0..WOTS_LEN {
                let mut elem = [0u8; N];
                let off = base_off + c * N;
                elem.copy_from_slice(&sig[off..off + N]);
                let d = digits[i][l][c];
                if d == 0 {
                    endpoints[i][l][c] = elem;
                } else {
                    let b_idx = usize::from(d - 1);
                    let pos = w_len[b_idx];
                    sc.w_in[b_idx][pos] = elem;
                    sc.w_ctr[b_idx][pos] = t_wots_chain_60(l as u8, co.gi[l], c as u8, WOTS_STEPS - d);
                    sc.w_pos[b_idx][pos] = (i as u8, l as u8, c as u8);
                    w_len[b_idx] = pos + 1;
                }
            }
        }
    }
    for b_idx in 0..3 {
        let n = w_len[b_idx];
        if n > 0 {
            pub_bulk.compress_chains_16(&sc.w_in[b_idx][..n], &sc.w_ctr[b_idx][..n], (b_idx + 1) as u32, &mut sc.w_out[..n]);
            for k in 0..n {
                let (i, l, c) = sc.w_pos[b_idx][k];
                endpoints[usize::from(i)][usize::from(l)][usize::from(c)] = sc.w_out[k];
            }
        }
    }

    // Phase 3: 4-ary WOTS_OTK across ALL active sigs (48*B -> 12*B -> 3*B) in 3 bulk calls!
    let n0 = next_active * 48;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            for q in 0..16 {
                let slot = ai * 48 + l * 16 + q;
                for k in 0..4 {
                    sc.otk0_in[slot][k * N..(k + 1) * N].copy_from_slice(&endpoints[i][l][4 * q + k]);
                }
                sc.otk0_ctr[slot] = t_wots_otk_60(l as u8, co.gi[l], 0, q as u8);
            }
        }
    }
    pub_bulk.compress_many_64(&sc.otk0_in[..n0], &sc.otk0_ctr[..n0], &mut sc.otk0_out[..n0]);

    let n1 = next_active * 12;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            for q in 0..4 {
                let slot = ai * 12 + l * 4 + q;
                let src = ai * 48 + l * 16 + 4 * q;
                for k in 0..4 {
                    sc.otk1_in[slot][k * N..(k + 1) * N].copy_from_slice(&sc.otk0_out[src + k]);
                }
                sc.otk1_ctr[slot] = t_wots_otk_60(l as u8, co.gi[l], 1, q as u8);
            }
        }
    }
    pub_bulk.compress_many_64(&sc.otk1_in[..n1], &sc.otk1_ctr[..n1], &mut sc.otk1_out[..n1]);

    let n2 = next_active * 3;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            let slot = ai * 3 + l;
            let src = ai * 12 + l * 4;
            for k in 0..4 {
                sc.otk2_in[slot][k * N..(k + 1) * N].copy_from_slice(&sc.otk1_out[src + k]);
            }
            sc.otk2_ctr[slot] = t_wots_otk_60(l as u8, co.gi[l], 2, 0);
        }
    }
    pub_bulk.compress_many_64(&sc.otk2_in[..n2], &sc.otk2_ctr[..n2], &mut sc.otk2_out[..n2]);

    let mut cur_ht = [[[0u8; N]; 4]; MAX_CHUNK]; // [l0, l1, l2_lo, l2_hi]
    for (ai, &i) in act.iter().enumerate() {
        cur_ht[i][0] = sc.otk2_out[ai * 3];
        cur_ht[i][1] = sc.otk2_out[ai * 3 + 1];
        cur_ht[i][2] = sc.otk2_out[ai * 3 + 2];
        cur_ht[i][3] = ckpts[i][3];
    }

    // Phase 4: 9 lockstep wave-major Merkle waves across ALL active sigs (up to 640 lanes/wave!!).
    let mut sib_pos = WIRE_MERKLE_OFF;
    for (w, &w_lanes) in WAVE_LANES.iter().enumerate() {
        let h_u8 = (w + 1) as u8;
        let has_l0 = w < H_L0;
        let has_l1 = w < H_L1;
        let has_l2_lo = w < TOP_LOW_H;
        let has_l2_hi = w < TOP_HIGH_H;
        let mut lane = 0usize;

        for &i in act {
            let sig = sigs[i];
            let co = coords[i];
            let mut p = sib_pos;
            for m in 0..FORS_K {
                let sib = &sig[p..p + N];
                p += N;
                let node_idx = usize::from(fors_idx[i][m]) >> w;
                if (node_idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_fors[i][m]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_fors[i][m]);
                }
                let u_global = (m << (FORS_A - 1 - w)) + (node_idx >> 1);
                sc.m_ctr[lane] = t_fors_node_60(co.j, h_u8, u_global as u16);
                lane += 1;
            }
            if has_l0 {
                let sib = &sig[p..p + N];
                p += N;
                let idx = usize::from(co.leaf[0]) >> w;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[i][0]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[i][0]);
                }
                sc.m_ctr[lane] = t_ht_node_60(0, co.tree[0], h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l1 {
                let sib = &sig[p..p + N];
                p += N;
                let idx = usize::from(co.leaf[1]) >> w;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[i][1]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[i][1]);
                }
                sc.m_ctr[lane] = t_ht_node_60(1, co.tree[1], h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l2_lo {
                let sib = &sig[p..p + N];
                p += N;
                let idx = usize::from(co.leaf[2]) >> w;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[i][2]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[i][2]);
                }
                sc.m_ctr[lane] = t_ht_node_60(2, 0, h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l2_hi {
                let sib = &sig[p..p + N];
                let hi_h = TOP_LOW_H + w;
                let idx = usize::from(co.leaf[2]) >> hi_h;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[i][3]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[i][3]);
                }
                sc.m_ctr[lane] = t_ht_node_60(2, 0, (hi_h + 1) as u8, (idx >> 1) as u16);
                lane += 1;
            }
        }
        assert_eq!(lane, next_active * w_lanes);
        pub_bulk.compress_many_32(&sc.m_in[..lane], &sc.m_ctr[..lane], &mut sc.m_out[..lane]);

        let mut out_idx = 0usize;
        for &i in act {
            cur_fors[i].copy_from_slice(&sc.m_out[out_idx..out_idx + FORS_K]);
            out_idx += FORS_K;
            if has_l0 {
                cur_ht[i][0] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l1 {
                cur_ht[i][1] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l2_lo {
                cur_ht[i][2] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l2_hi {
                cur_ht[i][3] = sc.m_out[out_idx];
                out_idx += 1;
            }
        }
        sib_pos += w_lanes * N;
    }
    assert_eq!(sib_pos, IMPRINT_LEN);

    // Phase 5: 4-ary H_COMMIT across ALL active sigs (4*B -> B) in 2 bulk calls!
    let hc0_n = next_active * 4;
    for (ai, &i) in act.iter().enumerate() {
        let j = coords[i].j;
        for q in 0..4 {
            let slot = ai * 4 + q;
            for k in 0..4 {
                sc.hc0_in[slot][k * N..(k + 1) * N].copy_from_slice(&cur_fors[i][4 * q + k]);
            }
            sc.hc0_ctr[slot] = t_h_commit_60(j, 0, q as u8);
        }
    }
    pub_bulk.compress_many_64(&sc.hc0_in[..hc0_n], &sc.hc0_ctr[..hc0_n], &mut sc.hc0_out[..hc0_n]);

    for (ai, &i) in act.iter().enumerate() {
        let j = coords[i].j;
        for k in 0..4 {
            sc.hc1_in[ai][k * N..(k + 1) * N].copy_from_slice(&sc.hc0_out[ai * 4 + k]);
        }
        sc.hc1_ctr[ai] = t_h_commit_60(j, 1, 0);
    }
    pub_bulk.compress_many_64(&sc.hc1_in[..next_active], &sc.hc1_ctr[..next_active], &mut sc.hc1_out[..next_active]);

    // Phase 6: Constant-time 5-way checkpoint + root comparison per signature!
    for (ai, &i) in act.iter().enumerate() {
        let computed_val0 = sc.hc1_out[ai];
        results[i] = alive[i]
            && ct_eq_nodes(
                &[computed_val0, cur_ht[i][0], cur_ht[i][1], cur_ht[i][2], cur_ht[i][3]],
                &[ckpts[i][0], ckpts[i][1], ckpts[i][2], ckpts[i][3], *root],
            );
    }
}
