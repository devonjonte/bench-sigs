//! Real-silicon A/B optimization harness for `BLINCS-128` (`PID = 0x63`),
//! 100% byte-exact against `blincs_0x63::Signet` and `blincs_verify_0x63::SignetId`.

use blake3_servil_core::{Hash, Mode, OutputReader, convenience, throughput::TreeHasher};

const PID: u8 = 0x63;
const PID_SHIFTED: u64 = (PID as u64) << 46;
const N: usize = 16;
const SALT_LEN: usize = 32;
const PK_SEED_LEN: usize = 24;
const FORS_K: usize = 16;
const FORS_A: usize = 10;
const FORS_T: usize = 1 << FORS_A;
const FORS_MASK: u16 = (FORS_T as u16) - 1;
const H_L0: usize = 7;
const H_L1: usize = 8;
const H_L2: usize = 16;
const TOP_LOW_H: usize = 8;
const HT_LAYERS: usize = 3;
const L2_LEAVES: usize = 1 << H_L2;
const HOST_TOP_SLOTS: usize = L2_LEAVES;
const HYPER_MASK: u32 = (1u32 << 31) - 1;
const GRIND_F_MASK: u16 = 0xFF;
const WOTS_LEN: usize = 64;
const WOTS_STEPS: u8 = 3;
const WOTS_SIGMA: u16 = 72;
const CTR_W_LIMIT: u32 = 1 << 21;
const CKPT_COUNT: usize = 4;
const WOTS_LAYER_LEN: usize = WOTS_LEN * N;
const WIRE_SALT_OFF: usize = 0;
const WIRE_PK_SEED_OFF: usize = 32;
const WIRE_CTR_F_OFF: usize = 56;
const WIRE_CTR_W_OFF: usize = 60;
const WIRE_CKPTS_OFF: usize = 72;
const WIRE_FORS_LEAVES_OFF: usize = 136;
const WIRE_WOTS_OFF: usize = 392;
const WIRE_MERKLE_OFF: usize = 3464;
pub const IMPRINT_LEN: usize = 6520;

const DOM_K_V: u64 = 0x1;
const DOM_K_1: u64 = 0x2;
const DOM_H_SUBSET: u64 = 0x3;
const DOM_FORS_PRF: u64 = 0x4;
const DOM_FORS_LEAF: u64 = 0x5;
const DOM_FORS_NODE: u64 = 0x6;
const DOM_H_COMMIT: u64 = 0x7;
const DOM_WOTS_PRF: u64 = 0x8;
const DOM_WOTS_CHAIN: u64 = 0x9;
const DOM_WOTS_OTK: u64 = 0xA;
const DOM_HT_NODE: u64 = 0xB;
const DOM_H_WOTS: u64 = 0xC;
const DOM_KDF_SALT: u64 = 0xD;

const CTX_SECRET_SEED: &str = "BLINCS-BLAKE3-q1e9-128-w4c72-f16a10-t4-7-8-16 secret seed";
const CTX_PUBLIC_SEED: &str = "BLINCS-BLAKE3-q1e9-128-w4c72-f16a10-t4-7-8-16 public seed";

#[inline(always)] const fn t_k_v() -> u64 { (DOM_K_V << 54) | PID_SHIFTED }
#[inline(always)] const fn t_k_1() -> u64 { (DOM_K_1 << 54) | PID_SHIFTED }
#[inline(always)] const fn t_h_subset(ctr_f: u32) -> u64 { (DOM_H_SUBSET << 54) | PID_SHIFTED | (ctr_f as u64) }
#[inline(always)] const fn t_fors_prf(j: u32, quad: u16) -> u64 { (DOM_FORS_PRF << 54) | PID_SHIFTED | ((j as u64) << 12) | (quad as u64) }
#[inline(always)] const fn t_fors_leaf(j: u32, leaf: u16) -> u64 { (DOM_FORS_LEAF << 54) | ((j as u64) << 14) | (leaf as u64) }
#[inline(always)] const fn t_fors_node(j: u32, h: u8, u: u16) -> u64 { (DOM_FORS_NODE << 54) | ((j as u64) << 17) | ((h as u64) << 13) | (u as u64) }
#[inline(always)] const fn t_h_commit(j: u32, lvl: u8, q: u8) -> u64 { (DOM_H_COMMIT << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64) }
#[inline(always)] const fn t_wots_prf(layer: u8, gi: u32, quad: u8) -> u64 { (DOM_WOTS_PRF << 54) | PID_SHIFTED | ((layer as u64) << 35) | ((gi as u64) << 4) | (quad as u64) }
#[inline(always)] const fn t_wots_chain(layer: u8, gi: u32, c: u8, step: u8) -> u64 { (DOM_WOTS_CHAIN << 54) | ((layer as u64) << 39) | ((gi as u64) << 8) | ((c as u64) << 2) | (step as u64) }
#[inline(always)] const fn t_wots_otk(layer: u8, gi: u32, lvl: u8, q: u8) -> u64 { (DOM_WOTS_OTK << 54) | ((layer as u64) << 37) | ((gi as u64) << 6) | ((lvl as u64) << 4) | (q as u64) }
#[inline(always)] const fn t_ht_node(layer: u8, tree: u32, h: u8, u: u16) -> u64 { (DOM_HT_NODE << 54) | ((layer as u64) << 44) | ((tree as u64) << 20) | ((h as u64) << 15) | (u as u64) }
#[inline(always)] const fn t_h_wots(layer: u8, gi: u32, ctr_w: u32) -> u64 { (DOM_H_WOTS << 54) | ((layer as u64) << 52) | ((gi as u64) << 21) | (ctr_w as u64) }
#[inline(always)] const fn t_kdf_salt() -> u64 { (DOM_KDF_SALT << 54) | PID_SHIFTED }

#[inline(always)]
const fn top_heap_slot(h: usize, u: usize) -> usize {
    (1usize << (H_L2 - h)) + u
}

#[inline(always)]
fn expand_pub_key(pk_seed: &[u8; PK_SEED_LEN]) -> [u8; 32] {
    let mut k = [0u8; 32];
    k[..24].copy_from_slice(pk_seed);
    k[24..31].copy_from_slice(b"BLINCS\0");
    k[31] = PID;
    k
}

#[inline(always)]
fn order_pair_cmov(dst: &mut [u8; 32], cur: &[u8; N], sib: &[u8; N], is_right: bool) {
    let (l, r) = if is_right { (sib, cur) } else { (cur, sib) };
    dst[..N].copy_from_slice(l);
    dst[N..].copy_from_slice(r);
}

#[inline(always)]
fn order_pair_branchless(dst: &mut [u8; 32], cur: &[u8; N], sib: &[u8; N], is_right: bool) {
    order_pair_cmov(dst, cur, sib, is_right);
}

#[inline(always)]
fn parse_subset_fast(x0: &[u8; 32]) -> Option<(u32, [u16; FORS_K])> {
    if (u16::from(x0[4]) & GRIND_F_MASK) != 0 {
        return None;
    }
    let j = u32::from_le_bytes([x0[0], x0[1], x0[2], x0[3]]) & HYPER_MASK;
    // 16 x 10-bit LE = 4 exact 5-byte (40-bit) groups in x0[12..32], zero branches.
    let mut fors_idx = [0u16; FORS_K];
    for g in 0..4 {
        let o = 12 + g * 5;
        let v = u64::from(x0[o])
            | (u64::from(x0[o + 1]) << 8)
            | (u64::from(x0[o + 2]) << 16)
            | (u64::from(x0[o + 3]) << 24)
            | (u64::from(x0[o + 4]) << 32);
        fors_idx[4 * g] = (v as u16) & FORS_MASK;
        fors_idx[4 * g + 1] = ((v >> 10) as u16) & FORS_MASK;
        fors_idx[4 * g + 2] = ((v >> 20) as u16) & FORS_MASK;
        fors_idx[4 * g + 3] = ((v >> 30) as u16) & FORS_MASK;
    }
    Some((j, fors_idx))
}

#[inline(always)]
fn wots_digit_sum(hash16: &[u8; N]) -> u16 {
    let lo = u64::from_le_bytes(hash16[0..8].try_into().unwrap());
    let hi = u64::from_le_bytes(hash16[8..16].try_into().unwrap());
    (lo.count_ones() + hi.count_ones() + (lo & 0xAAAA_AAAA_AAAA_AAAA).count_ones() + (hi & 0xAAAA_AAAA_AAAA_AAAA).count_ones()) as u16
}

#[inline(always)]
fn unpack_wots_digits_fast(hash16: &[u8; N]) -> [u8; WOTS_LEN] {
    let mut d = [0u8; WOTS_LEN];
    for i in 0..16 {
        let b = hash16[i];
        d[4 * i] = b & 3;
        d[4 * i + 1] = (b >> 2) & 3;
        d[4 * i + 2] = (b >> 4) & 3;
        d[4 * i + 3] = b >> 6;
    }
    d
}

#[inline(always)]
fn ct_eq_4_nodes_and_vk(a: &[[u8; N]; 4], b: &[[u8; N]; 4], comp_vk: &[u8; 32], vk: &[u8; 32]) -> bool {
    let mut x = [0u8; 32];
    let mut y = [0u8; 32];
    x[..N].copy_from_slice(&a[0]);
    x[N..].copy_from_slice(&a[1]);
    y[..N].copy_from_slice(&b[0]);
    y[N..].copy_from_slice(&b[1]);
    let eq0 = Hash::from_bytes(x) == y;
    x[..N].copy_from_slice(&a[2]);
    x[N..].copy_from_slice(&a[3]);
    y[..N].copy_from_slice(&b[2]);
    y[N..].copy_from_slice(&b[3]);
    let eq1 = Hash::from_bytes(x) == y;
    let eq2 = Hash::from_bytes(*comp_vk) == *vk;
    eq0 & eq1 & eq2
}

#[derive(Clone, Copy)]
pub enum VerifyMode {
    /// Original zero-copy ping-pong WOTS + ONLY branchless order_pair + fast parse_subset + wots_digit_sum!
    OrderOnlyPingPongP19,
    /// Branchless order_pair + parse_subset + ping-pong WOTS, keeping 19-lane Phase 1.
    BranchlessPingPongP19,
    /// Branchless order_pair + parse_subset + ping-pong WOTS + 16 FORS_LEAF folded into Step 3 (Phase 1 = 3 H_WOTS).
    BranchlessPingPongFoldFors,
    /// Branchless order_pair + parse_subset + in-register compress_chains_16 (d=3, d=2; 11-padded on aarch64) + 16 FORS_LEAF folded into d=1.
    BranchlessChainsFoldFors,
}

#[inline(always)]
fn hash_msg_slice(k_1: &[u8; 32], msg: &[u8]) -> [u8; 32] {
    let th = TreeHasher::new(Mode::Keyed(k_1)).on_this_core();
    if msg.len() <= 64 {
        *th.compress_at(msg, 0).as_bytes()
    } else {
        *th.hash(msg).as_bytes()
    }
}

pub fn verify_opt(vk: &[u8; 32], msg: &[u8], sig: &[u8; IMPRINT_LEN], mode: VerifyMode) -> bool {
    let kv_th = TreeHasher::new(Mode::Keyed(vk)).on_this_core();
    let r: &[u8; SALT_LEN] = sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN].try_into().unwrap();
    let k_1 = *kv_th.compress_at(r, t_k_1()).as_bytes();
    let mu = hash_msg_slice(&k_1, msg);

    let ctr_f = u32::from_le_bytes(sig[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
    let x0 = *kv_th.compress_at(&mu, t_h_subset(ctr_f)).as_bytes();
    let Some((j, fors_idx)) = parse_subset_fast(&x0) else { return false; };

    let mut ctr_w = [0u32; HT_LAYERS];
    for l in 0..HT_LAYERS {
        let off = WIRE_CTR_W_OFF + l * 4;
        ctr_w[l] = u32::from_le_bytes(sig[off..off + 4].try_into().unwrap());
        if ctr_w[l] >= CTR_W_LIMIT { return false; }
    }

    let gi = [j, j >> 7, j >> 15];
    let tree = [j >> 7, j >> 15, 0];
    let leaf = [(j & 0x7F) as u16, ((j >> 7) & 0xFF) as u16, (j >> 15) as u16];

    let pk_seed: &[u8; PK_SEED_LEN] = sig[WIRE_PK_SEED_OFF..WIRE_PK_SEED_OFF + PK_SEED_LEN].try_into().unwrap();
    let pub_th = TreeHasher::new(Mode::Keyed(&expand_pub_key(pk_seed))).on_this_core();

    let (ckpt_slice, _) = sig[WIRE_CKPTS_OFF..WIRE_FORS_LEAVES_OFF].as_chunks::<N>();
    let ckpts: [[u8; N]; CKPT_COUNT] = [ckpt_slice[0], ckpt_slice[1], ckpt_slice[2], ckpt_slice[3]];
    let (fors_raw, _) = sig[WIRE_FORS_LEAVES_OFF..WIRE_WOTS_OFF].as_chunks::<N>();

    let mut cur_fors = [[0u8; N]; FORS_K];
    let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];

    match mode {
        VerifyMode::OrderOnlyPingPongP19 | VerifyMode::BranchlessPingPongP19 => {
            let mut p1_in = [[0u8; N]; 19];
            let mut p1_ctr = [0u64; 19];
            p1_in[..FORS_K].copy_from_slice(fors_raw);
            for m in 0..FORS_K {
                p1_ctr[m] = t_fors_leaf(j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
            }
            for l in 0..HT_LAYERS {
                p1_in[FORS_K + l] = ckpts[l];
                p1_ctr[FORS_K + l] = t_h_wots(l as u8, gi[l], ctr_w[l]);
            }
            let mut p1_out = [[0u8; N]; 19];
            pub_th.compress_many_at_trunc16(&p1_in, &p1_ctr, &mut p1_out);
            for l in 0..HT_LAYERS {
                if wots_digit_sum(&p1_out[FORS_K + l]) != WOTS_SIGMA { return false; }
                digits[l] = unpack_wots_digits_fast(&p1_out[FORS_K + l]);
            }
            cur_fors.copy_from_slice(&p1_out[..FORS_K]);
        }
        VerifyMode::BranchlessPingPongFoldFors | VerifyMode::BranchlessChainsFoldFors => {
            let p1_in = [ckpts[0], ckpts[1], ckpts[2]];
            let p1_ctr = [t_h_wots(0, gi[0], ctr_w[0]), t_h_wots(1, gi[1], ctr_w[1]), t_h_wots(2, gi[2], ctr_w[2])];
            let mut p1_out = [[0u8; N]; 3];
            pub_th.compress_many_at_trunc16(&p1_in, &p1_ctr, &mut p1_out);
            for l in 0..HT_LAYERS {
                if wots_digit_sum(&p1_out[l]) != WOTS_SIGMA { return false; }
                digits[l] = unpack_wots_digits_fast(&p1_out[l]);
            }
        }
    }

    const TOTAL: usize = HT_LAYERS * WOTS_LEN;
    let (wots_chunks, _) = sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF].as_chunks::<N>();
    let mut buf = [[0u8; N]; TOTAL];
    if !matches!(mode, VerifyMode::OrderOnlyPingPongP19) {
        buf.copy_from_slice(wots_chunks);
    }

    let mut cnt = [0usize; 4];
    for l_digits in &digits {
        for &d in l_digits {
            cnt[usize::from(d)] += 1;
        }
    }
    let c0 = cnt[0];
    let c3 = cnt[3];
    let c2 = cnt[2];
    let c1 = cnt[1];

    let ht_leaves = match mode {
        VerifyMode::OrderOnlyPingPongP19 => {
            let c32 = c3 + c2;
            let n_nz = c32 + c1;
            let mut cur_pos = [0usize, c32, c3, 0];
            let mut w_a = [[0u8; N]; TOTAL];
            let mut w_b = [[0u8; N]; TOTAL];
            let mut w_ctr = [0u64; TOTAL];
            let mut w_dst = [0u16; TOTAL];
            for l in 0..HT_LAYERS {
                let base_ctr = t_wots_chain(l as u8, gi[l], 0, 0);
                let base = l * WOTS_LEN;
                for c in 0..WOTS_LEN {
                    let g_idx = base + c;
                    let d = digits[l][c];
                    match d {
                        0 => buf[g_idx] = wots_chunks[g_idx],
                        2 => {
                            let slot = cur_pos[2];
                            cur_pos[2] = slot + 1;
                            w_b[slot] = wots_chunks[g_idx];
                            w_ctr[slot] = base_ctr | ((c as u64) << 2) | 1;
                            w_dst[slot] = g_idx as u16;
                        }
                        _ => {
                            let slot = cur_pos[usize::from(d)];
                            cur_pos[usize::from(d)] = slot + 1;
                            w_a[slot] = wots_chunks[g_idx];
                            w_ctr[slot] = base_ctr | ((c as u64) << 2) | u64::from(WOTS_STEPS - d);
                            w_dst[slot] = g_idx as u16;
                        }
                    }
                }
            }
            if c3 > 0 {
                pub_th.compress_many_at_trunc16(&w_a[..c3], &w_ctr[..c3], &mut w_b[..c3]);
                for ctr in &mut w_ctr[..c3] { *ctr += 1; }
            }
            if c32 > 0 {
                pub_th.compress_many_at_trunc16(&w_b[..c32], &w_ctr[..c32], &mut w_a[..c32]);
                for ctr in &mut w_ctr[..c32] { *ctr += 1; }
            }
            if n_nz > 0 {
                pub_th.compress_many_at_trunc16(&w_a[..n_nz], &w_ctr[..n_nz], &mut w_b[..n_nz]);
                for i in 0..n_nz { buf[usize::from(w_dst[i])] = w_b[i]; }
            }
            fold_otk_all(&pub_th, &gi, &buf, &mut w_a, &mut w_b, &mut w_ctr)
        }
        VerifyMode::BranchlessPingPongP19 | VerifyMode::BranchlessPingPongFoldFors => {
            let fold_fors = matches!(mode, VerifyMode::BranchlessPingPongFoldFors);
            let c32 = c3 + c2;
            let n_nz = c32 + c1;
            // Branchless 4-bucket scatter: d=3 -> [0..c3], d=2 -> [c3..c32], d=1 -> [c32..n_nz], d=0 -> [n_nz..192] (ignored!)
            let mut cur_pos = [n_nz, c32, c3, 0];
            let mut w_a = [[0u8; N]; TOTAL + FORS_K];
            let mut w_b = [[0u8; N]; TOTAL + FORS_K];
            let mut w_ctr = [0u64; TOTAL + FORS_K];
            let mut w_dst = [0u16; TOTAL];
            for l in 0..HT_LAYERS {
                let base_ctr = t_wots_chain(l as u8, gi[l], 0, 0);
                let base = l * WOTS_LEN;
                for c in 0..WOTS_LEN {
                    let d = digits[l][c];
                    let du = usize::from(d);
                    let slot = cur_pos[du];
                    cur_pos[du] = slot + 1;
                    // For d=2 we also need it in w_b; write to w_a first, then single contiguous copy of [c3..c32] to w_b!
                    // Zero branches in the 192-chain loop!
                    w_a[slot] = wots_chunks[base + c];
                    w_ctr[slot] = base_ctr | ((c as u64) << 2) | u64::from(WOTS_STEPS - d);
                    w_dst[slot] = (base + c) as u16;
                }
            }
            if c2 > 0 {
                w_b[c3..c32].copy_from_slice(&w_a[c3..c32]);
            }
            if c3 > 0 {
                pub_th.compress_many_at_trunc16(&w_a[..c3], &w_ctr[..c3], &mut w_b[..c3]);
                for ctr in &mut w_ctr[..c3] { *ctr += 1; }
            }
            if c32 > 0 {
                pub_th.compress_many_at_trunc16(&w_b[..c32], &w_ctr[..c32], &mut w_a[..c32]);
                for ctr in &mut w_ctr[..c32] { *ctr += 1; }
            }
            let step3_n = if fold_fors {
                w_a[n_nz..n_nz + FORS_K].copy_from_slice(fors_raw);
                for m in 0..FORS_K {
                    w_ctr[n_nz + m] = t_fors_leaf(j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
                }
                n_nz + FORS_K
            } else {
                n_nz
            };
            if step3_n > 0 {
                pub_th.compress_many_at_trunc16(&w_a[..step3_n], &w_ctr[..step3_n], &mut w_b[..step3_n]);
                for i in 0..n_nz {
                    buf[usize::from(w_dst[i])] = w_b[i];
                }
                if fold_fors {
                    cur_fors.copy_from_slice(&w_b[n_nz..n_nz + FORS_K]);
                }
            }
            fold_otk_all(&pub_th, &gi, &buf, &mut w_a, &mut w_b, &mut w_ctr)
        }
        VerifyMode::BranchlessChainsFoldFors => {
            // Layout in w_in: [d=0 (0..c0), d=3 (c0..c03), d=2 (c03..c032), d=1 (c032..192), FORS_LEAF (192..208)]
            let c03 = c0 + c3;
            let c032 = c03 + c2;
            let mut cur_pos = [0usize, c032, c03, c0];
            // +11 slack after each section if needed on aarch64 NEON; keep 11 extra at tail!
            let mut w_in = [[0u8; N]; TOTAL + FORS_K + 11];
            let mut w_out = [[0u8; N]; TOTAL + FORS_K + 11];
            let mut w_ctr = [0u64; TOTAL + FORS_K + 11];
            let mut w_dst = [0u16; TOTAL];
            for l in 0..HT_LAYERS {
                let base_ctr = t_wots_chain(l as u8, gi[l], 0, 0);
                let base = l * WOTS_LEN;
                for c in 0..WOTS_LEN {
                    let d = digits[l][c];
                    let du = usize::from(d);
                    let slot = cur_pos[du];
                    cur_pos[du] = slot + 1;
                    w_in[slot] = wots_chunks[base + c];
                    w_ctr[slot] = base_ctr | ((c as u64) << 2) | u64::from(WOTS_STEPS - d);
                    w_dst[slot] = (base + c) as u16;
                }
            }
            // Append 16 FORS leaves right after d=1 at [192..208]!
            w_in[TOTAL..TOTAL + FORS_K].copy_from_slice(fors_raw);
            for m in 0..FORS_K {
                w_ctr[TOTAL + m] = t_fors_leaf(j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
            }

            // Run d=3 (3 steps in registers!), d=2 (2 steps in registers!), and d=1 + 16 FORS_LEAF (1 step!).
            // On aarch64 NEON, compress_chains_16 lacks tail padding, so pad up to multiple of 11 when rem >= 3!
            #[cfg(target_arch = "aarch64")]
            {
                if c3 > 0 {
                    let rem = c3 % 11;
                    let pad_n = if rem >= 3 { c3 + (11 - rem) } else { c3 };
                    // Safe: c0 + pad_n <= 192 + 11 <= w_in.len(), and w_out[c0..c03] is read below before d=2 overwrites w_out[c03..]
                    pub_th.compress_chains_16_trunc16(&w_in[c0..c0 + pad_n], &w_ctr[c0..c0 + pad_n], 3, &mut w_out[c0..c0 + pad_n]);
                }
                if c2 > 0 {
                    let rem = c2 % 11;
                    let pad_n = if rem >= 3 { c2 + (11 - rem) } else { c2 };
                    pub_th.compress_chains_16_trunc16(&w_in[c03..c03 + pad_n], &w_ctr[c03..c03 + pad_n], 2, &mut w_out[c03..c03 + pad_n]);
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            {
                if c3 > 0 {
                    pub_th.compress_chains_16_trunc16(&w_in[c0..c03], &w_ctr[c0..c03], 3, &mut w_out[c0..c03]);
                }
                if c2 > 0 {
                    pub_th.compress_chains_16_trunc16(&w_in[c03..c032], &w_ctr[c03..c032], 2, &mut w_out[c03..c032]);
                }
            }
            let d1_end = TOTAL + FORS_K;
            pub_th.compress_many_at_trunc16(&w_in[c032..d1_end], &w_ctr[c032..d1_end], &mut w_out[c032..d1_end]);

            for i in c0..TOTAL {
                buf[usize::from(w_dst[i])] = w_out[i];
            }
            cur_fors.copy_from_slice(&w_out[TOTAL..TOTAL + FORS_K]);
            fold_otk_all(&pub_th, &gi, &buf, &mut w_in, &mut w_out, &mut w_ctr)
        }
    };

    // Phase 4: 10 lockstep Merkle waves `[20x7, 19x1, 16x2]` with branchless order_pair!
    let (sibs, _) = sig[WIRE_MERKLE_OFF..].as_chunks::<N>();
    let mut cur = [[0u8; N]; 20];
    cur[..FORS_K].copy_from_slice(&cur_fors);
    cur[16] = ht_leaves[0];
    cur[17] = ht_leaves[1];
    cur[18] = ht_leaves[2];
    cur[19] = ckpts[3];

    let mut m_in = [[0u8; 32]; 20];
    let mut m_ctr = [0u64; 20];
    let mut si = 0usize;

    for w in 0..H_L0 {
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0);
            m_ctr[m] = t_fors_node(j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        let i0 = usize::from(leaf[0]) >> w;
        order_pair_branchless(&mut m_in[16], &cur[16], &sibs[si], (i0 & 1) != 0);
        m_ctr[16] = t_ht_node(0, tree[0], h_u8, (i0 >> 1) as u16);
        si += 1;

        let i1 = usize::from(leaf[1]) >> w;
        order_pair_branchless(&mut m_in[17], &cur[17], &sibs[si], (i1 & 1) != 0);
        m_ctr[17] = t_ht_node(1, tree[1], h_u8, (i1 >> 1) as u16);
        si += 1;

        let i2lo = usize::from(leaf[2]) >> w;
        order_pair_branchless(&mut m_in[18], &cur[18], &sibs[si], (i2lo & 1) != 0);
        m_ctr[18] = t_ht_node(2, 0, h_u8, (i2lo >> 1) as u16);
        si += 1;

        let hi_h = TOP_LOW_H + w;
        let i2hi = usize::from(leaf[2]) >> hi_h;
        order_pair_branchless(&mut m_in[19], &cur[19], &sibs[si], (i2hi & 1) != 0);
        m_ctr[19] = t_ht_node(2, 0, (hi_h + 1) as u8, (i2hi >> 1) as u16);
        si += 1;

        pub_th.compress_many_at_trunc16(&m_in, &m_ctr, &mut cur);
    }
    let cur_l0 = cur[16];

    {
        let w = H_L0;
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0);
            m_ctr[m] = t_fors_node(j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        let i1 = usize::from(leaf[1]) >> w;
        order_pair_branchless(&mut m_in[16], &cur[17], &sibs[si], (i1 & 1) != 0);
        m_ctr[16] = t_ht_node(1, tree[1], h_u8, (i1 >> 1) as u16);
        si += 1;

        let i2lo = usize::from(leaf[2]) >> w;
        order_pair_branchless(&mut m_in[17], &cur[18], &sibs[si], (i2lo & 1) != 0);
        m_ctr[17] = t_ht_node(2, 0, h_u8, (i2lo >> 1) as u16);
        si += 1;

        let hi_h = TOP_LOW_H + w;
        let i2hi = usize::from(leaf[2]) >> hi_h;
        order_pair_branchless(&mut m_in[18], &cur[19], &sibs[si], (i2hi & 1) != 0);
        m_ctr[18] = t_ht_node(2, 0, (hi_h + 1) as u8, (i2hi >> 1) as u16);
        si += 1;

        pub_th.compress_many_at_trunc16(&m_in[..19], &m_ctr[..19], &mut cur[..19]);
    }
    let cur_l1 = cur[16];
    let cur_l2_lo = cur[17];
    let cur_l2_hi = cur[18];

    for w in TOP_LOW_H..FORS_A {
        let h_u8 = (w + 1) as u8;
        let shift_m = FORS_A - 1 - w;
        for m in 0..FORS_K {
            let idx = usize::from(fors_idx[m]) >> w;
            order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0);
            m_ctr[m] = t_fors_node(j, h_u8, ((m << shift_m) + (idx >> 1)) as u16);
            si += 1;
        }
        pub_th.compress_many_at_trunc16(&m_in[..FORS_K], &m_ctr[..FORS_K], &mut cur[..FORS_K]);
    }

    let (hc_blk0, _) = cur[..FORS_K].as_flattened().as_chunks::<64>();
    let hc_ctr0 = [t_h_commit(j, 0, 0), t_h_commit(j, 0, 1), t_h_commit(j, 0, 2), t_h_commit(j, 0, 3)];
    let mut mid4 = [[0u8; N]; 4];
    pub_th.compress_many_at_trunc16(hc_blk0, &hc_ctr0, &mut mid4);
    let val0_full = *pub_th.compress_at(mid4.as_flattened(), t_h_commit(j, 1, 0)).as_bytes();
    let computed_val0: [u8; N] = val0_full[..N].try_into().unwrap();
    let computed_vk = *pub_th.compress_at(&cur_l2_hi, t_k_v()).as_bytes();
    ct_eq_4_nodes_and_vk(&[computed_val0, cur_l0, cur_l1, cur_l2_lo], &ckpts, &computed_vk, vk)
}

#[inline(always)]
fn fold_otk_all(
    pub_th: &TreeHasher,
    gi: &[u32; HT_LAYERS],
    buf: &[[u8; N]; HT_LAYERS * WOTS_LEN],
    tmp_a: &mut [[u8; N]],
    tmp_b: &mut [[u8; N]],
    w_ctr: &mut [u64],
) -> [[u8; N]; HT_LAYERS] {
    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gi[l], 0, 0);
        for q in 0..16 { w_ctr[l * 16 + q] = base + q as u64; }
    }
    let (blk0, _) = buf.as_flattened().as_chunks::<64>();
    pub_th.compress_many_at_trunc16(blk0, &w_ctr[..48], &mut tmp_b[..48]);

    for l in 0..HT_LAYERS {
        let base = t_wots_otk(l as u8, gi[l], 1, 0);
        w_ctr[l * 4] = base;
        w_ctr[l * 4 + 1] = base + 1;
        w_ctr[l * 4 + 2] = base + 2;
        w_ctr[l * 4 + 3] = base + 3;
    }
    let (blk1, _) = tmp_b[..48].as_flattened().as_chunks::<64>();
    pub_th.compress_many_at_trunc16(blk1, &w_ctr[..12], &mut tmp_a[..12]);

    for l in 0..HT_LAYERS { w_ctr[l] = t_wots_otk(l as u8, gi[l], 2, 0); }
    let (blk2, _) = tmp_a[..12].as_flattened().as_chunks::<64>();
    let mut ht_leaves = [[0u8; N]; HT_LAYERS];
    pub_th.compress_many_at_trunc16(blk2, &w_ctr[..HT_LAYERS], &mut ht_leaves);
    ht_leaves
}

// =========================================================================
// Parameterized Sign & KeyGen A/B Signer (100% byte-exact with 0x63 KATs!)
// =========================================================================

#[derive(Clone, Copy)]
pub struct OptConfig {
    pub kg_tile: usize,        // 16, 32, 64, 128, 256
    pub fors_tile_leaves: usize, // 512 (half tree), 1024 (1 tree), 2048 (2), 4096 (4), 8192 (8), 16384 (16)
    pub wots_grind_batch: usize, // 64, 128, 256
    pub l2_sib_bulk: bool,
    pub verify_mode: VerifyMode,
}

pub struct OptSignet {
    sk_key: [u8; 32],
    xof: OutputReader,
    pk_seed: [u8; PK_SEED_LEN],
    pub_key: [u8; 32],
    vk: [u8; 32],
    top_nodes: Vec<[u8; N]>,
    cfg: OptConfig,
}

struct Scratch {
    w_raw: Vec<[u8; N]>,
    w_cur: Vec<[u8; N]>,
    w_mid0: Vec<[u8; N]>,
    w_mid1: Vec<[u8; N]>,
    w_ctrs: Vec<u64>,
    w_leaves: Vec<[u8; N]>,
    f_raw: Vec<[u8; N]>,
    f_cur: Vec<[u8; N]>,
    f_next: Vec<[u8; N]>,
}

impl Scratch {
    fn new(kg_tile: usize, fors_leaves: usize) -> Self {
        let leaf_buf = kg_tile.max(64);
        Self {
            w_raw: vec![[0u8; N]; kg_tile * WOTS_LEN],
            w_cur: vec![[0u8; N]; kg_tile * WOTS_LEN],
            w_mid0: vec![[0u8; N]; kg_tile * 16],
            w_mid1: vec![[0u8; N]; kg_tile * 4],
            w_ctrs: vec![0u64; kg_tile * 16],
            w_leaves: vec![[0u8; N]; leaf_buf],
            f_raw: vec![[0u8; N]; fors_leaves],
            f_cur: vec![[0u8; N]; fors_leaves],
            f_next: vec![[0u8; N]; fors_leaves / 2],
        }
    }
}

fn gen_wots_tile(
    sc: &mut Scratch,
    xof: &OutputReader,
    pub_bulk: &TreeHasher,
    layer: u8,
    gi_start: u32,
    count: usize,
    capture_rel: Option<usize>,
    captured_prf: Option<&mut [[u8; N]; WOTS_LEN]>,
    leaves_out: &mut [[u8; N]],
) {
    let n_chains = count * WOTS_LEN;
    let mut r = xof.clone();
    r.set_position(t_wots_prf(layer, gi_start, 0) << 6);
    r.fill(sc.w_raw[..n_chains].as_flattened_mut());
    if let (Some(rel), Some(dst)) = (capture_rel, captured_prf) {
        dst.copy_from_slice(&sc.w_raw[rel * WOTS_LEN..(rel + 1) * WOTS_LEN]);
    }
    pub_bulk.compress_chains_16_strided_trunc16(&sc.w_raw[..n_chains], t_wots_chain(layer, gi_start, 0, 0), 4, 3, &mut sc.w_cur[..n_chains]);

    let n0 = count * 16;
    let mut base = t_wots_otk(layer, gi_start, 0, 0);
    for i in 0..count {
        let dst = &mut sc.w_ctrs[i * 16..(i + 1) * 16];
        for q in 0..16 { dst[q] = base + q as u64; }
        base += 64;
    }
    let (blk0, _) = sc.w_cur[..n_chains].as_flattened().as_chunks::<64>();
    pub_bulk.compress_many_at_trunc16(blk0, &sc.w_ctrs[..n0], &mut sc.w_mid0[..n0]);

    let n1 = count * 4;
    let mut base = t_wots_otk(layer, gi_start, 1, 0);
    for i in 0..count {
        let dst = &mut sc.w_ctrs[i * 4..(i + 1) * 4];
        dst[0] = base; dst[1] = base + 1; dst[2] = base + 2; dst[3] = base + 3;
        base += 64;
    }
    let (blk1, _) = sc.w_mid0[..n0].as_flattened().as_chunks::<64>();
    pub_bulk.compress_many_at_trunc16(blk1, &sc.w_ctrs[..n1], &mut sc.w_mid1[..n1]);

    let mut base = t_wots_otk(layer, gi_start, 2, 0);
    for slot in &mut sc.w_ctrs[..count] {
        *slot = base;
        base += 64;
    }
    let (blk2, _) = sc.w_mid1[..n1].as_flattened().as_chunks::<64>();
    pub_bulk.compress_many_at_trunc16(blk2, &sc.w_ctrs[..count], leaves_out);
}

impl OptSignet {
    pub fn from_seed(seed: &[u8; 32], cfg: OptConfig) -> Self {
        blake3_servil_core::initialize();
        let sk_key = *convenience::hash_with(Mode::DeriveKey(CTX_SECRET_SEED), seed).as_bytes();
        let xof = convenience::Hasher::new(Mode::Keyed(&sk_key), Some(0)).finalize_xof();
        let pk_full = *convenience::hash_with(Mode::DeriveKey(CTX_PUBLIC_SEED), seed).as_bytes();
        let pk_seed: [u8; PK_SEED_LEN] = pk_full[..PK_SEED_LEN].try_into().unwrap();
        let pub_key = expand_pub_key(&pk_seed);
        let pub_bulk = TreeHasher::new(Mode::Keyed(&pub_key));
        let pub_oc = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();

        let mut sc = Scratch::new(cfg.kg_tile, 512);
        let mut nodes = vec![[0u8; N]; HOST_TOP_SLOTS];

        // Accumulate >= 64 leaves before h=1 fold so compress_many_32_seq always hits >= 32 lanes (full AVX-512 x32 / SME2 x16)!
        let fold_batch = cfg.kg_tile.max(64);
        let tiles_per_fold = fold_batch / cfg.kg_tile;
        for f_idx in 0..(L2_LEAVES / fold_batch) {
            for sub in 0..tiles_per_fold {
                let gi_start = (f_idx * fold_batch + sub * cfg.kg_tile) as u32;
                let mut leaf_slice = std::mem::take(&mut sc.w_leaves);
                gen_wots_tile(&mut sc, &xof, &pub_bulk, 2, gi_start, cfg.kg_tile, None, None, &mut leaf_slice[sub * cfg.kg_tile..(sub + 1) * cfg.kg_tile]);
                sc.w_leaves = leaf_slice;
            }
            let (pairs, _) = sc.w_leaves[..fold_batch].as_flattened().as_chunks::<32>();
            let base_u = (f_idx * (fold_batch / 2)) as u16;
            let h1_dst = top_heap_slot(1, usize::from(base_u));
            pub_bulk.compress_many_32_sequential_trunc16(pairs, t_ht_node(2, 0, 1, base_u), &mut nodes[h1_dst..h1_dst + fold_batch / 2]);
        }

        // Zero-alloc, zero-copy upper L2 Merkle fold using split_at_mut!
        for h in 2..=H_L2 {
            let n_parents = 1usize << (H_L2 - h);
            let child_off = top_heap_slot(h - 1, 0);
            let parent_off = top_heap_slot(h, 0);
            let (parents_buf, children_buf) = nodes.split_at_mut(child_off);
            let (pairs, _) = children_buf[..2 * n_parents].as_flattened().as_chunks::<32>();
            let eng = if n_parents >= 32 { &pub_bulk } else { &pub_oc };
            eng.compress_many_32_sequential_trunc16(pairs, t_ht_node(2, 0, h as u8, 0), &mut parents_buf[parent_off..parent_off + n_parents]);
        }
        let root = nodes[1];
        let vk = *pub_oc.compress_at(&root, t_k_v()).as_bytes();
        Self { sk_key, xof, pk_seed, pub_key, vk, top_nodes: nodes, cfg }
    }

    pub fn vk(&self) -> &[u8; 32] { &self.vk }

    pub fn sign_deterministic(&self, opt_rand: &[u8; 32], msg: &[u8], out: &mut [u8; IMPRINT_LEN]) {
        // KDF_SALT -> R -> K_1 -> mu
        let mut sblk = [0u8; 64];
        sblk[..32].copy_from_slice(&self.vk);
        sblk[32..64].copy_from_slice(opt_rand);
        let k_salt = *TreeHasher::new(Mode::Keyed(&self.sk_key)).on_this_core().compress_at(&sblk, t_kdf_salt()).as_bytes();
        let r = hash_msg_slice(&k_salt, msg);
        let kv_bulk = TreeHasher::new(Mode::Keyed(&self.vk));
        let kv_oc = TreeHasher::new(Mode::Keyed(&self.vk)).on_this_core();
        let k_1 = *kv_oc.compress_at(&r, t_k_1()).as_bytes();
        let mu = hash_msg_slice(&k_1, msg);

        // H_SUBSET grind
        let ctr_f = kv_bulk.find_counter_range_at(&mu, t_h_subset(0), 1 << 16, 0, u32::from(GRIND_F_MASK)).unwrap();
        let x0 = *kv_oc.compress_at(&mu, t_h_subset(ctr_f)).as_bytes();
        let (j, fors_idx) = parse_subset_fast(&x0).unwrap();
        let gi = [j, j >> 7, j >> 15];
        let tree = [j >> 7, j >> 15, 0];
        let leaf = [(j & 0x7F) as usize, ((j >> 7) & 0xFF) as usize, (j >> 15) as usize];

        let pub_bulk = TreeHasher::new(Mode::Keyed(&self.pub_key));
        let pub_oc = TreeHasher::new(Mode::Keyed(&self.pub_key)).on_this_core();

        // Thread-local scratch per config
        thread_local! {
            static SC: std::cell::RefCell<Option<(usize, usize, Scratch)>> = const { std::cell::RefCell::new(None) };
        }
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut roots = [[0u8; N]; FORS_K];
        let mut l0_a = [[0u8; N]; 128];
        let mut l1_leaves = [[0u8; N]; 256];
        let mut prf_l0 = [[0u8; N]; WOTS_LEN];
        let mut prf_l1 = [[0u8; N]; WOTS_LEN];

        SC.with(|cell| {
            let mut slot = cell.borrow_mut();
            let need_init = match slot.as_ref() {
                Some((kt, fl, _)) => *kt != self.cfg.kg_tile || *fl != self.cfg.fors_tile_leaves,
                None => true,
            };
            if need_init {
                *slot = Some((self.cfg.kg_tile, self.cfg.fors_tile_leaves, Scratch::new(self.cfg.kg_tile, self.cfg.fors_tile_leaves)));
            }
            let sc = &mut slot.as_mut().unwrap().2;

            // 1. FORS signing with configurable tile size (512, 1024, 2048, 4096, 8192, 16384)!
            let fl = self.cfg.fors_tile_leaves;
            if fl == FORS_K * FORS_T {
                let mut xr = self.xof.clone();
                xr.set_position(t_fors_prf(j, 0) << 6);
                xr.fill(sc.f_raw.as_flattened_mut());
                for m in 0..FORS_K { raw_leaves[m] = sc.f_raw[m * FORS_T + usize::from(fors_idx[m])]; }
                pub_bulk.compress_chains_16_strided_trunc16(&sc.f_raw, t_fors_leaf(j, 0), 1, 1, &mut sc.f_cur);
                let mut stride = FORS_T;
                let mut in_cur = true;
                for h in 0..FORS_A {
                    let np_tree = stride / 2;
                    let tot = FORS_K * np_tree;
                    let eng = if tot >= 32 { &pub_bulk } else { &pub_oc };
                    if in_cur {
                        for m in 0..FORS_K { fors_sibs[m][h] = sc.f_cur[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)]; }
                        let (pairs, _) = sc.f_cur[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut sc.f_next[..tot]);
                    } else {
                        for m in 0..FORS_K { fors_sibs[m][h] = sc.f_next[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)]; }
                        let (pairs, _) = sc.f_next[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut sc.f_cur[..tot]);
                    }
                    in_cur = !in_cur;
                    stride = np_tree;
                }
                roots.copy_from_slice(if in_cur { &sc.f_cur[..FORS_K] } else { &sc.f_next[..FORS_K] });
            } else {
                // Tile down to local height `tile_h` so cross-tile has >= 32 nodes/level (exact power of 2!).
                // fl = 512 -> 32 tiles, stop at h=5 (16 nodes/tile -> 512 total -> h=5..10 cross-tile)
                // fl = 1024 -> 16 tiles, stop at h=5 (32 nodes/tile -> 512 total -> h=5..10 cross-tile)
                // fl = 2048 -> 8 tiles, stop at h=6 (32 nodes/tile -> 256 total -> h=6..10 cross-tile)
                // fl = 4096 -> 4 tiles, stop at h=7 (32 nodes/tile -> 128 total -> h=7..10 cross-tile)
                // fl = 8192 -> 2 tiles, stop at h=8 (32 nodes/tile -> 64 total -> h=8..10 cross-tile)
                let tile_h: usize = match fl { 512 => 5, 1024 => 5, 2048 => 6, 4096 => 7, 8192 => 8, _ => panic!() };
                let n_tiles = (FORS_K * FORS_T) / fl;
                let out_per_tile = fl >> tile_h;
                let mut cross_a = vec![[0u8; N]; (FORS_K * FORS_T) >> tile_h];
                let mut cross_b = vec![[0u8; N]; ((FORS_K * FORS_T) >> tile_h) / 2];

                for t_idx in 0..n_tiles {
                    let leaf_base = t_idx * fl;
                    let mut xr = self.xof.clone();
                    xr.set_position(t_fors_prf(j, (leaf_base / 4) as u16) << 6);
                    xr.fill(sc.f_raw.as_flattened_mut());
                    // Capture raw leaf(s) falling in [leaf_base, leaf_base + fl)
                    let m_start = leaf_base / FORS_T;
                    let m_end = (leaf_base + fl + FORS_T - 1) / FORS_T;
                    for m in m_start..m_end {
                        let g_leaf = m * FORS_T + usize::from(fors_idx[m]);
                        if g_leaf >= leaf_base && g_leaf < leaf_base + fl {
                            raw_leaves[m] = sc.f_raw[g_leaf - leaf_base];
                        }
                    }
                    pub_bulk.compress_chains_16_strided_trunc16(&sc.f_raw, t_fors_leaf(j, leaf_base as u16), 1, 1, &mut sc.f_cur);

                    let mut cur_len = fl;
                    let mut in_cur = true;
                    for h in 0..tile_h {
                        let next_len = cur_len / 2;
                        let u_start = (leaf_base >> (h + 1)) as u16;
                        let eng = if next_len >= 32 { &pub_bulk } else { &pub_oc };
                        if in_cur {
                            for m in m_start..m_end {
                                let g_sib = (m << (FORS_A - h)) + ((usize::from(fors_idx[m]) >> h) ^ 1);
                                let b = leaf_base >> h;
                                if g_sib >= b && g_sib < b + cur_len {
                                    fors_sibs[m][h] = sc.f_cur[g_sib - b];
                                }
                            }
                            let (pairs, _) = sc.f_cur[..cur_len].as_flattened().as_chunks::<32>();
                            eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.f_next[..next_len]);
                        } else {
                            for m in m_start..m_end {
                                let g_sib = (m << (FORS_A - h)) + ((usize::from(fors_idx[m]) >> h) ^ 1);
                                let b = leaf_base >> h;
                                if g_sib >= b && g_sib < b + cur_len {
                                    fors_sibs[m][h] = sc.f_next[g_sib - b];
                                }
                            }
                            let (pairs, _) = sc.f_next[..cur_len].as_flattened().as_chunks::<32>();
                            eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, u_start), &mut sc.f_cur[..next_len]);
                        }
                        in_cur = !in_cur;
                        cur_len = next_len;
                    }
                    let src = if in_cur { &sc.f_cur[..out_per_tile] } else { &sc.f_next[..out_per_tile] };
                    cross_a[t_idx * out_per_tile..(t_idx + 1) * out_per_tile].copy_from_slice(src);
                }

                let mut stride = FORS_T >> tile_h;
                let mut in_a = true;
                for h in tile_h..FORS_A {
                    let np_tree = stride / 2;
                    let tot = FORS_K * np_tree;
                    let eng = if tot >= 32 { &pub_bulk } else { &pub_oc };
                    if in_a {
                        for m in 0..FORS_K { fors_sibs[m][h] = cross_a[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)]; }
                        let (pairs, _) = cross_a[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut cross_b[..tot]);
                    } else {
                        for m in 0..FORS_K { fors_sibs[m][h] = cross_b[m * stride + ((usize::from(fors_idx[m]) >> h) ^ 1)]; }
                        let (pairs, _) = cross_b[..FORS_K * stride].as_flattened().as_chunks::<32>();
                        eng.compress_many_32_sequential_trunc16(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut cross_a[..tot]);
                    }
                    in_a = !in_a;
                    stride = np_tree;
                }
                roots.copy_from_slice(if in_a { &cross_a[..FORS_K] } else { &cross_b[..FORS_K] });
            }

            // 2. Dynamic L0 (128) + L1 (256) with configurable kg_tile!
            let t0 = self.cfg.kg_tile.min(128);
            let l0_base = tree[0] << H_L0;
            for chunk in 0..(128 / t0) {
                let off = chunk * t0;
                let cap = if leaf[0] >= off && leaf[0] < off + t0 { Some(leaf[0] - off) } else { None };
                let pdst = if cap.is_some() { Some(&mut prf_l0) } else { None };
                gen_wots_tile(sc, &self.xof, &pub_bulk, 0, l0_base + off as u32, t0, cap, pdst, &mut l0_a[off..off + t0]);
            }
            let t1 = self.cfg.kg_tile.min(256);
            let l1_base = tree[1] << H_L1;
            for chunk in 0..(256 / t1) {
                let off = chunk * t1;
                let cap = if leaf[1] >= off && leaf[1] < off + t1 { Some(leaf[1] - off) } else { None };
                let pdst = if cap.is_some() { Some(&mut prf_l1) } else { None };
                gen_wots_tile(sc, &self.xof, &pub_bulk, 1, l1_base + off as u32, t1, cap, pdst, &mut l1_leaves[off..off + t1]);
            }
        });

        // 4-ary H_COMMIT
        let (hc_blk0, _) = roots.as_flattened().as_chunks::<64>();
        let hc_ctr0 = [t_h_commit(j, 0, 0), t_h_commit(j, 0, 1), t_h_commit(j, 0, 2), t_h_commit(j, 0, 3)];
        let mut mid4 = [[0u8; N]; 4];
        pub_oc.compress_many_at_trunc16(hc_blk0, &hc_ctr0, &mut mid4);
        let val0: [u8; N] = pub_oc.compress_at(mid4.as_flattened(), t_h_commit(j, 1, 0)).as_bytes()[..N].try_into().unwrap();

        // L0 & L1 Merkle trees: fuse from 32->16 upward (64 -> 32 -> 16 -> 8 -> 4 -> 2)!
        let mut sibs_l0 = [[0u8; N]; H_L0];
        let mut sibs_l1 = [[0u8; N]; H_L1];
        let mut l1_a = [[0u8; N]; 128];
        sibs_l1[0] = l1_leaves[leaf[1] ^ 1];
        let (p1_0, _) = l1_leaves.as_flattened().as_chunks::<32>();
        pub_bulk.compress_many_32_sequential_trunc16(p1_0, t_ht_node(1, tree[1], 1, 0), &mut l1_a);

        let mut l0_b = [[0u8; N]; 64];
        let mut l1_b = [[0u8; N]; 64];
        sibs_l0[0] = l0_a[leaf[0] ^ 1];
        sibs_l1[1] = l1_a[(leaf[1] >> 1) ^ 1];
        pub_bulk.compress_many_32_sequential_trunc16(l0_a.as_flattened().as_chunks::<32>().0, t_ht_node(0, tree[0], 1, 0), &mut l0_b);
        pub_bulk.compress_many_32_sequential_trunc16(l1_a.as_flattened().as_chunks::<32>().0, t_ht_node(1, tree[1], 2, 0), &mut l1_b);

        // Fuse from 64->32 onward! comb_a holds [l0(32), l1(32)] -> 32, 16, 8, 4, 2!
        let mut comb_a = [[0u8; N]; 64];
        let mut comb_b = [[0u8; N]; 32];
        sibs_l0[1] = l0_b[(leaf[0] >> 1) ^ 1];
        sibs_l1[2] = l1_b[(leaf[1] >> 2) ^ 1];
        pub_bulk.compress_many_32_sequential_trunc16(l0_b.as_flattened().as_chunks::<32>().0, t_ht_node(0, tree[0], 2, 0), &mut comb_a[..32]);
        pub_bulk.compress_many_32_sequential_trunc16(l1_b.as_flattened().as_chunks::<32>().0, t_ht_node(1, tree[1], 3, 0), &mut comb_a[32..64]);

        let mut ctrs = [0u64; 32];
        let mut per_tree = 32usize;
        let mut in_a = true;
        for h in 2..7 {
            let np = per_tree / 2;
            let tot = np * 2;
            let b0 = t_ht_node(0, tree[0], (h + 1) as u8, 0);
            let b1 = t_ht_node(1, tree[1], (h + 2) as u8, 0);
            for u in 0..np {
                ctrs[u] = b0 + u as u64;
                ctrs[np + u] = b1 + u as u64;
            }
            let eng = if tot >= 32 { &pub_bulk } else { &pub_oc };
            if in_a {
                sibs_l0[h] = comb_a[(leaf[0] >> h) ^ 1];
                sibs_l1[h + 1] = comb_a[per_tree + ((leaf[1] >> (h + 1)) ^ 1)];
                let (pairs, _) = comb_a[..2 * per_tree].as_flattened().as_chunks::<32>();
                eng.compress_many_at_trunc16(pairs, &ctrs[..tot], &mut comb_b[..tot]);
            } else {
                sibs_l0[h] = comb_b[(leaf[0] >> h) ^ 1];
                sibs_l1[h + 1] = comb_b[per_tree + ((leaf[1] >> (h + 1)) ^ 1)];
                let (pairs, _) = comb_b[..2 * per_tree].as_flattened().as_chunks::<32>();
                eng.compress_many_at_trunc16(pairs, &ctrs[..tot], &mut comb_a[..tot]);
            }
            in_a = !in_a;
            per_tree = np;
        }
        let (root_l0, root_l1) = if in_a { (comb_a[0], comb_a[1]) } else { (comb_b[0], comb_b[1]) };

        // L2 leaf + h=0 sibling
        let gi2 = gi[2];
        let mut pair128 = [[0u8; N]; 128];
        let mut xr2 = self.xof.clone();
        xr2.set_position(t_wots_prf(2, gi2 & !1, 0) << 6);
        xr2.fill(pair128.as_flattened_mut());
        let (prf_l2, sib_prf_l2): (&[[u8; N]; 64], &[[u8; N]; 64]) = if (gi2 & 1) == 0 {
            (pair128[..64].try_into().unwrap(), pair128[64..].try_into().unwrap())
        } else {
            (pair128[64..].try_into().unwrap(), pair128[..64].try_into().unwrap())
        };
        let mut sibs_l2 = [[0u8; N]; H_L2];
        let l2_eng = if self.cfg.l2_sib_bulk { &pub_bulk } else { &pub_oc };
        {
            let mut pk64 = [[0u8; N]; 64];
            l2_eng.compress_chains_16_strided_trunc16(sib_prf_l2, t_wots_chain(2, gi2 ^ 1, 0, 0), 4, 3, &mut pk64);
            let mut c0 = [0u64; 16];
            let b0 = t_wots_otk(2, gi2 ^ 1, 0, 0);
            for q in 0..16 { c0[q] = b0 + q as u64; }
            let mut m16 = [[0u8; N]; 16];
            pub_oc.compress_many_at_trunc16(pk64.as_flattened().as_chunks::<64>().0, &c0, &mut m16);
            let b1 = t_wots_otk(2, gi2 ^ 1, 1, 0);
            let mut m4 = [[0u8; N]; 4];
            pub_oc.compress_many_at_trunc16(m16.as_flattened().as_chunks::<64>().0, &[b1, b1 + 1, b1 + 2, b1 + 3], &mut m4);
            sibs_l2[0] = pub_oc.compress_at(m4.as_flattened(), t_wots_otk(2, gi2 ^ 1, 2, 0)).as_bytes()[..N].try_into().unwrap();
        }
        for h in 1..H_L2 {
            sibs_l2[h] = self.top_nodes[top_heap_slot(h, (leaf[2] >> h) ^ 1)];
        }
        let top_mid = self.top_nodes[top_heap_slot(TOP_LOW_H, leaf[2] >> TOP_LOW_H)];

        // WOTS+C grind with configurable batch size!
        let vals = [val0, root_l0, root_l1];
        let mut ctr_w = [0u32; HT_LAYERS];
        let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
        let mut gbuf = [[0u8; N]; 256];
        let gbatch = self.cfg.wots_grind_batch;
        for l in 0..HT_LAYERS {
            let mut base = 0u32;
            'grind: while base < CTR_W_LIMIT {
                let take = ((CTR_W_LIMIT - base) as usize).min(gbatch);
                pub_bulk.compress_counter_range_trunc16(&vals[l], t_h_wots(l as u8, gi[l], base), &mut gbuf[..take]);
                for i in 0..take {
                    if wots_digit_sum(&gbuf[i]) == WOTS_SIGMA {
                        ctr_w[l] = base + i as u32;
                        digits[l] = unpack_wots_digits_fast(&gbuf[i]);
                        break 'grind;
                    }
                }
                base += take as u32;
            }
        }

        // Compact single-buffer branchless WOTS signing!
        const TOTAL: usize = HT_LAYERS * WOTS_LEN;
        let prfs = [&prf_l0, &prf_l1, prf_l2];
        let mut cnt = [0usize; 4];
        for l in 0..HT_LAYERS {
            for &d in &digits[l] { cnt[usize::from(WOTS_STEPS - d)] += 1; }
        }
        let s0 = cnt[0];
        let s01 = s0 + cnt[1];
        let s012 = s01 + cnt[2];
        let mut cur_pos = [0usize, s0, s01, s012];
        let mut w_in = [[0u8; N]; TOTAL];
        let mut w_ctr = [0u64; TOTAL];
        let mut w_dst = [0u16; TOTAL];
        let mut w_out = [[0u8; N]; TOTAL];
        let mut wots_flat = [[0u8; N]; TOTAL];
        for l in 0..HT_LAYERS {
            let base_ctr = t_wots_chain(l as u8, gi[l], 0, 0);
            let base = l * WOTS_LEN;
            for c in 0..WOTS_LEN {
                let steps = usize::from(WOTS_STEPS - digits[l][c]);
                let slot = cur_pos[steps];
                cur_pos[steps] = slot + 1;
                w_in[slot] = prfs[l][c];
                w_ctr[slot] = base_ctr | ((c as u64) << 2);
                w_dst[slot] = (base + c) as u16;
                wots_flat[base + c] = prfs[l][c];
            }
        }
        for (range, steps) in [(s0..s01, 1u32), (s01..s012, 2u32), (s012..TOTAL, 3u32)] {
            if !range.is_empty() {
                let eng = if range.len() >= 32 { &pub_bulk } else { &pub_oc };
                eng.compress_chains_16_trunc16(&w_in[range.clone()], &w_ctr[range.clone()], steps, &mut w_out[range.clone()]);
                for i in range { wots_flat[usize::from(w_dst[i])] = w_out[i]; }
            }
        }

        // Pack 6,520 B wire
        out[WIRE_SALT_OFF..WIRE_SALT_OFF + 32].copy_from_slice(&r);
        out[WIRE_PK_SEED_OFF..WIRE_PK_SEED_OFF + 24].copy_from_slice(&self.pk_seed);
        out[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].copy_from_slice(&ctr_f.to_le_bytes());
        for l in 0..3 { out[WIRE_CTR_W_OFF + 4 * l..WIRE_CTR_W_OFF + 4 * l + 4].copy_from_slice(&ctr_w[l].to_le_bytes()); }
        let ckpts = [val0, root_l0, root_l1, top_mid];
        out[WIRE_CKPTS_OFF..WIRE_CKPTS_OFF + 64].copy_from_slice(ckpts.as_flattened());
        out[WIRE_FORS_LEAVES_OFF..WIRE_FORS_LEAVES_OFF + 256].copy_from_slice(raw_leaves.as_flattened());
        out[WIRE_WOTS_OFF..WIRE_MERKLE_OFF].copy_from_slice(wots_flat.as_flattened());
        let mut pos = WIRE_MERKLE_OFF;
        for w in 0..FORS_A {
            for m in 0..FORS_K { out[pos..pos + N].copy_from_slice(&fors_sibs[m][w]); pos += N; }
            if w < H_L0 {
                out[pos..pos + N].copy_from_slice(&sibs_l0[w]); pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l1[w]); pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[w]); pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[TOP_LOW_H + w]); pos += N;
            } else if w < TOP_LOW_H {
                out[pos..pos + N].copy_from_slice(&sibs_l1[w]); pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[w]); pos += N;
                out[pos..pos + N].copy_from_slice(&sibs_l2[TOP_LOW_H + w]); pos += N;
            }
        }
        assert_eq!(pos, IMPRINT_LEN);
        // Pre-release self-verify (matches shipped crate's fail-stop invariant!)
        assert!(verify_opt(&self.vk, msg, out, self.cfg.verify_mode));
    }
}

/// Nanosecond phase-by-phase profiler for KeyGen, Sign, and Verify on `PID = 0x63`.
pub fn profile_0x63() {
    use std::time::Instant;
    blake3_servil_core::initialize();
    let seed = [0x42u8; 32];
    let sk_key = *convenience::hash_with(Mode::DeriveKey(CTX_SECRET_SEED), &seed).as_bytes();
    let xof = convenience::Hasher::new(Mode::Keyed(&sk_key), Some(0)).finalize_xof();
    let pk_full = *convenience::hash_with(Mode::DeriveKey(CTX_PUBLIC_SEED), &seed).as_bytes();
    let pk_seed: [u8; PK_SEED_LEN] = pk_full[..PK_SEED_LEN].try_into().unwrap();
    let pub_key = expand_pub_key(&pk_seed);
    let pub_bulk = TreeHasher::new(Mode::Keyed(&pub_key));
    let pub_oc = TreeHasher::new(Mode::Keyed(&pub_key)).on_this_core();

    // --- 1. KEYGEN BREAKDOWN (tile = 64, 5 reps) ---
    let tile = 64usize;
    let mut sc = Scratch::new(tile, 2048);
    let mut nodes = vec![[0u8; N]; HOST_TOP_SLOTS];
    let (mut t_prf, mut t_ch, mut t_otk0_ctr, mut t_otk0, mut t_otk1, mut t_otk2, mut t_h1, mut t_h2) = (0u128, 0, 0, 0, 0, 0, 0, 0);
    let kg_reps = 3u128;
    for _ in 0..kg_reps {
        for f_idx in 0..(L2_LEAVES / tile) {
            let gi_start = (f_idx * tile) as u32;
            let n_chains = tile * WOTS_LEN;
            let s0 = Instant::now();
            let mut r = xof.clone();
            r.set_position(t_wots_prf(2, gi_start, 0) << 6);
            r.fill(sc.w_raw[..n_chains].as_flattened_mut());
            t_prf += s0.elapsed().as_nanos();

            let s1 = Instant::now();
            pub_bulk.compress_chains_16_strided_trunc16(&sc.w_raw[..n_chains], t_wots_chain(2, gi_start, 0, 0), 4, 3, &mut sc.w_cur[..n_chains]);
            t_ch += s1.elapsed().as_nanos();

            let s2 = Instant::now();
            let n0 = tile * 16;
            let mut base = t_wots_otk(2, gi_start, 0, 0);
            for i in 0..tile {
                let dst = &mut sc.w_ctrs[i * 16..(i + 1) * 16];
                for q in 0..16 { dst[q] = base + q as u64; }
                base += 64;
            }
            t_otk0_ctr += s2.elapsed().as_nanos();

            let s3 = Instant::now();
            let (blk0, _) = sc.w_cur[..n_chains].as_flattened().as_chunks::<64>();
            pub_bulk.compress_many_at_trunc16(blk0, &sc.w_ctrs[..n0], &mut sc.w_mid0[..n0]);
            t_otk0 += s3.elapsed().as_nanos();

            let s4 = Instant::now();
            let n1 = tile * 4;
            let mut base = t_wots_otk(2, gi_start, 1, 0);
            for i in 0..tile {
                let dst = &mut sc.w_ctrs[i * 4..(i + 1) * 4];
                dst[0] = base; dst[1] = base + 1; dst[2] = base + 2; dst[3] = base + 3;
                base += 64;
            }
            let (blk1, _) = sc.w_mid0[..n0].as_flattened().as_chunks::<64>();
            pub_bulk.compress_many_at_trunc16(blk1, &sc.w_ctrs[..n1], &mut sc.w_mid1[..n1]);
            t_otk1 += s4.elapsed().as_nanos();

            let s5 = Instant::now();
            let mut base = t_wots_otk(2, gi_start, 2, 0);
            for slot in &mut sc.w_ctrs[..tile] { *slot = base; base += 64; }
            let (blk2, _) = sc.w_mid1[..n1].as_flattened().as_chunks::<64>();
            pub_bulk.compress_many_at_trunc16(blk2, &sc.w_ctrs[..tile], &mut sc.w_leaves[..tile]);
            t_otk2 += s5.elapsed().as_nanos();

            let s6 = Instant::now();
            let (pairs, _) = sc.w_leaves[..tile].as_flattened().as_chunks::<32>();
            let base_u = (f_idx * (tile / 2)) as u16;
            let h1_dst = top_heap_slot(1, usize::from(base_u));
            pub_bulk.compress_many_32_sequential_trunc16(pairs, t_ht_node(2, 0, 1, base_u), &mut nodes[h1_dst..h1_dst + tile / 2]);
            t_h1 += s6.elapsed().as_nanos();
        }
        let s7 = Instant::now();
        for h in 2..=H_L2 {
            let n_parents = 1usize << (H_L2 - h);
            let child_off = top_heap_slot(h - 1, 0);
            let parent_off = top_heap_slot(h, 0);
            let (parents_buf, children_buf) = nodes.split_at_mut(child_off);
            let (pairs, _) = children_buf[..2 * n_parents].as_flattened().as_chunks::<32>();
            let eng = if n_parents >= 32 { &pub_bulk } else { &pub_oc };
            eng.compress_many_32_sequential_trunc16(pairs, t_ht_node(2, 0, h as u8, 0), &mut parents_buf[parent_off..parent_off + n_parents]);
        }
        t_h2 += s7.elapsed().as_nanos();
    }
    let kg_tot = (t_prf + t_ch + t_otk0_ctr + t_otk0 + t_otk1 + t_otk2 + t_h1 + t_h2) as f64 / kg_reps as f64;
    println!("=== KEYGEN BREAKDOWN (total = {:.2} ms) ===", kg_tot / 1e6);
    for (k, v) in [
        ("WOTS_PRF (1.05M XOF)", t_prf),
        ("WOTS_CHAIN (12.58M)", t_ch),
        ("WOTS_OTK0 ctrs fill", t_otk0_ctr),
        ("WOTS_OTK0 (1.05M 64B)", t_otk0),
        ("WOTS_OTK1 (262k 64B)", t_otk1),
        ("WOTS_OTK2 (65k 64B)", t_otk2),
        ("HT_NODE h=1 (32k)", t_h1),
        ("HT_NODE h=2..16 (32k)", t_h2),
    ] {
        let ms = v as f64 / kg_reps as f64 / 1e6;
        println!("  {:24}: {:7.2} ms ({:5.1}%)", k, ms, 100.0 * ms / (kg_tot / 1e6));
    }

    // --- 2. VERIFY BREAKDOWN (2000 reps over 16 fresh sigs) ---
    let cfg = OptConfig { kg_tile: 64, fors_tile_leaves: 2048, wots_grind_batch: 64, l2_sib_bulk: true, verify_mode: VerifyMode::OrderOnlyPingPongP19 };
    let osk = OptSignet::from_seed(&seed, cfg);
    let vk = *osk.vk();
    let msg = [0xABu8; 64];
    let mut sigs = vec![[0u8; IMPRINT_LEN]; 16];
    for i in 0..16 {
        let mut r = [0x11u8; 32];
        r[0] = i as u8;
        osk.sign_deterministic(&r, &msg, &mut sigs[i]);
    }

    let mut vt = [0u128; 14];
    let vnames = [
        "01 K_1 + mu + H_SUBSET",
        "02 pub_th setup + P1(19)",
        "03 WOTS decode+scatter",
        "04 WOTS step1 (c3)",
        "05 WOTS step2 (c32)",
        "06 WOTS step3 + writeback",
        "07 OTK lvl0 (48)",
        "08 OTK lvl1 (12)",
        "09 OTK lvl2 (3)",
        "10 Merkle waves 0..6 (7x20)",
        "11 Merkle wave 7 (19)",
        "12 Merkle waves 8..9 (2x16)",
        "13 H_COMMIT (4+1)",
        "14 K_V + ct_eq",
    ];
    let vreps = 2000usize;
    for rep in 0..vreps {
        let sig = &sigs[rep & 15];
        let mut t = Instant::now();
        let kv_th = TreeHasher::new(Mode::Keyed(&vk)).on_this_core();
        let r: &[u8; 32] = sig[0..32].try_into().unwrap();
        let k_1 = *kv_th.compress_at(r, t_k_1()).as_bytes();
        let mu = hash_msg_slice(&k_1, &msg);
        let ctr_f = u32::from_le_bytes(sig[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
        let x0 = *kv_th.compress_at(&mu, t_h_subset(ctr_f)).as_bytes();
        let (j, fors_idx) = parse_subset_fast(&x0).unwrap();
        let mut ctr_w = [0u32; 3];
        for l in 0..3 { ctr_w[l] = u32::from_le_bytes(sig[WIRE_CTR_W_OFF + 4 * l..WIRE_CTR_W_OFF + 4 * l + 4].try_into().unwrap()); }
        let gi = [j, j >> 7, j >> 15];
        let tree = [j >> 7, j >> 15, 0];
        let leaf = [(j & 0x7F) as u16, ((j >> 7) & 0xFF) as u16, (j >> 15) as u16];
        vt[0] += t.elapsed().as_nanos(); t = Instant::now();

        let pk_seed: &[u8; 24] = sig[WIRE_PK_SEED_OFF..WIRE_PK_SEED_OFF + 24].try_into().unwrap();
        let pub_th = TreeHasher::new(Mode::Keyed(&expand_pub_key(pk_seed))).on_this_core();
        let (ckpt_slice, _) = sig[WIRE_CKPTS_OFF..WIRE_FORS_LEAVES_OFF].as_chunks::<N>();
        let ckpts = [ckpt_slice[0], ckpt_slice[1], ckpt_slice[2], ckpt_slice[3]];
        let (fors_raw, _) = sig[WIRE_FORS_LEAVES_OFF..WIRE_WOTS_OFF].as_chunks::<N>();
        let mut p1_in = [[0u8; N]; 19];
        let mut p1_ctr = [0u64; 19];
        p1_in[..16].copy_from_slice(fors_raw);
        for m in 0..16 { p1_ctr[m] = t_fors_leaf(j, (m * FORS_T + usize::from(fors_idx[m])) as u16); }
        for l in 0..3 { p1_in[16 + l] = ckpts[l]; p1_ctr[16 + l] = t_h_wots(l as u8, gi[l], ctr_w[l]); }
        let mut p1_out = [[0u8; N]; 19];
        pub_th.compress_many_at_trunc16(&p1_in, &p1_ctr, &mut p1_out);
        vt[1] += t.elapsed().as_nanos(); t = Instant::now();

        let mut digits = [[0u8; 64]; 3];
        for l in 0..3 { digits[l] = unpack_wots_digits_fast(&p1_out[16 + l]); }
        let (wots_chunks, _) = sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF].as_chunks::<N>();
        let mut cnt = [0usize; 4];
        for ld in &digits { for &d in ld { cnt[usize::from(d)] += 1; } }
        let c3 = cnt[3]; let c32 = c3 + cnt[2]; let n_nz = c32 + cnt[1];
        let mut cur_pos = [0usize, c32, c3, 0];
        let mut buf = [[0u8; N]; 192];
        let mut w_a = [[0u8; N]; 192];
        let mut w_b = [[0u8; N]; 192];
        let mut w_ctr = [0u64; 192];
        let mut w_dst = [0u16; 192];
        for l in 0..3 {
            let base_ctr = t_wots_chain(l as u8, gi[l], 0, 0);
            let base = l * 64;
            for c in 0..64 {
                let g = base + c; let d = digits[l][c];
                match d {
                    0 => buf[g] = wots_chunks[g],
                    2 => { let s = cur_pos[2]; cur_pos[2] = s + 1; w_b[s] = wots_chunks[g]; w_ctr[s] = base_ctr | ((c as u64) << 2) | 1; w_dst[s] = g as u16; }
                    _ => { let s = cur_pos[usize::from(d)]; cur_pos[usize::from(d)] = s + 1; w_a[s] = wots_chunks[g]; w_ctr[s] = base_ctr | ((c as u64) << 2) | u64::from(3 - d); w_dst[s] = g as u16; }
                }
            }
        }
        vt[2] += t.elapsed().as_nanos(); t = Instant::now();

        if c3 > 0 { pub_th.compress_many_at_trunc16(&w_a[..c3], &w_ctr[..c3], &mut w_b[..c3]); for x in &mut w_ctr[..c3] { *x += 1; } }
        vt[3] += t.elapsed().as_nanos(); t = Instant::now();

        if c32 > 0 { pub_th.compress_many_at_trunc16(&w_b[..c32], &w_ctr[..c32], &mut w_a[..c32]); for x in &mut w_ctr[..c32] { *x += 1; } }
        vt[4] += t.elapsed().as_nanos(); t = Instant::now();

        if n_nz > 0 { pub_th.compress_many_at_trunc16(&w_a[..n_nz], &w_ctr[..n_nz], &mut w_b[..n_nz]); for i in 0..n_nz { buf[usize::from(w_dst[i])] = w_b[i]; } }
        vt[5] += t.elapsed().as_nanos(); t = Instant::now();

        for l in 0..3 { let b = t_wots_otk(l as u8, gi[l], 0, 0); for q in 0..16 { w_ctr[l * 16 + q] = b + q as u64; } }
        pub_th.compress_many_at_trunc16(buf.as_flattened().as_chunks::<64>().0, &w_ctr[..48], &mut w_b[..48]);
        vt[6] += t.elapsed().as_nanos(); t = Instant::now();

        for l in 0..3 { let b = t_wots_otk(l as u8, gi[l], 1, 0); for q in 0..4 { w_ctr[l * 4 + q] = b + q as u64; } }
        pub_th.compress_many_at_trunc16(w_b[..48].as_flattened().as_chunks::<64>().0, &w_ctr[..12], &mut w_a[..12]);
        vt[7] += t.elapsed().as_nanos(); t = Instant::now();

        for l in 0..3 { w_ctr[l] = t_wots_otk(l as u8, gi[l], 2, 0); }
        let mut ht_leaves = [[0u8; N]; 3];
        pub_th.compress_many_at_trunc16(w_a[..12].as_flattened().as_chunks::<64>().0, &w_ctr[..3], &mut ht_leaves);
        vt[8] += t.elapsed().as_nanos(); t = Instant::now();

        let (sibs, _) = sig[WIRE_MERKLE_OFF..].as_chunks::<N>();
        let mut cur = [[0u8; N]; 20];
        cur[..16].copy_from_slice(&p1_out[..16]);
        cur[16] = ht_leaves[0]; cur[17] = ht_leaves[1]; cur[18] = ht_leaves[2]; cur[19] = ckpts[3];
        let mut m_in = [[0u8; 32]; 20];
        let mut m_ctr = [0u64; 20];
        let mut si = 0usize;
        for w in 0..7 {
            let h_u8 = (w + 1) as u8; let sm = 9 - w;
            for m in 0..16 { let idx = usize::from(fors_idx[m]) >> w; order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0); m_ctr[m] = t_fors_node(j, h_u8, ((m << sm) + (idx >> 1)) as u16); si += 1; }
            let i0 = usize::from(leaf[0]) >> w; order_pair_branchless(&mut m_in[16], &cur[16], &sibs[si], (i0 & 1) != 0); m_ctr[16] = t_ht_node(0, tree[0], h_u8, (i0 >> 1) as u16); si += 1;
            let i1 = usize::from(leaf[1]) >> w; order_pair_branchless(&mut m_in[17], &cur[17], &sibs[si], (i1 & 1) != 0); m_ctr[17] = t_ht_node(1, tree[1], h_u8, (i1 >> 1) as u16); si += 1;
            let i2 = usize::from(leaf[2]) >> w; order_pair_branchless(&mut m_in[18], &cur[18], &sibs[si], (i2 & 1) != 0); m_ctr[18] = t_ht_node(2, 0, h_u8, (i2 >> 1) as u16); si += 1;
            let ih = usize::from(leaf[2]) >> (8 + w); order_pair_branchless(&mut m_in[19], &cur[19], &sibs[si], (ih & 1) != 0); m_ctr[19] = t_ht_node(2, 0, (9 + w) as u8, (ih >> 1) as u16); si += 1;
            pub_th.compress_many_at_trunc16(&m_in, &m_ctr, &mut cur);
        }
        let cur_l0 = cur[16];
        vt[9] += t.elapsed().as_nanos(); t = Instant::now();

        {
            let w = 7; let h_u8 = 8u8; let sm = 2;
            for m in 0..16 { let idx = usize::from(fors_idx[m]) >> w; order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0); m_ctr[m] = t_fors_node(j, h_u8, ((m << sm) + (idx >> 1)) as u16); si += 1; }
            let i1 = usize::from(leaf[1]) >> w; order_pair_branchless(&mut m_in[16], &cur[17], &sibs[si], (i1 & 1) != 0); m_ctr[16] = t_ht_node(1, tree[1], h_u8, (i1 >> 1) as u16); si += 1;
            let i2 = usize::from(leaf[2]) >> w; order_pair_branchless(&mut m_in[17], &cur[18], &sibs[si], (i2 & 1) != 0); m_ctr[17] = t_ht_node(2, 0, h_u8, (i2 >> 1) as u16); si += 1;
            let ih = usize::from(leaf[2]) >> 15; order_pair_branchless(&mut m_in[18], &cur[19], &sibs[si], (ih & 1) != 0); m_ctr[18] = t_ht_node(2, 0, 16, (ih >> 1) as u16); si += 1;
            pub_th.compress_many_at_trunc16(&m_in[..19], &m_ctr[..19], &mut cur[..19]);
        }
        let (cur_l1, cur_l2_lo, cur_l2_hi) = (cur[16], cur[17], cur[18]);
        vt[10] += t.elapsed().as_nanos(); t = Instant::now();

        for w in 8..10 {
            let h_u8 = (w + 1) as u8; let sm = 9 - w;
            for m in 0..16 { let idx = usize::from(fors_idx[m]) >> w; order_pair_branchless(&mut m_in[m], &cur[m], &sibs[si], (idx & 1) != 0); m_ctr[m] = t_fors_node(j, h_u8, ((m << sm) + (idx >> 1)) as u16); si += 1; }
            pub_th.compress_many_at_trunc16(&m_in[..16], &m_ctr[..16], &mut cur[..16]);
        }
        vt[11] += t.elapsed().as_nanos(); t = Instant::now();

        let hc_ctr0 = [t_h_commit(j, 0, 0), t_h_commit(j, 0, 1), t_h_commit(j, 0, 2), t_h_commit(j, 0, 3)];
        let mut mid4 = [[0u8; N]; 4];
        pub_th.compress_many_at_trunc16(cur[..16].as_flattened().as_chunks::<64>().0, &hc_ctr0, &mut mid4);
        let val0: [u8; N] = pub_th.compress_at(mid4.as_flattened(), t_h_commit(j, 1, 0)).as_bytes()[..N].try_into().unwrap();
        vt[12] += t.elapsed().as_nanos(); t = Instant::now();

        let cvk = *pub_th.compress_at(&cur_l2_hi, t_k_v()).as_bytes();
        assert!(ct_eq_4_nodes_and_vk(&[val0, cur_l0, cur_l1, cur_l2_lo], &ckpts, &cvk, &vk));
        vt[13] += t.elapsed().as_nanos();
    }
    let vtot: f64 = vt.iter().sum::<u128>() as f64 / vreps as f64;
    println!("=== VERIFY BREAKDOWN (total = {:.0} ns) ===", vtot);
    for (name, &val) in vnames.iter().zip(vt.iter()) {
        let ns = val as f64 / vreps as f64;
        println!("  {:28}: {:6.0} ns ({:5.1}%)", name, ns, 100.0 * ns / vtot);
    }
}
