//! Near-optimal Option-4 BLINCS-0x67[BLAKE3] implementation:
//!   - t = 0, literal unmodified blake3::keyed_hash, data || addr_8 order
//!   - 64 B VK = P (32 B) || root32 (32 B), zero 0x1, strictly CR-free
//!   - PRF (8 B -> 32 B = 2 secrets), C_1 (24 B -> 16 B), binary C_2 (40 B -> 16 B) everywhere
//!   - Disjoint-key 14-round 0x2 H_MSG: K_vk (56 B) -> K_msg (40 B) -> h_1 (<=64 B) -> digest = B3(K_vk, h_1 || addr_H2)
//!   - Little-endian addr_8 (step in addr_lo[0..2], fast index in addr_lo, domain + PID in addr_hi)
//!   - Wave-major 16-byte-aligned wire format, minimal layer-boundary checkpoints (48 B on 0x67-F -> 5,488 B)
//!   - Uniform chain length (w - 1) on all WOTS+ chains (zero special-case chain 42)
//!   - Default-on internal Sign self-verify (fault-grafting defense included in Sign timing)
//!   - Bucketed in-register C_1 + static Unified C_2 Super-Scheduler Verify (+ single-smstart Apple SME2 session)

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

pub mod opt4_simd;

use opt4_simd::{
    b3_keyed_any, b3_keyed_le64, c1_batch, c1_chain, c1_scalar, c2_batch, c2_root32_scalar,
    c2_scalar, prf8_batch, simd_width,
};
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
use opt4_simd::c1_chain_scalar;
use std::sync::OnceLock;

pub const VK_BYTES: usize = 64;

/// Isolated Option-4 little-endian addr_8 encoder (domain in bits 60..63, PID in bits 52..59,
/// fast step/lane index in addr_lo bits 0..31). Swappable in one place when final spec freezes.
pub mod addr {
    pub const DOM_R_DERIVE: u64 = 0x0;
    pub const DOM_K_VK: u64 = 0x1;
    pub const DOM_H_MSG2: u64 = 0x2;
    pub const DOM_K_MSG: u64 = 0x3;
    pub const DOM_FORS_PRF: u64 = 0x4;
    pub const DOM_FORS_LEAF: u64 = 0x5;
    pub const DOM_FORS_NODE: u64 = 0x6;
    pub const DOM_FORS_ROOT: u64 = 0x7;
    pub const DOM_WOTS_PRF: u64 = 0x8;
    pub const DOM_WOTS_CHAIN: u64 = 0x9;
    pub const DOM_WOTS_OTK: u64 = 0xA;
    pub const DOM_HT_NODE: u64 = 0xB;

    #[inline(always)]
    const fn hdr(dom: u64, pid: u8) -> u64 {
        (dom << 60) | ((pid as u64) << 52)
    }

    #[inline(always)]
    pub const fn k_vk(pid: u8) -> u64 {
        hdr(DOM_K_VK, pid)
    }
    #[inline(always)]
    pub const fn k_msg(pid: u8) -> u64 {
        hdr(DOM_K_MSG, pid)
    }
    #[inline(always)]
    pub const fn h_msg2(pid: u8) -> u64 {
        hdr(DOM_H_MSG2, pid)
    }
    #[inline(always)]
    pub const fn r_derive(pid: u8) -> u64 {
        hdr(DOM_R_DERIVE, pid)
    }
    #[inline(always)]
    pub const fn fors_prf(pid: u8, j: u64, tree: usize, pair_idx: usize) -> u64 {
        hdr(DOM_FORS_PRF, pid) | (j << 15) | ((tree as u64) << 11) | (pair_idx as u64)
    }
    #[inline(always)]
    pub const fn fors_leaf(pid: u8, j: u64, tree: usize, leaf_idx: usize) -> u64 {
        hdr(DOM_FORS_LEAF, pid) | (j << 15) | ((tree as u64) << 11) | (leaf_idx as u64)
    }
    #[inline(always)]
    pub const fn fors_node(pid: u8, j: u64, tree: usize, heap_idx: usize) -> u64 {
        hdr(DOM_FORS_NODE, pid) | (j << 16) | ((tree as u64) << 12) | (heap_idx as u64)
    }
    #[inline(always)]
    pub const fn fors_root(pid: u8, j: u64, internal_idx: usize) -> u64 {
        hdr(DOM_FORS_ROOT, pid) | (j << 5) | (internal_idx as u64)
    }
    #[inline(always)]
    pub const fn wots_prf(pid: u8, layer: usize, key_idx: u64, pair_idx: usize) -> u64 {
        hdr(DOM_WOTS_PRF, pid) | ((layer as u64) << 41) | (key_idx << 6) | (pair_idx as u64)
    }
    #[inline(always)]
    pub const fn wots_chain(pid: u8, layer: usize, key_idx: u64, chain_idx: usize, step: usize) -> u64 {
        // step in bits 0..2 (addr_lo[0..2]) so addr_lo += 1 steps in-register with zero carry!
        hdr(DOM_WOTS_CHAIN, pid)
            | ((layer as u64) << 43)
            | (key_idx << 9)
            | ((chain_idx as u64) << 3)
            | (step as u64)
    }
    #[inline(always)]
    pub const fn wots_otk(pid: u8, layer: usize, key_idx: u64, internal_idx: usize) -> u64 {
        hdr(DOM_WOTS_OTK, pid) | ((layer as u64) << 41) | (key_idx << 7) | (internal_idx as u64)
    }
    #[inline(always)]
    pub const fn ht_node(pid: u8, layer: usize, tree_idx: u64, heap_idx: usize) -> u64 {
        hdr(DOM_HT_NODE, pid) | ((layer as u64) << 48) | (tree_idx << 17) | (heap_idx as u64)
    }
}

#[derive(Clone, Copy)]
pub struct Profile {
    pub name: &'static str,
    pub pid: u8,
    pub suite16: [u8; 16],
    pub d: usize,
    pub layers: [usize; 4], // active: layers[..d]
    pub h_total: usize,
    pub k: usize,           // FORS trees
    pub a: usize,           // FORS tree height
    pub w: usize,           // 4 or 8
    pub l_wots: usize,      // 68 (w=4) or 46 (w=8)
    pub sig_bytes: usize,
}

pub const PROF_F: Profile = Profile {
    name: "BLINCS-0x67-F",
    pid: 0x67,
    suite16: *b"BLINCS-0x67-F-B3",
    d: 3,
    layers: [8, 8, 16, 0],
    h_total: 32,
    k: 14,
    a: 11,
    w: 8,
    l_wots: 46,
    // 32 (R) + 48 (3 ckpts) + 14*16 (FORS leaves) + 14*11*16 (FORS auth) + 32*16 (HT auth) + 3*46*16 (WOTS) = 5488
    sig_bytes: 5488,
};

pub const PROF_S: Profile = Profile {
    name: "BLINCS-0x67-S",
    pid: 0x68,
    suite16: *b"BLINCS-0x67-S-B3",
    d: 4,
    layers: [6, 7, 7, 14],
    h_total: 34,
    k: 15,
    a: 10,
    w: 8,
    l_wots: 46,
    // 32 + 64 + 15*16 + 15*10*16 + 34*16 + 4*46*16 = 6224
    sig_bytes: 6224,
};

pub const PROF_F4: Profile = Profile {
    name: "BLINCS-0x67-F4",
    pid: 0x69,
    suite16: *b"BLINCS-0x67F4-B3",
    d: 3,
    layers: [8, 8, 16, 0],
    h_total: 32,
    k: 14,
    a: 11,
    w: 4,
    l_wots: 68,
    // 32 + 48 + 14*16 + 14*11*16 + 32*16 + 3*68*16 = 6544
    sig_bytes: 6544,
};

/// Constant-time slice equality.
#[inline]
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    core::hint::black_box(diff) == 0
}

/// Extract uniform WOTS+ digits (w=8 -> 46 digits with max=7; w=4 -> 68 digits with max=3).
#[inline]
pub fn wots_digits(prof: &Profile, msg16: &[u8; 16], out: &mut [u8]) {
    if prof.w == 8 {
        // 128 bits -> 42 full 3-bit digits + 1 2-bit digit (bits 126..127), uniform max=7!
        let mut sum: u32 = 0;
        let lo = u64::from_le_bytes(msg16[0..8].try_into().unwrap());
        let hi = u64::from_le_bytes(msg16[8..16].try_into().unwrap());
        for i in 0..43 {
            let bit = i * 3;
            let d = if bit + 3 <= 64 {
                ((lo >> bit) & 7) as u8
            } else if bit >= 64 {
                ((hi >> (bit - 64)) & 7) as u8
            } else {
                let low_bits = 64 - bit;
                (((lo >> bit) | (hi << low_bits)) & 7) as u8
            };
            out[i] = d;
            sum += d as u32;
        }
        let csum = (43 * 7) - sum; // in [4, 301] < 512
        out[43] = ((csum >> 6) & 7) as u8;
        out[44] = ((csum >> 3) & 7) as u8;
        out[45] = (csum & 7) as u8;
    } else {
        debug_assert_eq!(prof.w, 4);
        let mut sum: u32 = 0;
        for i in 0..16 {
            let byte = msg16[i];
            for j in 0..4 {
                let d = (byte >> (2 * j)) & 3;
                out[4 * i + j] = d;
                sum += d as u32;
            }
        }
        let csum = (64 * 3) - sum; // in [0, 192] < 256
        out[64] = ((csum >> 6) & 3) as u8;
        out[65] = ((csum >> 4) & 3) as u8;
        out[66] = ((csum >> 2) & 3) as u8;
        out[67] = (csum & 3) as u8;
    }
}

/// Outer 14-round disjoint-key H_MSG:
///   K_vk   = B3_keyed(P, root32 || SUITE_16 || addr_KVK)  (56 B)
///   K_msg  = B3_keyed(K_vk, R_32 || addr_KMSG)            (40 B, domain 0x03)
///   h_1    = B3_keyed(K_msg, M)
///   digest = B3_keyed(K_vk, h_1 || addr_H2)               (40 B, domain 0x02 != 0x03)
#[inline]
pub fn compute_k_vk(prof: &Profile, p: &[u8; 32], root32: &[u8; 32]) -> [u8; 32] {
    let mut buf = [0u8; 56];
    buf[0..32].copy_from_slice(root32);
    buf[32..48].copy_from_slice(&prof.suite16);
    buf[48..56].copy_from_slice(&addr::k_vk(prof.pid).to_le_bytes());
    b3_keyed_le64(p, &buf)
}

#[inline]
pub fn compute_digest(prof: &Profile, k_vk: &[u8; 32], r32: &[u8; 32], msg: &[u8]) -> [u8; 32] {
    let mut b_kmsg = [0u8; 40];
    b_kmsg[0..32].copy_from_slice(r32);
    b_kmsg[32..40].copy_from_slice(&addr::k_msg(prof.pid).to_le_bytes());
    let k_msg = b3_keyed_le64(k_vk, &b_kmsg);

    let h1 = b3_keyed_any(&k_msg, msg);

    let mut b_h2 = [0u8; 40];
    b_h2[0..32].copy_from_slice(&h1);
    b_h2[32..40].copy_from_slice(&addr::h_msg2(prof.pid).to_le_bytes());
    b3_keyed_le64(k_vk, &b_h2)
}

/// Parse (J, fors_indices[0..k]) from the 32-byte digest.
#[inline]
pub fn parse_digest(prof: &Profile, digest: &[u8; 32], fors_idx: &mut [usize]) -> u64 {
    let read_bits = |bit_off: usize, nbits: usize| -> u64 {
        let mut val = 0u64;
        for b in 0..nbits {
            let pos = bit_off + b;
            let bit = (digest[pos >> 3] >> (pos & 7)) & 1;
            val |= (bit as u64) << b;
        }
        val
    };
    let j = read_bits(0, prof.h_total);
    let mut off = prof.h_total;
    for t in 0..prof.k {
        fors_idx[t] = read_bits(off, prof.a) as usize;
        off += prof.a;
    }
    j
}

/// Canonical binary tree fold (0xA WOTS_OTK or 0x7 FORS_ROOT):
/// Pairs adjacent (2i, 2i+1), lifting an odd last node; assigns sequential internal_idx 0..n-2.
fn fold_binary_scalar(p: &[u8; 32], leaves: &[[u8; 16]], addr_fn: impl Fn(usize) -> u64) -> [u8; 16] {
    let mut cur = leaves.to_vec();
    let mut internal_idx = 0usize;
    while cur.len() > 1 {
        let pairs = cur.len() / 2;
        let mut next = Vec::with_capacity(pairs + (cur.len() & 1));
        for i in 0..pairs {
            next.push(c2_scalar(p, &cur[2 * i], &cur[2 * i + 1], addr_fn(internal_idx)));
            internal_idx += 1;
        }
        if cur.len() & 1 == 1 {
            next.push(*cur.last().unwrap());
        }
        cur = next;
    }
    cur[0]
}

// ============================================================================
// Static Unified C_2 Super-Scheduler Plan (built once per profile!)
// ============================================================================
//
// Node slot layout in `c2_nodes`:
//   [0 .. k)                       : FORS leaf hashes (filled by C_1 Phase 1)
//   [k .. k + k*a)                 : FORS auth siblings (copied from wave-major sig)
//   [k + k*a .. k + k*a + H)       : HT auth siblings (copied from sig)
//   [otk_base .. otk_base + d*L)   : WOTS+ final endpoints (filled by C_1 Phase 1)
//   [dyn_base .. total_nodes)      : intermediate C_2 outputs computed across waves!
//
// Every C_2 wave executes <= W (16 on AVX-512/SME2, 8 on AVX2, 4 on NEON) completely independent
// binary C_2 merges mixing 0x6 (FORS_NODE), 0xB (HT_NODE), 0xA (WOTS_OTK), and 0x7 (FORS_ROOT)!
// Note: the VERY TOP merge of layer d-1 (which outputs 32 B root32) is executed separately via
// c2_root32_scalar so Verify compares all 32 bytes against VK.root32!

#[derive(Clone, Copy)]
enum C2OpKind {
    ForsClimb { tree: u8, lv: u8, heap_parent_shift: u8 }, // left/right depends on (idx >> lv) & 1!
    HtClimb { layer: u8, lv: u8 },                         // left/right depends on (leaf_l >> lv) & 1!
    WotsOtk { layer: u8, internal_idx: u8 },               // fixed (left, right)
    ForsRoot { internal_idx: u8 },                         // fixed (left, right)
}

struct PlannedOp {
    dst: u16,
    a: u16, // primary child (node or left)
    b: u16, // sibling (auth or right)
    kind: C2OpKind,
}

struct C2WavePlan {
    total_nodes: usize,
    fors_leaf_base: usize,
    fors_auth_base: usize,
    ht_auth_base: usize,
    otk_leaf_base: usize,
    // Slot indices of the final outputs to verify against checkpoints & root32:
    fors_root_slot: u16,
    ht_root_slots: [u16; 4],   // layers 0..d-2
    top_left_slot: u16,        // inputs to final 32-byte root32 merge!
    top_right_slot: u16,
    // Ordered waves (each wave has <= W ops, critical-path-first scheduled):
    waves: Vec<Vec<PlannedOp>>,
}

fn build_c2_plan(prof: &Profile, width: usize) -> C2WavePlan {
    let k = prof.k;
    let a = prof.a;
    let d = prof.d;
    let l = prof.l_wots;
    let h_tot = prof.h_total;

    let fors_leaf_base = 0;
    let fors_auth_base = fors_leaf_base + k;
    let ht_auth_base = fors_auth_base + k * a;
    let otk_leaf_base = ht_auth_base + h_tot;
    let mut next_slot = otk_leaf_base + d * l;

    let mut ops: Vec<PlannedOp> = Vec::new();
    let mut deps: Vec<Vec<usize>> = Vec::new(); // op_idx -> prerequisite op_idxs
    let mut slot_producer: Vec<Option<usize>> = vec![None; next_slot + 512];

    let mut add_op = |dst: u16, sa: u16, sb: u16, kind: C2OpKind| -> usize {
        let id = ops.len();
        let mut req = Vec::new();
        if let Some(p) = slot_producer[sa as usize] {
            req.push(p);
        }
        if let Some(p) = slot_producer[sb as usize] {
            req.push(p);
        }
        ops.push(PlannedOp { dst, a: sa, b: sb, kind });
        deps.push(req);
        slot_producer[dst as usize] = Some(id);
        id
    };

    // 1. FORS climbs (k trees x a levels) -> 0x7 FORS_ROOT
    let mut fors_roots = Vec::with_capacity(k);
    for t in 0..k {
        let mut cur = (fors_leaf_base + t) as u16;
        for lv in 0..a {
            let auth = (fors_auth_base + lv * k + t) as u16;
            let dst = next_slot as u16;
            next_slot += 1;
            add_op(dst, cur, auth, C2OpKind::ForsClimb { tree: t as u8, lv: lv as u8, heap_parent_shift: (a - 1 - lv) as u8 });
            cur = dst;
        }
        fors_roots.push(cur);
    }
    let mut cur_fr = fors_roots;
    let mut fr_idx = 0usize;
    while cur_fr.len() > 1 {
        let pairs = cur_fr.len() / 2;
        let mut nxt = Vec::with_capacity(pairs + (cur_fr.len() & 1));
        for i in 0..pairs {
            let dst = next_slot as u16;
            next_slot += 1;
            add_op(dst, cur_fr[2 * i], cur_fr[2 * i + 1], C2OpKind::ForsRoot { internal_idx: fr_idx as u8 });
            fr_idx += 1;
            nxt.push(dst);
        }
        if cur_fr.len() & 1 == 1 {
            nxt.push(*cur_fr.last().unwrap());
        }
        cur_fr = nxt;
    }
    let fors_root_slot = cur_fr[0];

    // 2. WOTS_OTK (0xA) binary trees for all d layers -> then HT climbs (0xB) for all d layers!
    //    Notice: HT layer l starts from WOTS_OTK root of layer l!
    //    (Wait: WOTS_OTK runs in depth 6, then HT climb runs on top -> total depth = 6 + 16 = 22 on L2!
    //     Wait: NO! In Verify, `HT_l` climbs from `WOTS_OTK_l` up `h_l` levels, AND we don't have a checkpoint
    //     for `WOTS_OTK_l` — we have checkpoints for `FORS_root`, `HT_0`, `HT_1`, which let `WOTS_l` run in parallel
    //     with `FORS` and `HT_{l-1}`! So Layer l's `0xB` climb starts right after Layer l's `0xA` finishes!)
    let mut ht_root_slots = [0u16; 4];
    let mut top_left_slot = 0u16;
    let mut top_right_slot = 0u16;
    let mut ht_auth_off = ht_auth_base;
    for lay in 0..d {
        // 0xA binary tree over L endpoints
        let mut cur_otk: Vec<u16> = (0..l).map(|i| (otk_leaf_base + lay * l + i) as u16).collect();
        let mut otk_idx = 0usize;
        while cur_otk.len() > 1 {
            let pairs = cur_otk.len() / 2;
            let mut nxt = Vec::with_capacity(pairs + (cur_otk.len() & 1));
            for i in 0..pairs {
                let dst = next_slot as u16;
                next_slot += 1;
                add_op(dst, cur_otk[2 * i], cur_otk[2 * i + 1], C2OpKind::WotsOtk { layer: lay as u8, internal_idx: otk_idx as u8 });
                otk_idx += 1;
                nxt.push(dst);
            }
            if cur_otk.len() & 1 == 1 {
                nxt.push(*cur_otk.last().unwrap());
            }
            cur_otk = nxt;
        }
        let mut cur = cur_otk[0];
        let h_l = prof.layers[lay];
        let climb_levels = if lay + 1 == d { h_l - 1 } else { h_l };
        for lv in 0..climb_levels {
            let auth = (ht_auth_off + lv) as u16;
            let dst = next_slot as u16;
            next_slot += 1;
            add_op(dst, cur, auth, C2OpKind::HtClimb { layer: lay as u8, lv: lv as u8 });
            cur = dst;
        }
        if lay + 1 == d {
            // Top level (lv = h_l - 1) produces 32 B root32 via c2_root32_scalar!
            top_left_slot = cur;
            top_right_slot = (ht_auth_off + h_l - 1) as u16;
        } else {
            ht_root_slots[lay] = cur;
        }
        ht_auth_off += h_l;
    }

    // Critical-path-first static list scheduling into waves of <= width!
    let n_ops = ops.len();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n_ops];
    for (u, reqs) in deps.iter().enumerate() {
        for &p in reqs {
            children[p].push(u);
        }
    }
    let mut cp = vec![0usize; n_ops];
    for u in (0..n_ops).rev() {
        let mut m = 0;
        for &ch in &children[u] {
            if cp[ch] > m {
                m = cp[ch];
            }
        }
        cp[u] = 1 + m;
    }
    let mut indeg: Vec<usize> = deps.iter().map(|r| r.len()).collect();
    let mut ready: Vec<usize> = (0..n_ops).filter(|&u| indeg[u] == 0).collect();
    let mut waves: Vec<Vec<PlannedOp>> = Vec::new();
    let mut scheduled = 0usize;
    while scheduled < n_ops {
        ready.sort_by(|&x, &y| cp[y].cmp(&cp[x]).then(x.cmp(&y)));
        let take = ready.len().min(width);
        let batch: Vec<usize> = ready.drain(..take).collect();
        let mut w_ops = Vec::with_capacity(take);
        for &u in &batch {
            w_ops.push(PlannedOp { dst: ops[u].dst, a: ops[u].a, b: ops[u].b, kind: ops[u].kind });
            for &ch in &children[u] {
                indeg[ch] -= 1;
                if indeg[ch] == 0 {
                    ready.push(ch);
                }
            }
        }
        scheduled += take;
        waves.push(w_ops);
    }

    C2WavePlan {
        total_nodes: next_slot,
        fors_leaf_base,
        fors_auth_base,
        ht_auth_base,
        otk_leaf_base,
        fors_root_slot,
        ht_root_slots,
        top_left_slot,
        top_right_slot,
        waves,
    }
}

fn get_plan(prof: &Profile) -> &'static C2WavePlan {
    static PLAN_F: OnceLock<C2WavePlan> = OnceLock::new();
    static PLAN_S: OnceLock<C2WavePlan> = OnceLock::new();
    static PLAN_F4: OnceLock<C2WavePlan> = OnceLock::new();
    let w = simd_width().max(4);
    match prof.pid {
        0x67 => PLAN_F.get_or_init(|| build_c2_plan(&PROF_F, w)),
        0x68 => PLAN_S.get_or_init(|| build_c2_plan(&PROF_S, w)),
        _ => PLAN_F4.get_or_init(|| build_c2_plan(&PROF_F4, w)),
    }
}

// ============================================================================
// Batched KeyGen & Sign Helpers (16-key lockstep HT + L1D-tiled FORS)
// ============================================================================

/// Compute `n_keys` WOTS+ public keys (`0x8 PRF -> 0x9 c1_chain -> 0xA binary C_2`) in L1D-hot
/// 64-key fused batches: 1 prf8_batch + 1 c1_chain + 6 level-batched c2_batch calls per 64 keys
/// (57x fewer SIMD/SME2 entry transitions and zero per-pair call overhead!).
fn compute_wots_pks_batch(
    prof: &Profile,
    k_prf: &[u8; 32],
    p: &[u8; 32],
    layer: usize,
    key_idx_start: u64,
    out_pks: &mut [[u8; 16]],
) {
    let n = out_pks.len();
    let l = prof.l_wots;
    let steps = prof.w - 1;
    let pairs_per_key = l / 2;
    let blk = n.min(64);

    let mut prf_addrs = vec![0u64; blk * pairs_per_key];
    let mut prf_lo = vec![[0u8; 16]; blk * pairs_per_key];
    let mut prf_hi = vec![[0u8; 16]; blk * pairs_per_key];
    let mut chains = vec![[0u8; 16]; blk * l]; // layout: chains[chain_idx * cnt + lane]
    let mut ch_addrs = vec![0u64; blk * l];
    let mut cur_lvl = vec![[0u8; 16]; blk * l];
    let mut nxt_lvl = vec![[0u8; 16]; blk * (l / 2 + 1)];
    let mut c2_l = vec![[0u8; 16]; blk * pairs_per_key];
    let mut c2_r = vec![[0u8; 16]; blk * pairs_per_key];
    let mut c2_a = vec![0u64; blk * pairs_per_key];

    let mut base = 0usize;
    while base < n {
        let cnt = (n - base).min(blk);
        // 1. Single fused 0x8 PRF call across all cnt * pairs_per_key pairs!
        let n_prf = cnt * pairs_per_key;
        for pi in 0..pairs_per_key {
            let off = pi * cnt;
            for lane in 0..cnt {
                prf_addrs[off + lane] = addr::wots_prf(prof.pid, layer, key_idx_start + (base + lane) as u64, pi);
            }
        }
        prf8_batch(k_prf, &prf_addrs[..n_prf], &mut prf_lo[..n_prf], &mut prf_hi[..n_prf]);

        // 2. Single fused 0x9 in-register c1_chain call across all cnt * l chains!
        for pi in 0..pairs_per_key {
            let p_off = pi * cnt;
            let c_even = (2 * pi) * cnt;
            let c_odd = (2 * pi + 1) * cnt;
            chains[c_even..c_even + cnt].copy_from_slice(&prf_lo[p_off..p_off + cnt]);
            chains[c_odd..c_odd + cnt].copy_from_slice(&prf_hi[p_off..p_off + cnt]);
            for lane in 0..cnt {
                let kidx = key_idx_start + (base + lane) as u64;
                ch_addrs[c_even + lane] = addr::wots_chain(prof.pid, layer, kidx, 2 * pi, 0);
                ch_addrs[c_odd + lane] = addr::wots_chain(prof.pid, layer, kidx, 2 * pi + 1, 0);
            }
        }
        c1_chain(p, &mut chains[..cnt * l], &ch_addrs[..cnt * l], steps);

        // 3. Level-batched canonical binary 0xA WOTS_OTK fold (only 6-7 c2_batch calls total!)
        cur_lvl[..l * cnt].copy_from_slice(&chains[..l * cnt]);
        let mut width = l;
        let mut internal_idx = 0usize;
        while width > 1 {
            let pairs = width / 2;
            let total_ops = pairs * cnt;
            for pi in 0..pairs {
                let dst_off = pi * cnt;
                let l_off = (2 * pi) * cnt;
                let r_off = (2 * pi + 1) * cnt;
                c2_l[dst_off..dst_off + cnt].copy_from_slice(&cur_lvl[l_off..l_off + cnt]);
                c2_r[dst_off..dst_off + cnt].copy_from_slice(&cur_lvl[r_off..r_off + cnt]);
                for lane in 0..cnt {
                    c2_a[dst_off + lane] = addr::wots_otk(prof.pid, layer, key_idx_start + (base + lane) as u64, internal_idx);
                }
                internal_idx += 1;
            }
            c2_batch(p, &c2_l[..total_ops], &c2_r[..total_ops], &c2_a[..total_ops], &mut nxt_lvl[..total_ops]);
            if width & 1 == 1 {
                let last_off = (width - 1) * cnt;
                nxt_lvl[pairs * cnt..(pairs + 1) * cnt].copy_from_slice(&cur_lvl[last_off..last_off + cnt]);
            }
            width = pairs + (width & 1);
            cur_lvl[..width * cnt].copy_from_slice(&nxt_lvl[..width * cnt]);
        }
        out_pks[base..base + cnt].copy_from_slice(&cur_lvl[..cnt]);
        base += cnt;
    }
}

/// Sign one WOTS+ message `msg16`, writing `L` 16-byte signature elements into `sig_out`.
fn sign_wots(
    prof: &Profile,
    k_prf: &[u8; 32],
    p: &[u8; 32],
    layer: usize,
    key_idx: u64,
    msg16: &[u8; 16],
    sig_out: &mut [[u8; 16]],
) {
    let l = prof.l_wots;
    let pairs = l / 2;
    let mut digits = [0u8; 68];
    wots_digits(prof, msg16, &mut digits[..l]);

    let mut prf_addrs = [0u64; 34];
    let mut lo = [[0u8; 16]; 34];
    let mut hi = [[0u8; 16]; 34];
    for pi in 0..pairs {
        prf_addrs[pi] = addr::wots_prf(prof.pid, layer, key_idx, pi);
    }
    prf8_batch(k_prf, &prf_addrs[..pairs], &mut lo[..pairs], &mut hi[..pairs]);
    for pi in 0..pairs {
        sig_out[2 * pi] = lo[pi];
        sig_out[2 * pi + 1] = hi[pi];
    }
    // Bucket chains by digit d in 1..w-1 so all chains of equal length run in-register!
    let mut buck_x = [[0u8; 16]; 68];
    let mut buck_a = [0u64; 68];
    let mut buck_i = [0usize; 68];
    for d_val in 1..prof.w {
        let mut cnt = 0usize;
        for ci in 0..l {
            if digits[ci] as usize == d_val {
                buck_x[cnt] = sig_out[ci];
                buck_a[cnt] = addr::wots_chain(prof.pid, layer, key_idx, ci, 0);
                buck_i[cnt] = ci;
                cnt += 1;
            }
        }
        if cnt > 0 {
            c1_chain(p, &mut buck_x[..cnt], &buck_a[..cnt], d_val);
            for idx in 0..cnt {
                sig_out[buck_i[idx]] = buck_x[idx];
            }
        }
    }
}

/// Build an HT subtree of height `h_l` (leaves `0..2^{h_l}`), returning root16 and filling auth[0..h_l] for `target_leaf`.
fn build_ht_subtree(
    prof: &Profile,
    k_prf: &[u8; 32],
    p: &[u8; 32],
    layer: usize,
    tree_idx: u64,
    h_l: usize,
    target_leaf: usize,
    auth_out: &mut [[u8; 16]],
) -> [u8; 16] {
    let n_leaves = 1usize << h_l;
    let key_base = tree_idx << h_l;
    let mut cur = vec![[0u8; 16]; n_leaves];
    compute_wots_pks_batch(prof, k_prf, p, layer, key_base, &mut cur);

    let mut idx = target_leaf;
    let mut ls = vec![[0u8; 16]; n_leaves / 2];
    let mut rs = vec![[0u8; 16]; n_leaves / 2];
    let mut addrs = vec![0u64; n_leaves / 2];
    let mut nxt = vec![[0u8; 16]; n_leaves / 2];
    let mut width = n_leaves;
    for lv in 0..h_l {
        auth_out[lv] = cur[idx ^ 1];
        let pairs = width / 2;
        for i in 0..pairs {
            ls[i] = cur[2 * i];
            rs[i] = cur[2 * i + 1];
            addrs[i] = addr::ht_node(prof.pid, layer, tree_idx, pairs + i);
        }
        c2_batch(p, &ls[..pairs], &rs[..pairs], &addrs[..pairs], &mut nxt[..pairs]);
        cur[..pairs].copy_from_slice(&nxt[..pairs]);
        width = pairs;
        idx >>= 1;
    }
    cur[0]
}

// ============================================================================
// Public Keypair / Sign / Verify API
// ============================================================================

pub struct Keypair {
    pub prof: Profile,
    pub k_prf: [u8; 32],
    pub k_rnd: [u8; 32],
    pub p: [u8; 32],
    #[allow(dead_code)]
    pub root32: [u8; 32],
    pub k_vk: [u8; 32],
    pub vk_bytes: [u8; VK_BYTES],
    /// Cached h >= 1 nodes of top tree (1-based heap indices 1 .. 2^{h_top} - 1).
    /// Note: heap index 1 is root16 (bytes 0..16 of root32); children of node u are 2u, 2u+1.
    /// Leaves (height 0) are recomputed on the fly (only 1 sibling WOTS key per Sign!).
    pub top_cache_h1: Vec<[u8; 16]>,
}

impl Keypair {
    pub fn keygen(prof: Profile, seed: &[u8; 96]) -> Self {
        let mut k_prf = [0u8; 32];
        let mut k_rnd = [0u8; 32];
        let mut p = [0u8; 32];
        k_prf.copy_from_slice(&seed[0..32]);
        k_rnd.copy_from_slice(&seed[32..64]);
        p.copy_from_slice(&seed[64..96]);

        let top_layer = prof.d - 1;
        let h_top = prof.layers[top_layer];
        let n_leaves = 1usize << h_top;

        // Build all 2^{h_top} WOTS+ public keys in 16-key lockstep batches!
        let mut cur = vec![[0u8; 16]; n_leaves];
        compute_wots_pks_batch(&prof, &k_prf, &p, top_layer, 0, &mut cur);

        // Cache h >= 1: heap[1 .. n_leaves] (size = n_leaves entries -> 1 MiB for h_top=16, 256 KiB for h_top=14!)
        let mut top_cache_h1 = vec![[0u8; 16]; n_leaves];
        let mut ls = vec![[0u8; 16]; n_leaves / 2];
        let mut rs = vec![[0u8; 16]; n_leaves / 2];
        let mut addrs = vec![0u64; n_leaves / 2];
        let mut nxt = vec![[0u8; 16]; n_leaves / 2];

        let mut width = n_leaves;
        for _lv in 0..(h_top - 1) {
            let pairs = width / 2;
            for i in 0..pairs {
                ls[i] = cur[2 * i];
                rs[i] = cur[2 * i + 1];
                addrs[i] = addr::ht_node(prof.pid, top_layer, 0, pairs + i);
            }
            c2_batch(&p, &ls[..pairs], &rs[..pairs], &addrs[..pairs], &mut nxt[..pairs]);
            top_cache_h1[pairs..2 * pairs].copy_from_slice(&nxt[..pairs]);
            cur[..pairs].copy_from_slice(&nxt[..pairs]);
            width = pairs;
        }
        // Final top merge produces full 32 B root32!
        let root32 = c2_root32_scalar(&p, &cur[0], &cur[1], addr::ht_node(prof.pid, top_layer, 0, 1));
        top_cache_h1[1].copy_from_slice(&root32[0..16]);

        let k_vk = compute_k_vk(&prof, &p, &root32);
        let mut vk_bytes = [0u8; VK_BYTES];
        vk_bytes[0..32].copy_from_slice(&p);
        vk_bytes[32..64].copy_from_slice(&root32);

        Self { prof, k_prf, k_rnd, p, root32, k_vk, vk_bytes, top_cache_h1 }
    }

    pub fn sign(&self, msg: &[u8], opt_rand: &[u8; 32], sig_out: &mut [u8]) {
        let prof = &self.prof;
        debug_assert_eq!(sig_out.len(), prof.sig_bytes);

        // 1. Hedged R_32 derivation + 14-round disjoint-key H_MSG -> (J, fors_idx[0..k])
        let m_hash = b3_keyed_any(&self.k_rnd, msg);
        let mut r_in = [0u8; 40];
        for i in 0..32 {
            r_in[i] = m_hash[i] ^ opt_rand[i];
        }
        r_in[32..40].copy_from_slice(&addr::r_derive(prof.pid).to_le_bytes());
        let r32 = b3_keyed_le64(&self.k_rnd, &r_in);

        let digest = compute_digest(prof, &self.k_vk, &r32, msg);
        let mut fors_idx = [0usize; 16];
        let j = parse_digest(prof, &digest, &mut fors_idx[..prof.k]);

        // Wave-major signature offsets:
        let off_r = 0;
        let off_ckpts = 32;
        let off_f_leaves = off_ckpts + 16 * prof.d;
        let off_f_auth = off_f_leaves + 16 * prof.k;
        let off_ht_auth = off_f_auth + 16 * prof.k * prof.a;
        let off_wots = off_ht_auth + 16 * prof.h_total;

        sig_out[off_r..off_r + 32].copy_from_slice(&r32);

        // 2. L1D-tiled FORS Sign (1 tree at a time -> 32 KiB working set fits cleanly in L1D!)
        let n_fl = 1usize << prof.a;
        let n_fp = n_fl / 2;
        let mut prf_a = vec![0u64; n_fp];
        let mut sk_lo = vec![[0u8; 16]; n_fp];
        let mut sk_hi = vec![[0u8; 16]; n_fp];
        let mut leaves_sk = vec![[0u8; 16]; n_fl];
        let mut c1_a = vec![0u64; n_fl];
        let mut nodes = vec![[0u8; 16]; n_fl];
        let mut ls = vec![[0u8; 16]; n_fp];
        let mut rs = vec![[0u8; 16]; n_fp];
        let mut c2_a = vec![0u64; n_fp];
        let mut nxt = vec![[0u8; 16]; n_fp];
        let mut fors_roots = [[0u8; 16]; 16];

        for t in 0..prof.k {
            for pi in 0..n_fp {
                prf_a[pi] = addr::fors_prf(prof.pid, j, t, pi);
            }
            prf8_batch(&self.k_prf, &prf_a, &mut sk_lo, &mut sk_hi);
            for pi in 0..n_fp {
                leaves_sk[2 * pi] = sk_lo[pi];
                leaves_sk[2 * pi + 1] = sk_hi[pi];
                c1_a[2 * pi] = addr::fors_leaf(prof.pid, j, t, 2 * pi);
                c1_a[2 * pi + 1] = addr::fors_leaf(prof.pid, j, t, 2 * pi + 1);
            }
            let target = fors_idx[t];
            let l_pos = off_f_leaves + 16 * t;
            sig_out[l_pos..l_pos + 16].copy_from_slice(&leaves_sk[target]);

            c1_batch(&self.p, &leaves_sk, &c1_a, &mut nodes);
            let mut idx = target;
            let mut width = n_fl;
            for lv in 0..prof.a {
                let a_pos = off_f_auth + 16 * (lv * prof.k + t);
                sig_out[a_pos..a_pos + 16].copy_from_slice(&nodes[idx ^ 1]);
                let pairs = width / 2;
                for i in 0..pairs {
                    ls[i] = nodes[2 * i];
                    rs[i] = nodes[2 * i + 1];
                    c2_a[i] = addr::fors_node(prof.pid, j, t, pairs + i);
                }
                c2_batch(&self.p, &ls[..pairs], &rs[..pairs], &c2_a[..pairs], &mut nxt[..pairs]);
                nodes[..pairs].copy_from_slice(&nxt[..pairs]);
                width = pairs;
                idx >>= 1;
            }
            fors_roots[t] = nodes[0];
        }
        let fors_root = fold_binary_scalar(&self.p, &fors_roots[..prof.k], |i| addr::fors_root(prof.pid, j, i));
        sig_out[off_ckpts..off_ckpts + 16].copy_from_slice(&fors_root);

        // 3. Hypertree Sign: lower layers 0..d-2 built in 16-key lockstep, top layer d-1 served from h>=1 cache!
        let mut cur_msg = fors_root;
        let mut cur_key_idx = j;
        let mut ht_auth_cursor = off_ht_auth;
        let mut wots_buf = [[0u8; 16]; 68];
        let mut auth_buf = [[0u8; 16]; 20];

        for lay in 0..prof.d {
            let h_l = prof.layers[lay];
            let tree_idx = cur_key_idx >> h_l;
            let leaf_idx = (cur_key_idx & ((1u64 << h_l) - 1)) as usize;

            sign_wots(prof, &self.k_prf, &self.p, lay, cur_key_idx, &cur_msg, &mut wots_buf[..prof.l_wots]);
            let w_off = off_wots + lay * prof.l_wots * 16;
            for i in 0..prof.l_wots {
                sig_out[w_off + 16 * i..w_off + 16 * (i + 1)].copy_from_slice(&wots_buf[i]);
            }

            if lay + 1 < prof.d {
                let root_l = build_ht_subtree(
                    prof,
                    &self.k_prf,
                    &self.p,
                    lay,
                    tree_idx,
                    h_l,
                    leaf_idx,
                    &mut auth_buf[..h_l],
                );
                for lv in 0..h_l {
                    sig_out[ht_auth_cursor + 16 * lv..ht_auth_cursor + 16 * (lv + 1)]
                        .copy_from_slice(&auth_buf[lv]);
                }
                ht_auth_cursor += 16 * h_l;
                let cp_off = off_ckpts + 16 * (lay + 1);
                sig_out[cp_off..cp_off + 16].copy_from_slice(&root_l);
                cur_msg = root_l;
                cur_key_idx = tree_idx;
            } else {
                // Top layer: level 0 sibling is 1 single WOTS+ key; levels 1..h_top-1 come directly from top_cache_h1!
                let mut sib_pk = [[0u8; 16]; 1];
                compute_wots_pks_batch(prof, &self.k_prf, &self.p, lay, (leaf_idx ^ 1) as u64, &mut sib_pk);
                sig_out[ht_auth_cursor..ht_auth_cursor + 16].copy_from_slice(&sib_pk[0]);
                let mut node_pos = leaf_idx >> 1;
                let mut width = (1usize << h_l) >> 1;
                for lv in 1..h_l {
                    let sib_heap = width + (node_pos ^ 1);
                    sig_out[ht_auth_cursor + 16 * lv..ht_auth_cursor + 16 * (lv + 1)]
                        .copy_from_slice(&self.top_cache_h1[sib_heap]);
                    node_pos >>= 1;
                    width >>= 1;
                }
            }
        }

        // 4. Default-on internal self-verify (fault-grafting defense, < 0.6% Sign time!)
        assert!(verify_from_bytes(prof, &self.vk_bytes, msg, sig_out), "internal Sign self-verify failed");
    }
}

/// Fast SIMD Verify from raw 64 B VK bytes (Bucketed in-register C_1 + Static Unified C_2 Super-Scheduler;
/// single-smstart verify_session on Apple M4/M6 SME2!).
pub fn verify_from_bytes(prof: &Profile, vk_bytes: &[u8; VK_BYTES], msg: &[u8], sig: &[u8]) -> bool {
    if sig.len() != prof.sig_bytes {
        return false;
    }
    let mut p = [0u8; 32];
    let mut root32 = [0u8; 32];
    p.copy_from_slice(&vk_bytes[0..32]);
    root32.copy_from_slice(&vk_bytes[32..64]);

    let off_ckpts = 32;
    let off_f_leaves = off_ckpts + 16 * prof.d;
    let off_f_auth = off_f_leaves + 16 * prof.k;
    let off_ht_auth = off_f_auth + 16 * prof.k * prof.a;
    let off_wots = off_ht_auth + 16 * prof.h_total;

    let mut r32 = [0u8; 32];
    r32.copy_from_slice(&sig[0..32]);

    // 1. 14-round disjoint-key H_MSG (4 serial compressions for |M| <= 64 B)
    let k_vk = compute_k_vk(prof, &p, &root32);
    let digest = compute_digest(prof, &k_vk, &r32, msg);
    let mut fors_idx = [0usize; 16];
    let j = parse_digest(prof, &digest, &mut fors_idx[..prof.k]);

    // Read checkpoints: ckpt[0] = FORS_root, ckpt[1..d] = HT_0..HT_{d-2}
    let mut ckpts = [[0u8; 16]; 4];
    for i in 0..prof.d {
        ckpts[i].copy_from_slice(&sig[off_ckpts + 16 * i..off_ckpts + 16 * (i + 1)]);
    }

    // Derive layer key_idx, tree_idx, leaf_idx
    let mut layer_key_idx = [0u64; 4];
    let mut layer_tree_idx = [0u64; 4];
    let mut layer_leaf_idx = [0usize; 4];
    let mut tmp_j = j;
    for lay in 0..prof.d {
        let h_l = prof.layers[lay];
        layer_key_idx[lay] = tmp_j;
        layer_tree_idx[lay] = tmp_j >> h_l;
        layer_leaf_idx[lay] = (tmp_j & ((1u64 << h_l) - 1)) as usize;
        tmp_j >>= h_l;
    }

    let plan = get_plan(prof);
    debug_assert!(plan.total_nodes < 896);
    // Zero heap allocations in Verify! Fixed stack workspace (<= 14.3 KiB).
    let mut c2_nodes = [[0u8; 16]; 896];

    // Copy FORS auth siblings (wave-major -> contiguous!) & HT auth siblings into c2_nodes
    for i in 0..(prof.k * prof.a) {
        c2_nodes[plan.fors_auth_base + i]
            .copy_from_slice(&sig[off_f_auth + 16 * i..off_f_auth + 16 * (i + 1)]);
    }
    for i in 0..prof.h_total {
        c2_nodes[plan.ht_auth_base + i]
            .copy_from_slice(&sig[off_ht_auth + 16 * i..off_ht_auth + 16 * (i + 1)]);
    }

    // 2. Bucket all C_1 work: k FORS leaves (rem=1) + d*L WOTS+ chains (rem = w-1 - d_i)!
    //    Sort descending by rem using a 7-bucket counting sort -> pack into W-lane chunks!
    let max_steps = prof.w - 1;
    let max_c1 = prof.k + prof.d * prof.l_wots;
    let mut b_counts = [0usize; 8];
    let mut raw_x = [[0u8; 16]; 256];
    let mut raw_a = [0u64; 256];
    let mut raw_dst = [0u16; 256];
    let mut raw_rem = [0u8; 256];
    let mut n_raw = 0usize;

    // Add k FORS leaves (rem = 1)
    for t in 0..prof.k {
        raw_x[n_raw].copy_from_slice(&sig[off_f_leaves + 16 * t..off_f_leaves + 16 * (t + 1)]);
        raw_a[n_raw] = addr::fors_leaf(prof.pid, j, t, fors_idx[t]);
        raw_dst[n_raw] = (plan.fors_leaf_base + t) as u16;
        raw_rem[n_raw] = 1;
        b_counts[1] += 1;
        n_raw += 1;
    }

    // Add all d * L WOTS+ chains (0-step chains go straight to c2_nodes!)
    let mut digits = [0u8; 68];
    for lay in 0..prof.d {
        wots_digits(prof, &ckpts[lay], &mut digits[..prof.l_wots]);
        let w_off = off_wots + lay * prof.l_wots * 16;
        let dst_base = plan.otk_leaf_base + lay * prof.l_wots;
        for ci in 0..prof.l_wots {
            let d_val = digits[ci] as usize;
            let rem = max_steps - d_val;
            let elem_off = w_off + 16 * ci;
            if rem == 0 {
                c2_nodes[dst_base + ci].copy_from_slice(&sig[elem_off..elem_off + 16]);
            } else {
                raw_x[n_raw].copy_from_slice(&sig[elem_off..elem_off + 16]);
                raw_a[n_raw] = addr::wots_chain(prof.pid, lay, layer_key_idx[lay], ci, d_val);
                raw_dst[n_raw] = (dst_base + ci) as u16;
                raw_rem[n_raw] = rem as u8;
                b_counts[rem] += 1;
                n_raw += 1;
            }
        }
    }
    debug_assert!(n_raw <= max_c1);

    // Prefix offsets for descending order rem = max_steps ..= 1
    let mut b_pos = [0usize; 8];
    let mut acc = 0usize;
    for r in (1..=max_steps).rev() {
        b_pos[r] = acc;
        acc += b_counts[r];
    }
    let mut srt_x = [[0u8; 16]; 256];
    let mut srt_a = [0u64; 256];
    let mut srt_dst = [0u16; 256];
    let mut srt_rem = [0u8; 256];
    for i in 0..n_raw {
        let r = raw_rem[i] as usize;
        let pos = b_pos[r];
        b_pos[r] += 1;
        srt_x[pos] = raw_x[i];
        srt_a[pos] = raw_a[i];
        srt_dst[pos] = raw_dst[i];
        srt_rem[pos] = raw_rem[i];
    }

    // Split sorted C_1 list into W-lane chunks; run min_rem in-register via c1_chain, collecting
    // the few straddling boundary lanes (rem > min_rem) into a 1-step tail!
    let w_simd = simd_width().max(4);

    // Apple M4/M6 SME2 fast path: ZERO-ALLOC, SINGLE smstart..smstop session for BOTH Phase 1 AND Phase 2!
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if opt4_simd::sme2::available() && w_simd == 16 {
        let mut c1_xs = [[0u8; 16]; 320];
        let mut c1_addrs = [0u64; 320];
        let mut c1_dsts = [0u16; 320];
        let mut c1_steps = [0u64; 20];
        let dummy_slot = plan.total_nodes as u16;
        let mut grp = 0usize;
        let mut cur = 0usize;
        for r in (1..=max_steps).rev() {
            let cnt = b_counts[r];
            let full = cnt / 16;
            for _ in 0..full {
                let off = grp * 16;
                c1_xs[off..off + 16].copy_from_slice(&srt_x[cur..cur + 16]);
                c1_addrs[off..off + 16].copy_from_slice(&srt_a[cur..cur + 16]);
                c1_dsts[off..off + 16].copy_from_slice(&srt_dst[cur..cur + 16]);
                c1_steps[grp] = r as u64;
                grp += 1;
                cur += 16;
            }
            let rem_c = cnt - full * 16;
            if rem_c >= 4 {
                let off = grp * 16;
                c1_xs[off..off + rem_c].copy_from_slice(&srt_x[cur..cur + rem_c]);
                c1_addrs[off..off + rem_c].copy_from_slice(&srt_a[cur..cur + rem_c]);
                c1_dsts[off..off + rem_c].copy_from_slice(&srt_dst[cur..cur + rem_c]);
                for z in rem_c..16 {
                    c1_dsts[off + z] = dummy_slot;
                }
                c1_steps[grp] = r as u64;
                grp += 1;
                cur += rem_c;
            } else {
                for _ in 0..rem_c {
                    c2_nodes[srt_dst[cur] as usize] = c1_chain_scalar(&p, &srt_x[cur], srt_a[cur], r);
                    cur += 1;
                }
            }
        }
        // Build C_2 ops + padded 16-lane addrs on stack for single-smstart SME2 session!
        let n_waves = plan.waves.len();
        debug_assert!(n_waves <= 36);
        let mut c2_ops = [[0u16; 4]; 512];
        let mut c2_addrs = [0u64; 576];
        let mut c2_wlens = [0u64; 36];
        let mut op_pos = 0usize;
        for (wi, w_ops) in plan.waves.iter().enumerate() {
            c2_wlens[wi] = w_ops.len() as u64;
            for (li, op) in w_ops.iter().enumerate() {
                let (l_slot, r_slot, op_addr) = resolve_c2_op(
                    prof, op, j, &fors_idx, &layer_key_idx, &layer_tree_idx, &layer_leaf_idx,
                );
                c2_ops[op_pos] = [op.dst, l_slot, r_slot, 0];
                op_pos += 1;
                c2_addrs[wi * 16 + li] = op_addr;
            }
        }
        let args = opt4_simd::sme2::VerifySessionArgs {
            c1_xs: c1_xs.as_mut_ptr() as *mut u8,
            c1_addrs: c1_addrs.as_ptr(),
            c1_steps_per_grp: c1_steps.as_ptr(),
            n_c1_grps: grp,
            c2_nodes: c2_nodes.as_mut_ptr() as *mut u8,
            c2_ops: c2_ops.as_ptr(),
            c2_addrs: c2_addrs.as_ptr(),
            c2_wave_lens: c2_wlens.as_ptr(),
            n_c2_waves: n_waves,
            c1_dst_idx: c1_dsts.as_ptr(),
            n_c1_lanes: grp * 16,
        };
        let ok = unsafe { opt4_simd::sme2::opt4_sme2_verify_session(p.as_ptr(), &args) };
        debug_assert_ne!(ok, 0);
        return finalize_verify_checks(prof, &p, &root32, &ckpts, plan, &c2_nodes, layer_leaf_idx[prof.d - 1]);
    }

    // Generic fast SIMD path (AVX-512 16-lane, AVX2 8-lane, Linux AArch64 NEON 4-lane):
    // Phase 1: sorted W-lane chunks -> run min_rem in-register + collect <=1 step boundary leftovers!
    let mut cur = 0usize;
    let mut extra_x = [[0u8; 16]; 128];
    let mut extra_a = [0u64; 128];
    let mut extra_dst = [0u16; 128];
    let mut extra_rem = [0u8; 128];
    let mut n_extra = 0usize;
    while cur < n_raw {
        let take = (n_raw - cur).min(w_simd);
        let min_r = srt_rem[cur + take - 1] as usize;
        c1_chain(&p, &mut srt_x[cur..cur + take], &srt_a[cur..cur + take], min_r);
        for i in cur..cur + take {
            let left = (srt_rem[i] as usize) - min_r;
            if left == 0 {
                c2_nodes[srt_dst[i] as usize] = srt_x[i];
            } else {
                extra_x[n_extra] = srt_x[i];
                extra_a[n_extra] = srt_a[i].wrapping_add(min_r as u64);
                extra_dst[n_extra] = srt_dst[i];
                extra_rem[n_extra] = left as u8;
                n_extra += 1;
            }
        }
        cur += take;
    }
    // Drain any boundary leftovers in synchronous 1-step c1_batch passes (at most 1-2 waves!)
    while n_extra > 0 {
        let mut next_x = [[0u8; 16]; 128];
        c1_batch(&p, &extra_x[..n_extra], &extra_a[..n_extra], &mut next_x[..n_extra]);
        let mut keep = 0usize;
        for i in 0..n_extra {
            let left = extra_rem[i] - 1;
            if left == 0 {
                c2_nodes[extra_dst[i] as usize] = next_x[i];
            } else {
                extra_x[keep] = next_x[i];
                extra_a[keep] = extra_a[i].wrapping_add(1);
                extra_dst[keep] = extra_dst[i];
                extra_rem[keep] = left;
                keep += 1;
            }
        }
        n_extra = keep;
    }

    // Phase 2: Static Unified C_2 Super-Scheduler waves!
    let mut w_ls = [[0u8; 16]; 16];
    let mut w_rs = [[0u8; 16]; 16];
    let mut w_as = [0u64; 16];
    let mut w_os = [[0u8; 16]; 16];
    for w_ops in &plan.waves {
        let m = w_ops.len();
        for (i, op) in w_ops.iter().enumerate() {
            let (l_slot, r_slot, op_addr) = resolve_c2_op(
                prof, op, j, &fors_idx, &layer_key_idx, &layer_tree_idx, &layer_leaf_idx,
            );
            w_ls[i] = c2_nodes[l_slot as usize];
            w_rs[i] = c2_nodes[r_slot as usize];
            w_as[i] = op_addr;
        }
        c2_batch(&p, &w_ls[..m], &w_rs[..m], &w_as[..m], &mut w_os[..m]);
        for (i, op) in w_ops.iter().enumerate() {
            c2_nodes[op.dst as usize] = w_os[i];
        }
    }

    finalize_verify_checks(prof, &p, &root32, &ckpts, plan, &c2_nodes, layer_leaf_idx[prof.d - 1])
}

#[inline(always)]
fn resolve_c2_op(
    prof: &Profile,
    op: &PlannedOp,
    j: u64,
    fors_idx: &[usize; 16],
    layer_key_idx: &[u64; 4],
    layer_tree_idx: &[u64; 4],
    layer_leaf_idx: &[usize; 4],
) -> (u16, u16, u64) {
    match op.kind {
        C2OpKind::ForsClimb { tree, lv, heap_parent_shift } => {
            let idx = fors_idx[tree as usize];
            let is_right = ((idx >> lv) & 1) != 0;
            let parent_pos = idx >> (lv + 1);
            let heap_idx = (1usize << heap_parent_shift) + parent_pos;
            let a = addr::fors_node(prof.pid, j, tree as usize, heap_idx);
            if is_right { (op.b, op.a, a) } else { (op.a, op.b, a) }
        }
        C2OpKind::HtClimb { layer, lv } => {
            let lay = layer as usize;
            let h_l = prof.layers[lay];
            let idx = layer_leaf_idx[lay];
            let is_right = ((idx >> lv) & 1) != 0;
            let parent_pos = idx >> (lv + 1);
            let heap_idx = (1usize << (h_l - 1 - lv as usize)) + parent_pos;
            let a = addr::ht_node(prof.pid, lay, layer_tree_idx[lay], heap_idx);
            if is_right { (op.b, op.a, a) } else { (op.a, op.b, a) }
        }
        C2OpKind::WotsOtk { layer, internal_idx } => {
            let lay = layer as usize;
            let a = addr::wots_otk(prof.pid, lay, layer_key_idx[lay], internal_idx as usize);
            (op.a, op.b, a)
        }
        C2OpKind::ForsRoot { internal_idx } => {
            let a = addr::fors_root(prof.pid, j, internal_idx as usize);
            (op.a, op.b, a)
        }
    }
}

#[inline]
fn finalize_verify_checks(
    prof: &Profile,
    p: &[u8; 32],
    root32: &[u8; 32],
    ckpts: &[[u8; 16]; 4],
    plan: &C2WavePlan,
    c2_nodes: &[[u8; 16]],
    top_leaf_idx: usize,
) -> bool {
    let top_layer = prof.d - 1;
    let h_top = prof.layers[top_layer];
    let top_is_right = ((top_leaf_idx >> (h_top - 1)) & 1) != 0;
    let (tl, tr) = if top_is_right {
        (&c2_nodes[plan.top_right_slot as usize], &c2_nodes[plan.top_left_slot as usize])
    } else {
        (&c2_nodes[plan.top_left_slot as usize], &c2_nodes[plan.top_right_slot as usize])
    };
    let computed_root32 = c2_root32_scalar(p, tl, tr, addr::ht_node(prof.pid, top_layer, 0, 1));

    let mut ok = ct_eq(&c2_nodes[plan.fors_root_slot as usize], &ckpts[0]);
    for lay in 0..(prof.d - 1) {
        ok &= ct_eq(&c2_nodes[plan.ht_root_slots[lay] as usize], &ckpts[lay + 1]);
    }
    ok &= ct_eq(&computed_root32, root32);
    ok
}

/// Completely independent pure-scalar reference verifier (uses ZERO SIMD, ZERO scheduler)
/// to cross-verify bit-exact parity of the fast SIMD implementation!
pub fn verify_scalar_ref(prof: &Profile, vk_bytes: &[u8; VK_BYTES], msg: &[u8], sig: &[u8]) -> bool {
    if sig.len() != prof.sig_bytes {
        return false;
    }
    let mut p = [0u8; 32];
    let mut root32 = [0u8; 32];
    p.copy_from_slice(&vk_bytes[0..32]);
    root32.copy_from_slice(&vk_bytes[32..64]);

    let off_ckpts = 32;
    let off_f_leaves = off_ckpts + 16 * prof.d;
    let off_f_auth = off_f_leaves + 16 * prof.k;
    let off_ht_auth = off_f_auth + 16 * prof.k * prof.a;
    let off_wots = off_ht_auth + 16 * prof.h_total;

    let mut r32 = [0u8; 32];
    r32.copy_from_slice(&sig[0..32]);

    let k_vk = compute_k_vk(prof, &p, &root32);
    let digest = compute_digest(prof, &k_vk, &r32, msg);
    let mut fors_idx = [0usize; 16];
    let j = parse_digest(prof, &digest, &mut fors_idx[..prof.k]);

    // 1. FORS
    let mut fors_roots = [[0u8; 16]; 16];
    for t in 0..prof.k {
        let mut sk = [0u8; 16];
        sk.copy_from_slice(&sig[off_f_leaves + 16 * t..off_f_leaves + 16 * (t + 1)]);
        let mut cur = c1_scalar(&p, &sk, addr::fors_leaf(prof.pid, j, t, fors_idx[t]));
        let mut idx = fors_idx[t];
        for lv in 0..prof.a {
            let mut sib = [0u8; 16];
            let pos = off_f_auth + 16 * (lv * prof.k + t);
            sib.copy_from_slice(&sig[pos..pos + 16]);
            let parent_pos = idx >> 1;
            let heap_idx = (1usize << (prof.a - 1 - lv)) + parent_pos;
            let a = addr::fors_node(prof.pid, j, t, heap_idx);
            cur = if idx & 1 == 1 { c2_scalar(&p, &sib, &cur, a) } else { c2_scalar(&p, &cur, &sib, a) };
            idx >>= 1;
        }
        fors_roots[t] = cur;
    }
    let fors_root = fold_binary_scalar(&p, &fors_roots[..prof.k], |i| addr::fors_root(prof.pid, j, i));
    if !ct_eq(&fors_root, &sig[off_ckpts..off_ckpts + 16]) {
        return false;
    }

    // 2. Hypertree
    let mut cur_msg = fors_root;
    let mut cur_key_idx = j;
    let mut ht_off = off_ht_auth;
    let mut digits = [0u8; 68];
    let mut endpoints = [[0u8; 16]; 68];
    for lay in 0..prof.d {
        let h_l = prof.layers[lay];
        let tree_idx = cur_key_idx >> h_l;
        let leaf_idx = (cur_key_idx & ((1u64 << h_l) - 1)) as usize;
        wots_digits(prof, &cur_msg, &mut digits[..prof.l_wots]);
        let w_off = off_wots + lay * prof.l_wots * 16;
        for ci in 0..prof.l_wots {
            let mut cur = [0u8; 16];
            cur.copy_from_slice(&sig[w_off + 16 * ci..w_off + 16 * (ci + 1)]);
            let d_val = digits[ci] as usize;
            for s in d_val..(prof.w - 1) {
                cur = c1_scalar(&p, &cur, addr::wots_chain(prof.pid, lay, cur_key_idx, ci, s));
            }
            endpoints[ci] = cur;
        }
        let mut node = fold_binary_scalar(&p, &endpoints[..prof.l_wots], |i| {
            addr::wots_otk(prof.pid, lay, cur_key_idx, i)
        });
        let mut idx = leaf_idx;
        let climb = if lay + 1 == prof.d { h_l - 1 } else { h_l };
        for lv in 0..climb {
            let mut sib = [0u8; 16];
            sib.copy_from_slice(&sig[ht_off + 16 * lv..ht_off + 16 * (lv + 1)]);
            let heap_idx = (1usize << (h_l - 1 - lv)) + (idx >> 1);
            let a = addr::ht_node(prof.pid, lay, tree_idx, heap_idx);
            node = if idx & 1 == 1 { c2_scalar(&p, &sib, &node, a) } else { c2_scalar(&p, &node, &sib, a) };
            idx >>= 1;
        }
        if lay + 1 < prof.d {
            if !ct_eq(&node, &sig[off_ckpts + 16 * (lay + 1)..off_ckpts + 16 * (lay + 2)]) {
                return false;
            }
            cur_msg = node;
            cur_key_idx = tree_idx;
            ht_off += 16 * h_l;
        } else {
            let mut sib = [0u8; 16];
            sib.copy_from_slice(&sig[ht_off + 16 * (h_l - 1)..ht_off + 16 * h_l]);
            let a = addr::ht_node(prof.pid, lay, 0, 1);
            let comp32 = if idx & 1 == 1 {
                c2_root32_scalar(&p, &sib, &node, a)
            } else {
                c2_root32_scalar(&p, &node, &sib, a)
            };
            return ct_eq(&comp32, &root32);
        }
    }
    unreachable!()
}

pub fn self_test_all() {
    opt4_simd::self_test_kernels();
    let mut seed = [0u8; 96];
    for i in 0..96 {
        seed[i] = (i as u8).wrapping_mul(13).wrapping_add(7);
    }
    let rand = [0x5Au8; 32];
    for prof in [PROF_F, PROF_S, PROF_F4] {
        // Test with scaled-down quick top tree? No: test full KeyGen on PROF_S (6.3M = ~20 ms!)
        // and test full KeyGen + Sign + Verify + tamper on all 3 profiles!
        let kp = Keypair::keygen(prof, &seed);
        let msg = b"BLINCS-0x67 Option-4 self-test message (<= 64 B)";
        let mut sig = vec![0u8; prof.sig_bytes];
        kp.sign(msg, &rand, &mut sig);
        assert!(verify_from_bytes(&prof, &kp.vk_bytes, msg, &sig), "{} fast verify failed", prof.name);
        assert!(verify_scalar_ref(&prof, &kp.vk_bytes, msg, &sig), "{} scalar ref verify failed", prof.name);

        // Large >64 B message test (1 KiB)
        let big = [0xABu8; 1024];
        let mut sig_big = vec![0u8; prof.sig_bytes];
        kp.sign(&big, &rand, &mut sig_big);
        assert!(verify_from_bytes(&prof, &kp.vk_bytes, &big, &sig_big), "{} 1KiB fast verify failed", prof.name);
        assert!(verify_scalar_ref(&prof, &kp.vk_bytes, &big, &sig_big), "{} 1KiB scalar ref verify failed", prof.name);

        // Negative tamper tests across every region: message, VK P, VK root32, R, checkpoint, FORS leaf, FORS auth, HT auth, WOTS
        let mut bad_msg = msg.to_vec();
        bad_msg[0] ^= 1;
        assert!(!verify_from_bytes(&prof, &kp.vk_bytes, &bad_msg, &sig), "{} accepted tampered msg", prof.name);

        let mut bad_vk = kp.vk_bytes;
        bad_vk[0] ^= 1;
        assert!(!verify_from_bytes(&prof, &bad_vk, msg, &sig), "{} accepted tampered VK.P", prof.name);
        let mut bad_vk2 = kp.vk_bytes;
        bad_vk2[63] ^= 1;
        assert!(!verify_from_bytes(&prof, &bad_vk2, msg, &sig), "{} accepted tampered VK.root32", prof.name);

        for &off in &[0usize, 32, 32 + 16 * prof.d, prof.sig_bytes / 2, prof.sig_bytes - 1] {
            let mut bad_sig = sig.clone();
            bad_sig[off] ^= 0x80;
            assert!(!verify_from_bytes(&prof, &kp.vk_bytes, msg, &bad_sig), "{} accepted tampered sig@{off}", prof.name);
            assert!(!verify_scalar_ref(&prof, &kp.vk_bytes, msg, &bad_sig), "{} ref accepted tampered sig@{off}", prof.name);
        }
    }
}
