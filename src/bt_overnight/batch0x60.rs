//! ZERO-SPEC-CHANGE single-core SIMD-interleaved batch verifier for `BLINCS-128` (`PID = 0x60`).
//!
//! Round 2 zero-copy L1/L2-hot edition:
//! - ZERO stack zero-initialization (`endpoints`, `cur_fors` live inside reusable `BatchScratch`)
//! - ZERO `otk0_in`/`otk1_in`/`otk2_in`/`hc0_in`/`hc1_in` copies (`as_flattened().as_chunks::<64>()`)
//! - Compact single-buffer flat bucketed WOTS chains (`3×` smaller working set!)
//! - Smart `Dispatch::Bulk` (`>= 64` lanes) vs `Dispatch::OnCore` (`< 64` lanes) avoiding SME2 mode switch on small waves!

use super::{
    DOM_FORS_LEAF, DOM_FORS_NODE, DOM_H_COMMIT, DOM_H_SUBSET, DOM_H_WOTS, DOM_HT_NODE, DOM_K_1, DOM_K_V, DOM_WOTS_CHAIN, DOM_WOTS_OTK, Dispatch, HashEngine, N,
    SALT_LEN, SIGNET_ID_LEN, WOTS_LEN, WOTS_SIGMA, WOTS_STEPS, ct_eq_nodes, decode_wots_digits, ensure_init, expand_pub_key, hash_message_slice,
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

const MAX_CHUNK: usize = 64;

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
        Self {
            j,
            tree: [tree0, tree1, 0],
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

/// Compact zero-copy scratch buffers for batch verification (`chunk <= 64`, ZERO copies into OTK/H_COMMIT!).
pub struct BatchScratch {
    p1_in: Vec<[u8; N]>,      // 64 * 19
    p1_ctr: Vec<u64>,
    p1_out: Vec<[u8; N]>,
    // Flat single-array partitioned WOTS chains (`[d=1 | d=2 | d=3]` — 3x smaller than 3 separate arrays!)
    w_in: Vec<[u8; N]>,       // 64 * 192
    w_ctr: Vec<u64>,
    w_dst: Vec<u32>,          // direct linear index into `endpoints` (`ai * 192 + l * 64 + c`)
    w_out: Vec<[u8; N]>,
    // Zero-copy WOTS endpoints: `active * 192` contiguous `[u8; N]` -> directly viewed as `&[[u8; 64]]` for OTK0!
    endpoints: Vec<[u8; N]>,  // 64 * 192
    otk_ctr: Vec<u64>,        // 64 * 48
    otk0_out: Vec<[u8; N]>,   // 64 * 48 -> directly viewed as `&[[u8; 64]]` for OTK1!
    otk1_out: Vec<[u8; N]>,   // 64 * 12 -> directly viewed as `&[[u8; 64]]` for OTK2!
    otk2_out: Vec<[u8; N]>,   // 64 * 3
    // Contiguous FORS roots: `active * 16` -> directly viewed as `&[[u8; 64]]` for H_COMMIT lvl0!
    cur_fors: Vec<[u8; N]>,   // 64 * 16
    m_in: Vec<[u8; 32]>,      // 64 * 20
    m_ctr: Vec<u64>,
    m_out: Vec<[u8; N]>,
    hc_ctr: Vec<u64>,         // 64 * 4
    hc0_out: Vec<[u8; N]>,    // 64 * 4 -> directly viewed as `&[[u8; 64]]` for H_COMMIT lvl1!
    hc1_out: Vec<[u8; N]>,    // 64
}

impl BatchScratch {
    pub fn new() -> Self {
        Self {
            p1_in: vec![[0u8; N]; MAX_CHUNK * 19],
            p1_ctr: vec![0u64; MAX_CHUNK * 19],
            p1_out: vec![[0u8; N]; MAX_CHUNK * 19],
            w_in: vec![[0u8; N]; MAX_CHUNK * 192],
            w_ctr: vec![0u64; MAX_CHUNK * 192],
            w_dst: vec![0u32; MAX_CHUNK * 192],
            w_out: vec![[0u8; N]; MAX_CHUNK * 192],
            endpoints: vec![[0u8; N]; MAX_CHUNK * 192],
            otk_ctr: vec![0u64; MAX_CHUNK * 48],
            otk0_out: vec![[0u8; N]; MAX_CHUNK * 48],
            otk1_out: vec![[0u8; N]; MAX_CHUNK * 12],
            otk2_out: vec![[0u8; N]; MAX_CHUNK * 3],
            cur_fors: vec![[0u8; N]; MAX_CHUNK * FORS_K],
            m_in: vec![[0u8; 32]; MAX_CHUNK * 20],
            m_ctr: vec![0u64; MAX_CHUNK * 20],
            m_out: vec![[0u8; N]; MAX_CHUNK * 20],
            hc_ctr: vec![0u64; MAX_CHUNK * 4],
            hc0_out: vec![[0u8; N]; MAX_CHUNK * 4],
            hc1_out: vec![[0u8; N]; MAX_CHUNK],
        }
    }
}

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
    let kv_on_core = HashEngine::new(k_v, Dispatch::OnCore);
    let kv_bulk = HashEngine::new(k_v, Dispatch::Bulk);
    let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);

    let mut offset = 0usize;
    while offset < total {
        let b = (total - offset).min(MAX_CHUNK);
        verify_chunk_same_key(
            &root,
            &kv_on_core,
            &kv_bulk,
            &pub_on_core,
            &pub_bulk,
            &messages[offset..offset + b],
            &sigs[offset..offset + b],
            scratch,
            &mut results[offset..offset + b],
        );
        offset += b;
    }
}

#[allow(clippy::too_many_arguments)]
fn verify_chunk_same_key(
    root: &[u8; N],
    kv_on_core: &HashEngine,
    kv_bulk: &HashEngine,
    pub_on_core: &HashEngine,
    pub_bulk: &HashEngine,
    messages: &[&[u8]],
    sigs: &[&[u8; IMPRINT_LEN]],
    sc: &mut BatchScratch,
    results: &mut [bool],
) {
    let b = sigs.len();
    assert!(b <= MAX_CHUNK);
    let kv_eng = if b >= 64 { kv_bulk } else { kv_on_core };

    // Phase 0a: Derive K_1 for all B salts in ONE SIMD call!
    let mut salts = [[0u8; SALT_LEN]; MAX_CHUNK];
    let k1_ctrs = [t_k_1_60(); MAX_CHUNK];
    let mut k1s = [[0u8; 32]; MAX_CHUNK];
    for i in 0..b {
        salts[i].copy_from_slice(&sigs[i][WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    }
    kv_eng.compress_many_32_full(&salts[..b], &k1_ctrs[..b], &mut k1s[..b]);

    // Phase 0b: Message digest mu_i = BLAKE3_keyed(K_1_i, msg_i)
    let mut mus = [[0u8; 32]; MAX_CHUNK];
    let mut sub_ctrs = [0u64; MAX_CHUNK];
    for i in 0..b {
        mus[i] = hash_message_slice(&k1s[i], messages[i]);
        let ctr_f = u32::from_le_bytes(sigs[i][WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
        sub_ctrs[i] = t_h_subset_60(ctr_f);
    }

    // Phase 0c: H_SUBSET for all B sigs in ONE SIMD call!
    let mut x0s = [[0u8; 32]; MAX_CHUNK];
    kv_eng.compress_many_32_full(&mus[..b], &sub_ctrs[..b], &mut x0s[..b]);

    let mut coords = [Coords60::from_j(0); MAX_CHUNK];
    let mut fors_idx = [[0u16; FORS_K]; MAX_CHUNK];
    let mut ckpts = [[[0u8; N]; CKPT_COUNT]; MAX_CHUNK];
    let mut ctr_w = [[0u32; HT_LAYERS]; MAX_CHUNK];

    let mut active_count = 0usize;
    let mut active_map = [0usize; MAX_CHUNK];
    for i in 0..b {
        let Some((j, fidx)) = parse_subset_60(&x0s[i]) else {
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

    // Phase 1: 19 * active_count lanes (16 FORS leaves + 3 H_WOTS) in ONE bulk call!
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

    // Decode WOTS digits & pack valid `cur_fors` contiguously into `sc.cur_fors`!
    let mut digits = [[[0u8; WOTS_LEN]; HT_LAYERS]; MAX_CHUNK];
    let mut next_active = 0usize;
    let mut next_map = [0usize; MAX_CHUNK];
    let mut d_cnt = [0usize; 4];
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
            results[i] = false;
            continue;
        }
        sc.cur_fors[next_active * FORS_K..(next_active + 1) * FORS_K].copy_from_slice(&sc.p1_out[base..base + FORS_K]);
        for l in 0..HT_LAYERS {
            for &d in &digits[i][l] {
                d_cnt[usize::from(d)] += 1;
            }
        }
        next_map[next_active] = i;
        next_active += 1;
    }
    if next_active == 0 {
        return;
    }
    let act = &next_map[..next_active];

    // Phase 2: Flat partitioned WOTS chains (`[d=1 | d=2 | d=3]`) writing straight into `sc.endpoints` (ZERO 96 KiB stack zero-init!)
    let off1 = 0usize;
    let off2 = d_cnt[1];
    let off3 = off2 + d_cnt[2];
    let mut cur_pos = [0usize, off1, off2, off3];

    for (ai, &i) in act.iter().enumerate() {
        let (wots_chunks, rem) = sigs[i][WIRE_WOTS_OFF..WIRE_MERKLE_OFF].as_chunks::<N>();
        debug_assert!(rem.is_empty());
        let co = coords[i];
        let ep_base = ai * 192;
        for l in 0..HT_LAYERS {
            let l_u8 = l as u8;
            let gi = co.gi[l];
            let l_off = l * WOTS_LEN;
            for (c, &d) in digits[i][l].iter().enumerate() {
                let g_idx = l_off + c;
                if d == 0 {
                    sc.endpoints[ep_base + g_idx] = wots_chunks[g_idx];
                } else {
                    let slot = cur_pos[usize::from(d)];
                    cur_pos[usize::from(d)] = slot + 1;
                    sc.w_in[slot] = wots_chunks[g_idx];
                    sc.w_ctr[slot] = t_wots_chain_60(l_u8, gi, c as u8, WOTS_STEPS - d);
                    sc.w_dst[slot] = (ep_base + g_idx) as u32;
                }
            }
        }
    }

    let ranges = [(off1, d_cnt[1], 1u32), (off2, d_cnt[2], 2u32), (off3, d_cnt[3], 3u32)];
    for &(start, len, steps) in &ranges {
        if len > 0 {
            pub_bulk.compress_chains_16(&sc.w_in[start..start + len], &sc.w_ctr[start..start + len], steps, &mut sc.w_out[..len]);
            for k in 0..len {
                sc.endpoints[sc.w_dst[start + k] as usize] = sc.w_out[k];
            }
        }
    }

    // Phase 3: ZERO-COPY 4-ary WOTS_OTK (`48*B -> 12*B -> 3*B`) directly from `sc.endpoints` -> `sc.otk0_out` -> `sc.otk1_out` -> `sc.otk2_out`!
    let n0 = next_active * 48;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            for q in 0..16 {
                sc.otk_ctr[ai * 48 + l * 16 + q] = t_wots_otk_60(l as u8, co.gi[l], 0, q as u8);
            }
        }
    }
    {
        let (blk0, r0) = sc.endpoints[..next_active * 192].as_flattened().as_chunks::<64>();
        debug_assert!(r0.is_empty());
        pub_bulk.compress_many_64(blk0, &sc.otk_ctr[..n0], &mut sc.otk0_out[..n0]);
    }

    let n1 = next_active * 12;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            for q in 0..4 {
                sc.otk_ctr[ai * 12 + l * 4 + q] = t_wots_otk_60(l as u8, co.gi[l], 1, q as u8);
            }
        }
    }
    {
        let (blk1, r1) = sc.otk0_out[..n0].as_flattened().as_chunks::<64>();
        debug_assert!(r1.is_empty());
        pub_bulk.compress_many_64(blk1, &sc.otk_ctr[..n1], &mut sc.otk1_out[..n1]);
    }

    let n2 = next_active * 3;
    for (ai, &i) in act.iter().enumerate() {
        let co = coords[i];
        for l in 0..HT_LAYERS {
            sc.otk_ctr[ai * 3 + l] = t_wots_otk_60(l as u8, co.gi[l], 2, 0);
        }
    }
    {
        let (blk2, r2) = sc.otk1_out[..n1].as_flattened().as_chunks::<64>();
        debug_assert!(r2.is_empty());
        let eng2 = if n2 >= 64 { pub_bulk } else { pub_on_core };
        eng2.compress_many_64(blk2, &sc.otk_ctr[..n2], &mut sc.otk2_out[..n2]);
    }

    let mut cur_ht = [[[0u8; N]; 4]; MAX_CHUNK];
    for (ai, &i) in act.iter().enumerate() {
        cur_ht[ai][0] = sc.otk2_out[ai * 3];
        cur_ht[ai][1] = sc.otk2_out[ai * 3 + 1];
        cur_ht[ai][2] = sc.otk2_out[ai * 3 + 2];
        cur_ht[ai][3] = ckpts[i][3];
    }

    // Phase 4: 9 lockstep wave-major Merkle waves across ALL active sigs!
    let mut sib_pos = WIRE_MERKLE_OFF;
    for (w, &w_lanes) in WAVE_LANES.iter().enumerate() {
        let h_u8 = (w + 1) as u8;
        let has_l0 = w < H_L0;
        let has_l1 = w < H_L1;
        let has_l2_lo = w < TOP_LOW_H;
        let has_l2_hi = w < TOP_HIGH_H;
        let mut lane = 0usize;

        for (ai, &i) in act.iter().enumerate() {
            let sig = sigs[i];
            let co = coords[i];
            let f_base = ai * FORS_K;
            let mut p = sib_pos;
            for m in 0..FORS_K {
                let sib = &sig[p..p + N];
                p += N;
                let node_idx = usize::from(fors_idx[i][m]) >> w;
                if (node_idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&sc.cur_fors[f_base + m]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&sc.cur_fors[f_base + m]);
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
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[ai][0]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[ai][0]);
                }
                sc.m_ctr[lane] = t_ht_node_60(0, co.tree[0], h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l1 {
                let sib = &sig[p..p + N];
                p += N;
                let idx = usize::from(co.leaf[1]) >> w;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[ai][1]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[ai][1]);
                }
                sc.m_ctr[lane] = t_ht_node_60(1, co.tree[1], h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l2_lo {
                let sib = &sig[p..p + N];
                p += N;
                let idx = usize::from(co.leaf[2]) >> w;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[ai][2]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[ai][2]);
                }
                sc.m_ctr[lane] = t_ht_node_60(2, 0, h_u8, (idx >> 1) as u16);
                lane += 1;
            }
            if has_l2_hi {
                let sib = &sig[p..p + N];
                let hi_h = TOP_LOW_H + w;
                let idx = usize::from(co.leaf[2]) >> hi_h;
                if (idx & 1) == 0 {
                    sc.m_in[lane][..N].copy_from_slice(&cur_ht[ai][3]);
                    sc.m_in[lane][N..].copy_from_slice(sib);
                } else {
                    sc.m_in[lane][..N].copy_from_slice(sib);
                    sc.m_in[lane][N..].copy_from_slice(&cur_ht[ai][3]);
                }
                sc.m_ctr[lane] = t_ht_node_60(2, 0, (hi_h + 1) as u8, (idx >> 1) as u16);
                lane += 1;
            }
        }
        debug_assert_eq!(lane, next_active * w_lanes);
        pub_bulk.compress_many_32(&sc.m_in[..lane], &sc.m_ctr[..lane], &mut sc.m_out[..lane]);

        let mut out_idx = 0usize;
        for ai in 0..next_active {
            sc.cur_fors[ai * FORS_K..(ai + 1) * FORS_K].copy_from_slice(&sc.m_out[out_idx..out_idx + FORS_K]);
            out_idx += FORS_K;
            if has_l0 {
                cur_ht[ai][0] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l1 {
                cur_ht[ai][1] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l2_lo {
                cur_ht[ai][2] = sc.m_out[out_idx];
                out_idx += 1;
            }
            if has_l2_hi {
                cur_ht[ai][3] = sc.m_out[out_idx];
                out_idx += 1;
            }
        }
        sib_pos += w_lanes * N;
    }
    debug_assert_eq!(sib_pos, IMPRINT_LEN);

    // Phase 5: ZERO-COPY 4-ary H_COMMIT (`4*B -> B`) directly from `sc.cur_fors` -> `sc.hc0_out` -> `sc.hc1_out`!
    let hc0_n = next_active * 4;
    for (ai, &i) in act.iter().enumerate() {
        let j = coords[i].j;
        for q in 0..4 {
            sc.hc_ctr[ai * 4 + q] = t_h_commit_60(j, 0, q as u8);
        }
    }
    {
        let (blk0, r0) = sc.cur_fors[..next_active * FORS_K].as_flattened().as_chunks::<64>();
        debug_assert!(r0.is_empty());
        let eng0 = if hc0_n >= 64 { pub_bulk } else { pub_on_core };
        eng0.compress_many_64(blk0, &sc.hc_ctr[..hc0_n], &mut sc.hc0_out[..hc0_n]);
    }
    for (ai, &i) in act.iter().enumerate() {
        sc.hc_ctr[ai] = t_h_commit_60(coords[i].j, 1, 0);
    }
    {
        let (blk1, r1) = sc.hc0_out[..hc0_n].as_flattened().as_chunks::<64>();
        debug_assert!(r1.is_empty());
        let eng1 = if next_active >= 64 { pub_bulk } else { pub_on_core };
        eng1.compress_many_64(blk1, &sc.hc_ctr[..next_active], &mut sc.hc1_out[..next_active]);
    }

    // Phase 6: Constant-time 5-way checkpoint + root comparison per signature!
    for (ai, &i) in act.iter().enumerate() {
        results[i] = ct_eq_nodes(
            &[sc.hc1_out[ai], cur_ht[ai][0], cur_ht[ai][1], cur_ht[ai][2], cur_ht[ai][3]],
            &[ckpts[i][0], ckpts[i][1], ckpts[i][2], ckpts[i][3], *root],
        );
    }
}
