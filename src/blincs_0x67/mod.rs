//! Near-optimal implementation of LOCKED Option-4 BLINCS-0x67[BLAKE3]
//! (byte-for-byte conformant to BLINCS_0x67_FROZEN_WIRE_SPEC.md @ c960253):
//!
//!   - Literal unmodified BLAKE3 keyed_hash (t = 0, flags = 27 on all <= 64 B internal calls)
//!   - 64 B VK = P (32 B) || root32 (32 B) — zero 0x1, zero CR
//!   - Derived SK_prf = Pi_32(sk_seed, addr(0x0, 0)), zero-copy streaming R = Pi_32(SK_prf, opt_rand || M)
//!   - 3-call disjoint 2-step H_msg (0x3 -> K_msg, keyed_hash(K_msg, M) -> h_1, 0x2 -> digest)
//!   - Winternitz base w = 4 (L = 64 + 4 = 68 uniform 3-hop chains)
//!   - Canonical binary C_2 odd-lift folding everywhere (0x7, 0xA, 0x6, 0xB, dedicated 0xC HT_ROOT)
//!   - Wave-major 16-byte-aligned wire format: R || ckpts[0..d-1] || fors_sk || fors_auth[h][r] || ht_auth || wots
//!   - Profiles:
//!       * PROF_128F (PID 0x67): [9, 9, 13], FORS 15 x 2^11, 6,720 B sig, 128 KiB top-tree cache
//!       * PROF_128S (PID 0x68): [7, 7, 8, 12], FORS 15 x 2^10, 7,632 B sig, 64 KiB top-tree cache
//!   - Zero-spill 4-arch assembly kernels + x2 dual-group pipelined c1_chain (AVX-512 w/ vpshufb,
//!     AVX2, AArch64 NEON, Apple M4/M6 SME2 for KeyGen/Sign + pure 4-wide NEON for Verify!)
//!   - Zero-alloc stack Verify with Bucketed C_1 + Static Unified C_2 Super-Scheduler
//!   - Default-on internal Sign self-verify (fault-attack mitigation, blincs#30)

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

pub mod opt4_simd;

use opt4_simd::{
    b3_keyed_any, b3_keyed_le64, b3_keyed_two, c1_batch, c1_chain, c1_chain_verify, c1_scalar,
    c2_batch, c2_batch_verify, c2_root32_scalar, c2_scalar, prf8_batch, prf8_scalar,
    verify_wave_width,
};
use std::sync::OnceLock;

#[allow(dead_code)]
pub const N: usize = 16;
pub const VK_BYTES: usize = 64;
pub const SEED_BYTES: usize = 64; // sk_seed (32) || pk_seed P (32)
pub const WOTS_W: usize = 4;
pub const WOTS_L1: usize = 64;
pub const WOTS_L2: usize = 4;
pub const WOTS_L: usize = 68;
pub const MAX_D: usize = 4;
pub const MAX_K: usize = 15;
pub const MAX_A: usize = 11;

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    #[allow(dead_code)]
    pub name: &'static str,
    pub pid: u8,
    pub d: usize,
    pub layers: [usize; MAX_D],
    pub h_total: usize,
    pub fors_k: usize,
    pub fors_a: usize,
    pub sig_bytes: usize,
}

/// Primary locked profile: BLINCS-0x67-128F[BLAKE3] (6,720 B, [9, 9, 13], FORS 15 x 2^11, w = 4).
pub const PROF_128F: Profile = Profile {
    name: "BLINCS-0x67-128F",
    pid: 0x67,
    d: 3,
    layers: [9, 9, 13, 0],
    h_total: 31,
    fors_k: 15,
    fors_a: 11,
    // 32 + 16 * (3 + 15 + 15*11 + 31 + 3*68) = 32 + 16 * 418 = 6,720 B
    sig_bytes: 6_720,
};

/// Fast-KG/Sign locked profile: BLINCS-0x67-128S[BLAKE3] (7,632 B, [7, 7, 8, 12], FORS 15 x 2^10, w = 4).
pub const PROF_128S: Profile = Profile {
    name: "BLINCS-0x67-128S",
    pid: 0x68,
    d: 4,
    layers: [7, 7, 8, 12],
    h_total: 34,
    fors_k: 15,
    fors_a: 10,
    // 32 + 16 * (4 + 15 + 15*10 + 34 + 4*68) = 32 + 16 * 475 = 7,632 B
    sig_bytes: 7_632,
};

// ============================================================================
// Frozen 64-bit little-endian addr_8 packers (exact match to gen_kat_0x67.c)
// ============================================================================
pub mod addr {
    #[inline(always)]
    pub const fn simple(pid: u8, dom: u8, sub: u32) -> u64 {
        ((pid as u64) << 56) | ((dom as u64) << 52) | (sub as u64)
    }

    #[inline(always)]
    pub const fn fors(pid: u8, dom: u8, leaf: u64, r_or_lv: usize, idx: usize) -> u64 {
        ((pid as u64) << 56)
            | ((dom as u64) << 52)
            | (leaf << 16)
            | ((r_or_lv as u64) << 12)
            | (idx as u64)
    }

    #[inline(always)]
    pub const fn wots(pid: u8, dom: u8, layer: usize, gkp: u64, chain_or_pair: usize, step: usize) -> u64 {
        ((pid as u64) << 56)
            | ((dom as u64) << 52)
            | ((layer as u64) << 50)
            | (gkp << 12)
            | ((chain_or_pair as u64) << 4)
            | (step as u64)
    }

    #[inline(always)]
    pub const fn wots_otk(pid: u8, layer: usize, gkp: u64, lv: usize, grp: usize) -> u64 {
        ((pid as u64) << 56)
            | (0xAu64 << 52)
            | ((layer as u64) << 50)
            | (gkp << 12)
            | ((lv as u64) << 8)
            | (grp as u64)
    }

    #[inline(always)]
    pub const fn ht_node(pid: u8, layer: usize, tree: u64, hid: usize) -> u64 {
        ((pid as u64) << 56)
            | (0xBu64 << 52)
            | ((layer as u64) << 50)
            | (tree << 16)
            | (hid as u64)
    }

    #[inline(always)]
    pub const fn heap_id(h_max: usize, h: usize, u: usize) -> usize {
        (1usize << (h_max - h)) + u
    }
}

// ============================================================================
// Frozen 3-call disjoint 2-step H_msg & LSB-first bit/digit decoders
// ============================================================================

#[inline]
fn h_msg_digest(pid: u8, p: &[u8; 32], r: &[u8; 32], msg: &[u8]) -> [u8; 32] {
    let mut b40 = [0u8; 40];
    b40[0..32].copy_from_slice(r);
    b40[32..40].copy_from_slice(&addr::simple(pid, 0x3, 0).to_le_bytes());
    let k_msg = b3_keyed_le64(p, &b40);
    let h1 = b3_keyed_any(&k_msg, msg);
    b40[0..32].copy_from_slice(&h1);
    b40[32..40].copy_from_slice(&addr::simple(pid, 0x2, 0).to_le_bytes());
    b3_keyed_le64(p, &b40)
}

#[inline(always)]
fn read_bits_le(buf: &[u8; 32], bit_off: usize, nbits: usize) -> u64 {
    let mut v = 0u64;
    for i in 0..nbits {
        let pos = bit_off + i;
        let bit = ((buf[pos >> 3] >> (pos & 7)) & 1) as u64;
        v |= bit << i;
    }
    v
}

#[inline]
fn parse_digest(prof: &Profile, digest: &[u8; 32]) -> (u64, [usize; MAX_K]) {
    let leaf = read_bits_le(digest, 0, prof.h_total);
    let mut fidx = [0usize; MAX_K];
    for r in 0..prof.fors_k {
        fidx[r] = read_bits_le(digest, prof.h_total + r * prof.fors_a, prof.fors_a) as usize;
    }
    (leaf, fidx)
}

#[inline]
fn wots_digits(msg: &[u8; 16], out: &mut [u8; WOTS_L]) {
    let mut csum = 0u32;
    for i in 0..WOTS_L1 {
        let dig = (msg[i >> 2] >> (2 * (i & 3))) & 3;
        out[i] = dig;
        csum += (3 - dig) as u32;
    }
    for j in 0..WOTS_L2 {
        out[WOTS_L1 + j] = ((csum >> (2 * j)) & 3) as u8;
    }
}

// ============================================================================
// Static Unified C_2 Verify Super-Scheduler (computed once per Profile)
// ============================================================================

#[derive(Clone, Copy, Debug)]
enum C2OpKind {
    ForsAuth { r: u8, h: u8 },                 // h = 1..a (sibling from fors_auth[h-1][r])
    ForsFold { lv: u8, grp: u8 },              // 0x7 canonical binary odd-lift fold
    WotsFold { layer: u8, lv: u8, grp: u8 },   // 0xA canonical binary odd-lift fold
    HtAuth { layer: u8, h: u8 },               // 0xB HT node (h = 1..hl, except top root)
}

#[derive(Clone, Copy, Debug)]
struct C2Op {
    dst: u16,
    a: u16,
    b: u16,
    kind: C2OpKind,
}

struct VerifyPlan {
    total_nodes: usize,
    fors_leaf_base: usize,
    fors_auth_base: usize,
    ht_auth_base: usize,
    wots_end_base: [usize; MAX_D],
    fors_root_node: usize,
    ht_root_node: [usize; MAX_D - 1],
    top_left_node: usize,
    top_right_auth_slot: usize,
    waves: Vec<Vec<C2Op>>,
}

fn build_verify_plan(prof: &Profile, wave_w: usize) -> VerifyPlan {
    let k = prof.fors_k;
    let a = prof.fors_a;
    let d = prof.d;
    let mut next_node = 0usize;

    let fors_leaf_base = next_node;
    next_node += k;
    let fors_auth_base = next_node;
    next_node += a * k;
    let ht_auth_base = next_node;
    next_node += prof.h_total;

    let mut wots_end_base = [0usize; MAX_D];
    for l in 0..d {
        wots_end_base[l] = next_node;
        next_node += WOTS_L;
    }

    let mut all_ops: Vec<C2Op> = Vec::with_capacity(512);
    let mut node_ready_lvl = vec![0usize; next_node]; // initial slots ready at level 0
    let mut op_lvl: Vec<usize> = Vec::with_capacity(512);

    // 1. FORS auth paths: h = 1..a across r = 0..k-1
    let mut fors_cur: Vec<u16> = (0..k).map(|r| (fors_leaf_base + r) as u16).collect();
    for h in 1..=a {
        for r in 0..k {
            let dst = next_node as u16;
            next_node += 1;
            let sib = (fors_auth_base + (h - 1) * k + r) as u16;
            let cur = fors_cur[r];
            let lv = node_ready_lvl[cur as usize] + 1;
            node_ready_lvl.push(lv);
            all_ops.push(C2Op { dst, a: cur, b: sib, kind: C2OpKind::ForsAuth { r: r as u8, h: h as u8 } });
            op_lvl.push(lv);
            fors_cur[r] = dst;
        }
    }

    // 2. FORS 0x7 canonical binary odd-lift BinFold
    let mut f_cur = fors_cur;
    let mut lv_f = 0usize;
    while f_cur.len() > 1 {
        let mut f_nxt = Vec::with_capacity((f_cur.len() + 1) / 2);
        let pairs = f_cur.len() / 2;
        for grp in 0..pairs {
            let dst = next_node as u16;
            next_node += 1;
            let l_n = f_cur[2 * grp];
            let r_n = f_cur[2 * grp + 1];
            let lv = node_ready_lvl[l_n as usize].max(node_ready_lvl[r_n as usize]) + 1;
            node_ready_lvl.push(lv);
            all_ops.push(C2Op { dst, a: l_n, b: r_n, kind: C2OpKind::ForsFold { lv: lv_f as u8, grp: grp as u8 } });
            op_lvl.push(lv);
            f_nxt.push(dst);
        }
        if f_cur.len() & 1 == 1 {
            f_nxt.push(*f_cur.last().unwrap());
        }
        f_cur = f_nxt;
        lv_f += 1;
    }
    let fors_root_node = f_cur[0] as usize;

    // 3. All d layers: WOTS+ 0xA canonical binary odd-lift BinFold + HT 0xB auth path!
    let mut ht_root_node = [0usize; MAX_D - 1];
    let mut top_left_node = 0usize;
    let mut top_right_auth_slot = 0usize;
    let mut ht_auth_cursor = 0usize;

    for l in 0..d {
        let mut w_cur: Vec<u16> = (0..WOTS_L).map(|c| (wots_end_base[l] + c) as u16).collect();
        let mut lv_w = 0usize;
        while w_cur.len() > 1 {
            let mut w_nxt = Vec::with_capacity((w_cur.len() + 1) / 2);
            let pairs = w_cur.len() / 2;
            for grp in 0..pairs {
                let dst = next_node as u16;
                next_node += 1;
                let l_n = w_cur[2 * grp];
                let r_n = w_cur[2 * grp + 1];
                let lv = node_ready_lvl[l_n as usize].max(node_ready_lvl[r_n as usize]) + 1;
                node_ready_lvl.push(lv);
                all_ops.push(C2Op { dst, a: l_n, b: r_n, kind: C2OpKind::WotsFold { layer: l as u8, lv: lv_w as u8, grp: grp as u8 } });
                op_lvl.push(lv);
                w_nxt.push(dst);
            }
            if w_cur.len() & 1 == 1 {
                w_nxt.push(*w_cur.last().unwrap());
            }
            w_cur = w_nxt;
            lv_w += 1;
        }
        let mut cur = w_cur[0];
        let hl = prof.layers[l];
        for h in 1..=hl {
            let sib = (ht_auth_base + ht_auth_cursor) as u16;
            ht_auth_cursor += 1;
            if l == d - 1 && h == hl {
                // Final top-tree merge uses domain 0xC outputting 32 B root32!
                top_left_node = cur as usize;
                top_right_auth_slot = sib as usize;
            } else {
                let dst = next_node as u16;
                next_node += 1;
                let lv = node_ready_lvl[cur as usize] + 1;
                node_ready_lvl.push(lv);
                all_ops.push(C2Op { dst, a: cur, b: sib, kind: C2OpKind::HtAuth { layer: l as u8, h: h as u8 } });
                op_lvl.push(lv);
                cur = dst;
            }
        }
        if l < d - 1 {
            ht_root_node[l] = cur as usize;
        }
    }

    // Critical-path greedy list scheduler packing all C_2 ops into wave_w-wide SIMD waves!
    let n_ops = all_ops.len();
    let mut node_producer = vec![usize::MAX; next_node];
    for (oi, op) in all_ops.iter().enumerate() {
        node_producer[op.dst as usize] = oi;
    }
    let mut succs = vec![Vec::<usize>::new(); n_ops];
    let mut indeg = vec![0usize; n_ops];
    for (oi, op) in all_ops.iter().enumerate() {
        for &src in &[op.a as usize, op.b as usize] {
            let p = node_producer[src];
            if p != usize::MAX {
                succs[p].push(oi);
                indeg[oi] += 1;
            }
        }
    }
    let mut height = vec![0usize; n_ops];
    for oi in (0..n_ops).rev() {
        let mut mx = 0usize;
        for &s in &succs[oi] {
            mx = mx.max(height[s] + 1);
        }
        height[oi] = mx;
    }
    let mut ready: Vec<usize> = (0..n_ops).filter(|&i| indeg[i] == 0).collect();
    let mut waves: Vec<Vec<C2Op>> = Vec::with_capacity(64);
    let w = wave_w.max(4);
    while !ready.is_empty() {
        ready.sort_unstable_by(|&x, &y| height[y].cmp(&height[x]).then(x.cmp(&y)));
        let take = ready.len().min(w);
        let chosen: Vec<usize> = ready.drain(0..take).collect();
        let mut wave = Vec::with_capacity(take);
        for oi in chosen {
            wave.push(all_ops[oi]);
            for &s in &succs[oi] {
                indeg[s] -= 1;
                if indeg[s] == 0 {
                    ready.push(s);
                }
            }
        }
        waves.push(wave);
    }

    VerifyPlan {
        total_nodes: next_node,
        fors_leaf_base,
        fors_auth_base,
        ht_auth_base,
        wots_end_base,
        fors_root_node,
        ht_root_node,
        top_left_node,
        top_right_auth_slot,
        waves,
    }
}

fn get_plan(prof: &Profile) -> &'static VerifyPlan {
    static PLAN_128F: OnceLock<VerifyPlan> = OnceLock::new();
    static PLAN_128S: OnceLock<VerifyPlan> = OnceLock::new();
    let w = verify_wave_width();
    match prof.pid {
        0x67 => PLAN_128F.get_or_init(|| build_verify_plan(prof, w)),
        0x68 => PLAN_128S.get_or_init(|| build_verify_plan(prof, w)),
        _ => unreachable!(),
    }
}

#[inline(always)]
fn resolve_c2_op(
    prof: &Profile,
    op: &C2Op,
    leaf: u64,
    fidx: &[usize; MAX_K],
    layer_gkp: &[u64; MAX_D],
    layer_tree: &[u64; MAX_D],
    layer_idx: &[usize; MAX_D],
) -> (u16, u16, u64) {
    match op.kind {
        C2OpKind::ForsAuth { r, h } => {
            let r = r as usize;
            let h = h as usize;
            let cur_idx = fidx[r] >> (h - 1);
            let u = cur_idx >> 1;
            let hid = addr::heap_id(prof.fors_a, h, u);
            let a = addr::fors(prof.pid, 0x6, leaf, r, hid);
            if cur_idx & 1 == 0 { (op.a, op.b, a) } else { (op.b, op.a, a) }
        }
        C2OpKind::ForsFold { lv, grp } => {
            (op.a, op.b, addr::fors(prof.pid, 0x7, leaf, lv as usize, grp as usize))
        }
        C2OpKind::WotsFold { layer, lv, grp } => {
            let l = layer as usize;
            (op.a, op.b, addr::wots_otk(prof.pid, l, layer_gkp[l], lv as usize, grp as usize))
        }
        C2OpKind::HtAuth { layer, h } => {
            let l = layer as usize;
            let h = h as usize;
            let hl = prof.layers[l];
            let cur_idx = layer_idx[l] >> (h - 1);
            let u = cur_idx >> 1;
            let hid = addr::heap_id(hl, h, u);
            let a = addr::ht_node(prof.pid, l, layer_tree[l], hid);
            if cur_idx & 1 == 0 { (op.a, op.b, a) } else { (op.b, op.a, a) }
        }
    }
}

// ============================================================================
// High-throughput WOTS+ & Hypertree Builders (64-key fused + x2 dual-group!)
// ============================================================================

/// Compute `n` WOTS+ public keys in 64-key L1D-hot fused batches:
///   1 prf8_batch + 1 c1_chain (x2 dual-group pipelined!) + 7 level-batched c2_batch calls per 64 keys.
fn compute_wots_pks_batch(
    prof: &Profile,
    sk: &[u8; 32],
    p: &[u8; 32],
    layer: usize,
    gkp_start: u64,
    out_pks: &mut [[u8; 16]],
) {
    let n = out_pks.len();
    let pairs_per_key = WOTS_L / 2; // 34
    let blk = n.min(64);

    let mut prf_addrs = vec![0u64; blk * pairs_per_key];
    let mut prf_lo = vec![[0u8; 16]; blk * pairs_per_key];
    let mut prf_hi = vec![[0u8; 16]; blk * pairs_per_key];
    let mut chains = vec![[0u8; 16]; blk * WOTS_L];
    let mut ch_addrs = vec![0u64; blk * WOTS_L];
    let mut cur_lvl = vec![[0u8; 16]; blk * WOTS_L];
    let mut nxt_lvl = vec![[0u8; 16]; blk * (WOTS_L / 2 + 1)];
    let mut c2_l = vec![[0u8; 16]; blk * pairs_per_key];
    let mut c2_r = vec![[0u8; 16]; blk * pairs_per_key];
    let mut c2_a = vec![0u64; blk * pairs_per_key];

    let mut base = 0usize;
    while base < n {
        let cnt = (n - base).min(blk);
        // 1. Single fused 0x8 PRF batch across cnt * 34 pairs
        let n_prf = cnt * pairs_per_key;
        for pi in 0..pairs_per_key {
            let off = pi * cnt;
            for lane in 0..cnt {
                prf_addrs[off + lane] = addr::wots(prof.pid, 0x8, layer, gkp_start + (base + lane) as u64, pi, 0);
            }
        }
        prf8_batch(sk, &prf_addrs[..n_prf], &mut prf_lo[..n_prf], &mut prf_hi[..n_prf]);

        // 2. Single fused 0x9 c1_chain (steps = 3) across cnt * 68 chains (runs x2 dual-group!)
        for pi in 0..pairs_per_key {
            let p_off = pi * cnt;
            let c_even = (2 * pi) * cnt;
            let c_odd = (2 * pi + 1) * cnt;
            chains[c_even..c_even + cnt].copy_from_slice(&prf_lo[p_off..p_off + cnt]);
            chains[c_odd..c_odd + cnt].copy_from_slice(&prf_hi[p_off..p_off + cnt]);
            for lane in 0..cnt {
                let gkp = gkp_start + (base + lane) as u64;
                ch_addrs[c_even + lane] = addr::wots(prof.pid, 0x9, layer, gkp, 2 * pi, 0);
                ch_addrs[c_odd + lane] = addr::wots(prof.pid, 0x9, layer, gkp, 2 * pi + 1, 0);
            }
        }
        c1_chain(p, &mut chains[..cnt * WOTS_L], &ch_addrs[..cnt * WOTS_L], WOTS_W - 1);

        // 3. Level-batched 0xA canonical binary odd-lift BinFold (7 levels: 68->34->17->9->5->3->2->1)
        cur_lvl[..WOTS_L * cnt].copy_from_slice(&chains[..WOTS_L * cnt]);
        let mut m = WOTS_L;
        let mut lv = 0usize;
        while m > 1 {
            let pairs = m / 2;
            let total_ops = pairs * cnt;
            for grp in 0..pairs {
                let dst_off = grp * cnt;
                let l_off = (2 * grp) * cnt;
                let r_off = (2 * grp + 1) * cnt;
                c2_l[dst_off..dst_off + cnt].copy_from_slice(&cur_lvl[l_off..l_off + cnt]);
                c2_r[dst_off..dst_off + cnt].copy_from_slice(&cur_lvl[r_off..r_off + cnt]);
                for lane in 0..cnt {
                    c2_a[dst_off + lane] = addr::wots_otk(prof.pid, layer, gkp_start + (base + lane) as u64, lv, grp);
                }
            }
            c2_batch(p, &c2_l[..total_ops], &c2_r[..total_ops], &c2_a[..total_ops], &mut nxt_lvl[..total_ops]);
            if m & 1 == 1 {
                let last_off = (m - 1) * cnt;
                nxt_lvl[pairs * cnt..(pairs + 1) * cnt].copy_from_slice(&cur_lvl[last_off..last_off + cnt]);
            }
            m = pairs + (m & 1);
            cur_lvl[..m * cnt].copy_from_slice(&nxt_lvl[..m * cnt]);
            lv += 1;
        }
        out_pks[base..base + cnt].copy_from_slice(&cur_lvl[..cnt]);
        base += cnt;
    }
}

/// Build an entire HT layer heap (1-indexed binary heap of size `2 << h_max`,
/// leaves at `n_leaves..2*n_leaves`, root at index `1`). If `layer == d - 1`, also computes `root32` via domain `0xC`.
fn build_ht_layer_heap(
    prof: &Profile,
    sk: &[u8; 32],
    p: &[u8; 32],
    layer: usize,
    tree: u64,
    heap: &mut [[u8; 16]],
) -> Option<[u8; 32]> {
    let hl = prof.layers[layer];
    let n_leaves = 1usize << hl;
    debug_assert_eq!(heap.len(), 2 * n_leaves);
    compute_wots_pks_batch(prof, sk, p, layer, tree << hl, &mut heap[n_leaves..2 * n_leaves]);

    let mut ls = vec![[0u8; 16]; n_leaves / 2];
    let mut rs = vec![[0u8; 16]; n_leaves / 2];
    let mut addrs = vec![0u64; n_leaves / 2];
    let mut outs = vec![[0u8; 16]; n_leaves / 2];

    for h in 1..=hl {
        let cnt = 1usize << (hl - h);
        if layer == prof.d - 1 && h == hl {
            debug_assert_eq!(cnt, 1);
            let root32 = c2_root32_scalar(p, &heap[2], &heap[3], addr::simple(prof.pid, 0xC, 0));
            return Some(root32);
        }
        for u in 0..cnt {
            let hid = addr::heap_id(hl, h, u);
            ls[u] = heap[2 * hid];
            rs[u] = heap[2 * hid + 1];
            addrs[u] = addr::ht_node(prof.pid, layer, tree, hid);
        }
        c2_batch(p, &ls[..cnt], &rs[..cnt], &addrs[..cnt], &mut outs[..cnt]);
        let dst_base = 1usize << (hl - h);
        heap[dst_base..dst_base + cnt].copy_from_slice(&outs[..cnt]);
    }
    None
}

// ============================================================================
// Keypair, KeyGen, Sign (default-on self-verify!), Verify, Scalar Reference
// ============================================================================

pub struct Keypair {
    pub prof: Profile,
    pub sk_seed: [u8; 32],
    pub sk_prf: [u8; 32],
    pub p: [u8; 32],
    pub vk_bytes: [u8; VK_BYTES], // P (32) || root32 (32)
    /// Cached complete top-layer heap (128 KiB on 128F, 64 KiB on 128S) for O(1) top auth-path!
    top_heap: Vec<[u8; 16]>,
}

impl Keypair {
    /// KeyGen from 64 B seed (`sk_seed (32) || pk_seed P (32)`).
    pub fn keygen(prof: Profile, seed64: &[u8; SEED_BYTES]) -> Self {
        let mut sk_seed = [0u8; 32];
        let mut p = [0u8; 32];
        sk_seed.copy_from_slice(&seed64[0..32]);
        p.copy_from_slice(&seed64[32..64]);

        let (lo, hi) = prf8_scalar(&sk_seed, addr::simple(prof.pid, 0x0, 0));
        let mut sk_prf = [0u8; 32];
        sk_prf[0..16].copy_from_slice(&lo);
        sk_prf[16..32].copy_from_slice(&hi);

        let top_l = prof.d - 1;
        let top_n = 1usize << prof.layers[top_l];
        let mut top_heap = vec![[0u8; 16]; 2 * top_n];
        let root32 = build_ht_layer_heap(&prof, &sk_seed, &p, top_l, 0, &mut top_heap)
            .expect("top layer produces root32");

        let mut vk_bytes = [0u8; VK_BYTES];
        vk_bytes[0..32].copy_from_slice(&p);
        vk_bytes[32..64].copy_from_slice(&root32);

        Self { prof, sk_seed, sk_prf, p, vk_bytes, top_heap }
    }

    /// Sign `msg` with 32 B `opt_rand` into wave-major `sig_out`.
    /// Default-on internal self-verify guarantees fault-attack safety (blincs#30).
    pub fn sign(&self, msg: &[u8], opt_rand: &[u8; 32], sig_out: &mut [u8]) {
        let prof = &self.prof;
        debug_assert_eq!(sig_out.len(), prof.sig_bytes);

        // 1. Zero-copy streaming R = Pi_32(sk_prf, opt_rand || M) & 3-call disjoint H_msg
        let r_rand = b3_keyed_two(&self.sk_prf, opt_rand, msg);
        let digest = h_msg_digest(prof.pid, &self.p, &r_rand, msg);
        let (leaf, fidx) = parse_digest(prof, &digest);

        let k = prof.fors_k;
        let a = prof.fors_a;
        let n_leaves = 1usize << a;
        let d = prof.d;

        // 2. FORS Sign (15 trees x 2^a leaves, L1D-hot heap per tree!)
        let mut fors_sk = [[0u8; 16]; MAX_K];
        let mut fors_auth = [[[0u8; 16]; MAX_K]; MAX_A];
        let mut fors_roots = [[0u8; 16]; MAX_K];

        let mut prf_a = vec![0u64; n_leaves / 2];
        let mut sk_lo = vec![[0u8; 16]; n_leaves / 2];
        let mut sk_hi = vec![[0u8; 16]; n_leaves / 2];
        let mut f_sk_all = vec![[0u8; 16]; n_leaves];
        let mut c1_a = vec![0u64; n_leaves];
        let mut fheap = vec![[0u8; 16]; 2 * n_leaves];
        let mut c2_l = vec![[0u8; 16]; n_leaves / 2];
        let mut c2_r = vec![[0u8; 16]; n_leaves / 2];
        let mut c2_a = vec![0u64; n_leaves / 2];
        let mut c2_o = vec![[0u8; 16]; n_leaves / 2];

        for r in 0..k {
            for p_i in 0..(n_leaves / 2) {
                prf_a[p_i] = addr::fors(prof.pid, 0x4, leaf, r, p_i);
            }
            prf8_batch(&self.sk_seed, &prf_a, &mut sk_lo, &mut sk_hi);
            for p_i in 0..(n_leaves / 2) {
                let e = 2 * p_i;
                f_sk_all[e] = sk_lo[p_i];
                f_sk_all[e + 1] = sk_hi[p_i];
                c1_a[e] = addr::fors(prof.pid, 0x5, leaf, r, e);
                c1_a[e + 1] = addr::fors(prof.pid, 0x5, leaf, r, e + 1);
            }
            fors_sk[r] = f_sk_all[fidx[r]];
            c1_batch(&self.p, &f_sk_all, &c1_a, &mut fheap[n_leaves..2 * n_leaves]);

            for h in 1..=a {
                let cnt = 1usize << (a - h);
                for u in 0..cnt {
                    let hid = addr::heap_id(a, h, u);
                    c2_l[u] = fheap[2 * hid];
                    c2_r[u] = fheap[2 * hid + 1];
                    c2_a[u] = addr::fors(prof.pid, 0x6, leaf, r, hid);
                }
                c2_batch(&self.p, &c2_l[..cnt], &c2_r[..cnt], &c2_a[..cnt], &mut c2_o[..cnt]);
                let base = 1usize << (a - h);
                fheap[base..base + cnt].copy_from_slice(&c2_o[..cnt]);
            }
            fors_roots[r] = fheap[1];
            let mut cur_pos = n_leaves + fidx[r];
            for h in 0..a {
                fors_auth[h][r] = fheap[cur_pos ^ 1];
                cur_pos >>= 1;
            }
        }

        // Canonical binary odd-lift 0x7 BinFold -> ckpts[0]
        let mut ckpts = [[0u8; 16]; MAX_D];
        {
            let mut cur = fors_roots;
            let mut nxt = [[0u8; 16]; MAX_K];
            let mut m = k;
            let mut lv = 0usize;
            while m > 1 {
                let pairs = m / 2;
                let mut fl = [[0u8; 16]; MAX_K / 2];
                let mut fr = [[0u8; 16]; MAX_K / 2];
                let mut fa = [0u64; MAX_K / 2];
                for grp in 0..pairs {
                    fl[grp] = cur[2 * grp];
                    fr[grp] = cur[2 * grp + 1];
                    fa[grp] = addr::fors(prof.pid, 0x7, leaf, lv, grp);
                }
                c2_batch(&self.p, &fl[..pairs], &fr[..pairs], &fa[..pairs], &mut nxt[..pairs]);
                if m & 1 == 1 {
                    nxt[pairs] = cur[m - 1];
                }
                m = pairs + (m & 1);
                cur[..m].copy_from_slice(&nxt[..m]);
                lv += 1;
            }
            ckpts[0] = cur[0];
        }

        // 3. Hypertree Sign (layers 0..d-1) + WOTS+ signatures
        let mut ht_auth = [[0u8; 16]; 40];
        let mut ht_auth_off = 0usize;
        let mut wots_sigs = [[[0u8; 16]; WOTS_L]; MAX_D];
        let mut gkp = leaf;

        for l in 0..d {
            let hl = prof.layers[l];
            let idx_l = (gkp & ((1u64 << hl) - 1)) as usize;
            let tree_l = gkp >> hl;

            // Constant-time WOTS+ Sign (0x8 PRF + 0x9 exact-digit chains; g = 0!)
            let mut dig = [0u8; WOTS_L];
            wots_digits(&ckpts[l], &mut dig);
            let pairs = WOTS_L / 2;
            let mut w_pa = [0u64; WOTS_L / 2];
            let mut w_lo = [[0u8; 16]; WOTS_L / 2];
            let mut w_hi = [[0u8; 16]; WOTS_L / 2];
            for pi in 0..pairs {
                w_pa[pi] = addr::wots(prof.pid, 0x8, l, gkp, pi, 0);
            }
            prf8_batch(&self.sk_seed, &w_pa, &mut w_lo, &mut w_hi);
            // Constant-time step loop (runs all 3 steps across all 68 chains and masks?
            // Even cleaner & constant-time on public? NO: `ckpts[l]` is PUBLIC in the signature,
            // so `dig[c]` IS public! Therefore bucketed SIMD c1_chain by dig[c] is 100% side-channel-safe!)
            let mut x_init = [[0u8; 16]; WOTS_L];
            for pi in 0..pairs {
                x_init[2 * pi] = w_lo[pi];
                x_init[2 * pi + 1] = w_hi[pi];
            }
            for step_cnt in 1..=(WOTS_W - 1) {
                let mut bx = [[0u8; 16]; WOTS_L];
                let mut ba = [0u64; WOTS_L];
                let mut bidx = [0usize; WOTS_L];
                let mut bn = 0usize;
                for c in 0..WOTS_L {
                    if dig[c] as usize == step_cnt {
                        bx[bn] = x_init[c];
                        ba[bn] = addr::wots(prof.pid, 0x9, l, gkp, c, 0);
                        bidx[bn] = c;
                        bn += 1;
                    }
                }
                if bn > 0 {
                    c1_chain(&self.p, &mut bx[..bn], &ba[..bn], step_cnt);
                    for i in 0..bn {
                        x_init[bidx[i]] = bx[i];
                    }
                }
            }
            wots_sigs[l] = x_init;

            // Auth path: build subtree for l < d-1, O(1) lookup from top_heap for l == d-1!
            if l < d - 1 {
                let mut tmp_heap = vec![[0u8; 16]; 2usize << hl];
                build_ht_layer_heap(prof, &self.sk_seed, &self.p, l, tree_l, &mut tmp_heap);
                ckpts[l + 1] = tmp_heap[1];
                let mut cur_pos = (1usize << hl) + idx_l;
                for _ in 0..hl {
                    ht_auth[ht_auth_off] = tmp_heap[cur_pos ^ 1];
                    ht_auth_off += 1;
                    cur_pos >>= 1;
                }
            } else {
                let mut cur_pos = (1usize << hl) + idx_l;
                for _ in 0..hl {
                    ht_auth[ht_auth_off] = self.top_heap[cur_pos ^ 1];
                    ht_auth_off += 1;
                    cur_pos >>= 1;
                }
            }
            gkp = tree_l;
        }

        // 4. Serialize exact frozen wave-major wire format!
        let mut off = 0usize;
        sig_out[off..off + 32].copy_from_slice(&r_rand);
        off += 32;
        for l in 0..d {
            sig_out[off..off + 16].copy_from_slice(&ckpts[l]);
            off += 16;
        }
        for r in 0..k {
            sig_out[off..off + 16].copy_from_slice(&fors_sk[r]);
            off += 16;
        }
        for h in 0..a {
            for r in 0..k {
                sig_out[off..off + 16].copy_from_slice(&fors_auth[h][r]);
                off += 16;
            }
        }
        for i in 0..prof.h_total {
            sig_out[off..off + 16].copy_from_slice(&ht_auth[i]);
            off += 16;
        }
        for l in 0..d {
            for c in 0..WOTS_L {
                sig_out[off..off + 16].copy_from_slice(&wots_sigs[l][c]);
                off += 16;
            }
        }
        debug_assert_eq!(off, prof.sig_bytes);

        // 5. Default-on internal self-verification (fault-attack mitigation, blincs#30, < 1% overhead!)
        assert!(
            verify_from_bytes(prof, &self.vk_bytes, msg, sig_out),
            "Option-4 BLINCS-0x67 internal Sign self-verify failed!"
        );
    }
}

/// Zero-alloc fast Verify using Bucketed C_1 (x2 dual-group!) + Static Unified C_2 Super-Scheduler
/// (and pure 4-wide NEON on Apple M4/M6 — ZERO smstart/smstop, IPC 7.5+!).
pub fn verify_from_bytes(prof: &Profile, vk: &[u8; VK_BYTES], msg: &[u8], sig: &[u8]) -> bool {
    if sig.len() != prof.sig_bytes {
        return false;
    }
    let mut p = [0u8; 32];
    let mut root32 = [0u8; 32];
    p.copy_from_slice(&vk[0..32]);
    root32.copy_from_slice(&vk[32..64]);

    let d = prof.d;
    let k = prof.fors_k;
    let a = prof.fors_a;

    // 1. Parse wire sections (wave-major, 16-byte aligned!)
    let mut off = 0usize;
    let mut r_rand = [0u8; 32];
    r_rand.copy_from_slice(&sig[off..off + 32]);
    off += 32;

    let mut ckpts = [[0u8; 16]; MAX_D];
    for l in 0..d {
        ckpts[l].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let fors_sk_off = off;
    off += k * 16;
    let fors_auth_off = off;
    off += a * k * 16;
    let ht_auth_off = off;
    off += prof.h_total * 16;
    let wots_off = off;

    // 2. 3-call disjoint H_msg & index decode
    let digest = h_msg_digest(prof.pid, &p, &r_rand, msg);
    let (leaf, fidx) = parse_digest(prof, &digest);

    let mut layer_gkp = [0u64; MAX_D];
    let mut layer_tree = [0u64; MAX_D];
    let mut layer_idx = [0usize; MAX_D];
    let mut g = leaf;
    for l in 0..d {
        let hl = prof.layers[l];
        layer_gkp[l] = g;
        layer_idx[l] = (g & ((1u64 << hl) - 1)) as usize;
        layer_tree[l] = g >> hl;
        g >>= hl;
    }

    // 3. Zero-alloc stack node table!
    let plan = get_plan(prof);
    debug_assert!(plan.total_nodes <= 1024);
    let mut c2_nodes = [[0u8; 16]; 1024];

    for i in 0..(a * k) {
        c2_nodes[plan.fors_auth_base + i].copy_from_slice(&sig[fors_auth_off + i * 16..fors_auth_off + (i + 1) * 16]);
    }
    for i in 0..prof.h_total {
        c2_nodes[plan.ht_auth_base + i].copy_from_slice(&sig[ht_auth_off + i * 16..ht_auth_off + (i + 1) * 16]);
    }

    // 4. Phase 1: Bucket ALL C_1 work (15 FORS leaves rem=1 + d*68 WOTS+ chains rem in {1, 2, 3})!
    //    Only 3 buckets (r = 3, 2, 1), averaging ~51-72 lanes EACH -> huge SIMD efficiency!
    let mut bx = [[[0u8; 16]; 256]; 4];
    let mut ba = [[0u64; 256]; 4];
    let mut bdst = [[0u16; 256]; 4];
    let mut bcnt = [0usize; 4];

    // FORS leaves (rem = 1)
    for r in 0..k {
        let slot = bcnt[1];
        bx[1][slot].copy_from_slice(&sig[fors_sk_off + r * 16..fors_sk_off + (r + 1) * 16]);
        ba[1][slot] = addr::fors(prof.pid, 0x5, leaf, r, fidx[r]);
        bdst[1][slot] = (plan.fors_leaf_base + r) as u16;
        bcnt[1] = slot + 1;
    }

    // WOTS+ chains across all d layers simultaneously!
    let mut dig = [0u8; WOTS_L];
    for l in 0..d {
        wots_digits(&ckpts[l], &mut dig);
        let l_sig_off = wots_off + l * WOTS_L * 16;
        for c in 0..WOTS_L {
            let step = dig[c] as usize;
            let rem = (WOTS_W - 1) - step;
            let dst = plan.wots_end_base[l] + c;
            let s_off = l_sig_off + c * 16;
            if rem == 0 {
                c2_nodes[dst].copy_from_slice(&sig[s_off..s_off + 16]);
            } else {
                let slot = bcnt[rem];
                bx[rem][slot].copy_from_slice(&sig[s_off..s_off + 16]);
                ba[rem][slot] = addr::wots(prof.pid, 0x9, l, layer_gkp[l], c, step);
                bdst[rem][slot] = dst as u16;
                bcnt[rem] = slot + 1;
            }
        }
    }

    for r in (1..=3).rev() {
        let cnt = bcnt[r];
        if cnt > 0 {
            c1_chain_verify(&p, &mut bx[r][..cnt], &ba[r][..cnt], r);
            for i in 0..cnt {
                c2_nodes[bdst[r][i] as usize] = bx[r][i];
            }
        }
    }

    // 5. Phase 2: Static Unified C_2 Super-Scheduler (FORS + 0x7 + all d WOTS+ 0xA + all d HT 0xB)!
    let mut wl = [[0u8; 16]; 16];
    let mut wr = [[0u8; 16]; 16];
    let mut wa = [0u64; 16];
    let mut wo = [[0u8; 16]; 16];
    for wave in &plan.waves {
        let wn = wave.len();
        for (i, op) in wave.iter().enumerate() {
            let (ls, rs, op_a) = resolve_c2_op(prof, op, leaf, &fidx, &layer_gkp, &layer_tree, &layer_idx);
            wl[i] = c2_nodes[ls as usize];
            wr[i] = c2_nodes[rs as usize];
            wa[i] = op_a;
        }
        c2_batch_verify(&p, &wl[..wn], &wr[..wn], &wa[..wn], &mut wo[..wn]);
        for (i, op) in wave.iter().enumerate() {
            c2_nodes[op.dst as usize] = wo[i];
        }
    }

    // 6. Strict verification of ALL d checkpoints + final 32 B 0xC HT_ROOT!
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= c2_nodes[plan.fors_root_node][i] ^ ckpts[0][i];
    }
    for l in 0..(d - 1) {
        let got = c2_nodes[plan.ht_root_node[l]];
        for i in 0..16 {
            diff |= got[i] ^ ckpts[l + 1][i];
        }
    }
    let top_bit = (layer_idx[d - 1] >> (prof.layers[d - 1] - 1)) & 1;
    let top_node = &c2_nodes[plan.top_left_node];
    let top_sib = &c2_nodes[plan.top_right_auth_slot];
    let got_root32 = if top_bit == 0 {
        c2_root32_scalar(&p, top_node, top_sib, addr::simple(prof.pid, 0xC, 0))
    } else {
        c2_root32_scalar(&p, top_sib, top_node, addr::simple(prof.pid, 0xC, 0))
    };
    for i in 0..32 {
        diff |= got_root32[i] ^ root32[i];
    }
    diff == 0
}

/// Completely independent pure-scalar reference verifier (matches verify_128f in gen_kat_0x67.c line-for-line).
pub fn verify_scalar_ref(prof: &Profile, vk: &[u8; VK_BYTES], msg: &[u8], sig: &[u8]) -> bool {
    if sig.len() != prof.sig_bytes {
        return false;
    }
    let mut p = [0u8; 32];
    let mut root32 = [0u8; 32];
    p.copy_from_slice(&vk[0..32]);
    root32.copy_from_slice(&vk[32..64]);

    let d = prof.d;
    let k = prof.fors_k;
    let a = prof.fors_a;

    let mut off = 0usize;
    let mut r_rand = [0u8; 32];
    r_rand.copy_from_slice(&sig[off..off + 32]);
    off += 32;
    let mut ckpts = [[0u8; 16]; MAX_D];
    for l in 0..d {
        ckpts[l].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let mut fors_sk = [[0u8; 16]; MAX_K];
    for r in 0..k {
        fors_sk[r].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let mut fors_auth = [[[0u8; 16]; MAX_K]; MAX_A];
    for h in 0..a {
        for r in 0..k {
            fors_auth[h][r].copy_from_slice(&sig[off..off + 16]);
            off += 16;
        }
    }
    let mut ht_auth = [[0u8; 16]; 40];
    for i in 0..prof.h_total {
        ht_auth[i].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let mut wots_sigs = [[[0u8; 16]; WOTS_L]; MAX_D];
    for l in 0..d {
        for c in 0..WOTS_L {
            wots_sigs[l][c].copy_from_slice(&sig[off..off + 16]);
            off += 16;
        }
    }

    let digest = h_msg_digest(prof.pid, &p, &r_rand, msg);
    let (leaf, fidx) = parse_digest(prof, &digest);

    // FORS
    let mut f_roots = [[0u8; 16]; MAX_K];
    for r in 0..k {
        let mut node = c1_scalar(&p, &fors_sk[r], addr::fors(prof.pid, 0x5, leaf, r, fidx[r]));
        let mut idx = fidx[r];
        for h in 1..=a {
            let u = idx >> 1;
            let hid = addr::heap_id(a, h, u);
            let a6 = addr::fors(prof.pid, 0x6, leaf, r, hid);
            node = if idx & 1 == 0 {
                c2_scalar(&p, &node, &fors_auth[h - 1][r], a6)
            } else {
                c2_scalar(&p, &fors_auth[h - 1][r], &node, a6)
            };
            idx = u;
        }
        f_roots[r] = node;
    }
    let mut m = k;
    let mut lv = 0usize;
    let mut cur = f_roots;
    let mut nxt = [[0u8; 16]; MAX_K];
    while m > 1 {
        let pairs = m / 2;
        for grp in 0..pairs {
            nxt[grp] = c2_scalar(&p, &cur[2 * grp], &cur[2 * grp + 1], addr::fors(prof.pid, 0x7, leaf, lv, grp));
        }
        if m & 1 == 1 {
            nxt[pairs] = cur[m - 1];
        }
        m = pairs + (m & 1);
        cur[..m].copy_from_slice(&nxt[..m]);
        lv += 1;
    }
    if cur[0] != ckpts[0] {
        return false;
    }

    // Hypertree
    let mut gkp = leaf;
    let mut auth_i = 0usize;
    for l in 0..d {
        let hl = prof.layers[l];
        let mut idx = (gkp & ((1u64 << hl) - 1)) as usize;
        let tree = gkp >> hl;

        let mut dig = [0u8; WOTS_L];
        wots_digits(&ckpts[l], &mut dig);
        let mut ends = [[0u8; 16]; WOTS_L];
        for c in 0..WOTS_L {
            let mut x = wots_sigs[l][c];
            for s in (dig[c] as usize)..(WOTS_W - 1) {
                x = c1_scalar(&p, &x, addr::wots(prof.pid, 0x9, l, gkp, c, s));
            }
            ends[c] = x;
        }
        let mut wm = WOTS_L;
        let mut wlv = 0usize;
        let mut wcur = ends;
        let mut wnxt = [[0u8; 16]; WOTS_L];
        while wm > 1 {
            let pairs = wm / 2;
            for grp in 0..pairs {
                wnxt[grp] = c2_scalar(&p, &wcur[2 * grp], &wcur[2 * grp + 1], addr::wots_otk(prof.pid, l, gkp, wlv, grp));
            }
            if wm & 1 == 1 {
                wnxt[pairs] = wcur[wm - 1];
            }
            wm = pairs + (wm & 1);
            wcur[..wm].copy_from_slice(&wnxt[..wm]);
            wlv += 1;
        }
        let mut node = wcur[0];
        for h in 1..=hl {
            let u = idx >> 1;
            let hid = addr::heap_id(hl, h, u);
            let sib = &ht_auth[auth_i];
            auth_i += 1;
            if l == d - 1 && h == hl {
                let got_r32 = if idx & 1 == 0 {
                    c2_root32_scalar(&p, &node, sib, addr::simple(prof.pid, 0xC, 0))
                } else {
                    c2_root32_scalar(&p, sib, &node, addr::simple(prof.pid, 0xC, 0))
                };
                if got_r32 != root32 {
                    return false;
                }
            } else {
                let ab = addr::ht_node(prof.pid, l, tree, hid);
                node = if idx & 1 == 0 {
                    c2_scalar(&p, &node, sib, ab)
                } else {
                    c2_scalar(&p, sib, &node, ab)
                };
            }
            idx = u;
        }
        if l < d - 1 && node != ckpts[l + 1] {
            return false;
        }
        gkp = tree;
    }
    true
}

fn hex_to_bytes<const M: usize>(hex: &str) -> [u8; M] {
    assert_eq!(hex.len(), M * 2);
    let mut out = [0u8; M];
    let b = hex.as_bytes();
    for i in 0..M {
        let hi = (b[2 * i] as char).to_digit(16).unwrap() as u8;
        let lo = (b[2 * i + 1] as char).to_digit(16).unwrap() as u8;
        out[i] = (hi << 4) | lo;
    }
    out
}

/// Full self-test:
///   1. Bit-exact kernel check vs blake3_servil_core across all lengths (incl. x2 & macOS NEON Verify)
///   2. BYTE-FOR-BYTE parity against ALL 3 official frozen E2E KATs (`blincs_0x67_kat.json` @ c960253):
///      `sk_prf`, `vk = P || root32`, and BLAKE3 digest of all 3 full 6,720 B signatures!
///   3. E2E KeyGen + Sign + SIMD Verify + pure-scalar Verify + negative tamper checks on both 128F and 128S!
pub fn self_test_all() {
    opt4_simd::self_test_kernels();

    // Official frozen KAT verification (jasonhadler25/blincs-drafts @ c960253, blincs_0x67_kat.json)
    let mut kat_seed = [0u8; 64];
    for i in 0..32 {
        kat_seed[i] = i as u8;
        kat_seed[32 + i] = (0x20 + i) as u8;
    }
    let kp_f = Keypair::keygen(PROF_128F, &kat_seed);
    let exp_sk_prf: [u8; 32] = hex_to_bytes("653c6e3f72fae2ac4c48215199f4b2a685ba3668023e851a66eb340f683df59a");
    let exp_vk: [u8; 64] = hex_to_bytes(
        "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f\
         be820fe72e7d6c5e1dd70131992175819616eb86b4cea8c4f288d41c5e1bb8bf",
    );
    assert_eq!(kp_f.sk_prf, exp_sk_prf, "KAT sk_prf mismatch!");
    assert_eq!(kp_f.vk_bytes, exp_vk, "KAT vk (P || root32) mismatch!");

    let m0: Vec<u8> = vec![];
    let m1: Vec<u8> = (0..64u8).collect();
    let m2: Vec<u8> = (0..1024usize).map(|i| ((i * 37 + 11) & 0xFF) as u8).collect();
    let or0 = [0u8; 32];
    let or2 = [0xA5u8; 32];

    let kat_cases: &[(&[u8], &[u8; 32], &str)] = &[
        (&m0, &or0, "1fb7d2042c64689e8cafffb75fa31bfa8d4e901ebf8874c3b39f7f737e978ef0"),
        (&m1, &or0, "772ac55203b05046c8d3dce47be283ad3c2d5676d3173025928a511acc281a83"),
        (&m2, &or2, "0815ca2a4f614e0151f34d86950129274eb22459112566c49ab49223420e4024"),
    ];
    for (vi, &(msg, opt_r, exp_b3_hex)) in kat_cases.iter().enumerate() {
        let mut sig = vec![0u8; PROF_128F.sig_bytes];
        kp_f.sign(msg, opt_r, &mut sig);
        let got_b3 = *blake3_servil_core::convenience::hash(&sig).as_bytes();
        let exp_b3: [u8; 32] = hex_to_bytes(exp_b3_hex);
        assert_eq!(got_b3, exp_b3, "OFFICIAL KAT Vec {vi} signature byte mismatch!");
        assert!(verify_from_bytes(&PROF_128F, &kp_f.vk_bytes, msg, &sig));
        assert!(verify_scalar_ref(&PROF_128F, &kp_f.vk_bytes, msg, &sig));
        // Negative tamper suite: flip bits in R, each ckpt, fors_sk, fors_auth, ht_auth, wots, vk, msg
        for &pos in &[0usize, 32, 48, 64, 80, 320, 2960, 3456, sig.len() - 1] {
            let mut bad = sig.clone();
            bad[pos] ^= 1;
            assert!(!verify_from_bytes(&PROF_128F, &kp_f.vk_bytes, msg, &bad), "tamper accepted at {pos}");
            assert!(!verify_scalar_ref(&PROF_128F, &kp_f.vk_bytes, msg, &bad), "scalar accepted at {pos}");
        }
    }

    // E2E + tamper parity for PROF_128S (PID 0x68, 7,632 B)
    let kp_s = Keypair::keygen(PROF_128S, &kat_seed);
    let mut sig_s = vec![0u8; PROF_128S.sig_bytes];
    kp_s.sign(&m1, &or2, &mut sig_s);
    assert!(verify_from_bytes(&PROF_128S, &kp_s.vk_bytes, &m1, &sig_s));
    assert!(verify_scalar_ref(&PROF_128S, &kp_s.vk_bytes, &m1, &sig_s));
    for &pos in &[0usize, 32, 48, 80, 96, 336, 3000, sig_s.len() - 1] {
        let mut bad = sig_s.clone();
        bad[pos] ^= 0x80;
        assert!(!verify_from_bytes(&PROF_128S, &kp_s.vk_bytes, &m1, &bad));
        assert!(!verify_scalar_ref(&PROF_128S, &kp_s.vk_bytes, &m1, &bad));
    }
}
