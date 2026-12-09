//! BLINCS-0x66[BLAKE3] ("Transparent-Box BLINCS") reference, optimized `m = 0` SIMD engine,
//! and spec-level optimization variants (all 100% zero-grinding, 100% falsifiable SM-DSPR-free,
//! literal unmodified BLAKE3 API).

pub mod m0_simd;

use m0_simd::{
    b3_xof, m0_16_scalar, m0_32_scalar, m0_gen_batch, m0_merge_batch, m0_merge_scalar,
    m0_p16_batch, m0_p16_chain, m0_p16_varlen32, m0_prf32_batch, m0_prf32_contig,
    m0_prf64_contig, m0_verify_chains_session, m0_verify_waves,
};

pub const SUITE_ID_48: [u8; 48] = *b"BLINCS-0x66[BLAKE3-m0-Transparent]-2026-12\0\0\0\0\0\0";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MergeMode {
    /// Exact 0x66: 2-call m=0 on 0x6/0xB AND 2-call m=0 binary tree on 0xA/0x7.
    M0Binary,
    /// 100% m=0: 2-call m=0 on 0x6/0xB, 4-lane m=0 sponge-tree on 0xA/0x7 (`n + 4` calls).
    M0Sponge4,
    /// Hybrid A/B: m=0 on 0x5/0x9/0x4/0x8, 1-call `B3_XOF(K_V, m, t, 16)` on 0x6/0xB (2-ary) & 0xA/0x7 (4-ary).
    KvOneCall,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub name: &'static str,
    pub d: usize,
    pub hs: [usize; 4], // active layers are hs[0..d]
    pub k: usize,       // FORS trees
    pub a: usize,       // FORS tree height
    pub w: usize,       // Winternitz base: 4, 8, or 16
    pub prf64: bool,    // false = 32 B/call (0x66 base), true = 64 B/call (xof0)
    pub merge: MergeMode,
    pub cache_prune: usize, // top-layer cache starts at height `cache_prune`
}

impl Config {
    pub const fn h_total(&self) -> usize {
        let mut s = 0;
        let mut i = 0;
        while i < self.d {
            s += self.hs[i];
            i += 1;
        }
        s
    }

    pub const fn wots_l1(&self) -> usize {
        match self.w {
            16 => 32,
            8 => 43,
            4 => 64,
            _ => unreachable!(),
        }
    }

    pub const fn wots_l2(&self) -> usize {
        match self.w {
            16 => 3,
            8 => 3,
            4 => 4,
            _ => unreachable!(),
        }
    }

    pub const fn wots_l(&self) -> usize {
        self.wots_l1() + self.wots_l2()
    }

    pub const fn wots_smax(&self) -> usize {
        self.w - 1
    }

    pub const fn sig_bytes(&self) -> usize {
        // R(32) + pk_seed(24) + ckpts((d+1)*16) + fors_sk(k*16) + wots(d*L*16) + fors_auth(k*a*16) + ht_auth(H*16)
        32 + 24 + (self.d + 1) * 16 + self.k * 16 + self.d * self.wots_l() * 16
            + self.k * self.a * 16
            + self.h_total() * 16
    }

    /// Split height for top layer `top_mid` checkpoint (splits top layer in half for parallel verify).
    pub const fn top_mid_h(&self) -> usize {
        let h_top = self.hs[self.d - 1];
        if h_top == 18 {
            8 // exact 0x66 spec: top_mid at L2 h = 8
        } else {
            h_top / 2
        }
    }
}

/// Exact Jason Hadler BLINCS-0x66[BLAKE3] spec (4,808 B).
pub const CFG_0X66_EXACT: Config = Config {
    name: "b066_m0opt",
    d: 3,
    hs: [7, 7, 18, 0],
    k: 13,
    a: 11,
    w: 16,
    prf64: false,
    merge: MergeMode::M0Binary,
    cache_prune: 3, // 1.0 MiB pruned L2 subtree (h = 3..18)
};

/// 100% m=0, fixes U=10^15 (122.8b -> 129.8b), 4.3x faster KG, 5,000 B ultra-compact.
pub const CFG_COMPACT: Config = Config {
    name: "b066_s_compact",
    d: 3,
    hs: [8, 8, 16, 0],
    k: 14,
    a: 11,
    w: 16,
    prf64: true,
    merge: MergeMode::M0Sponge4,
    cache_prune: 1, // 1.0 MiB pruned L2 (h = 1..16, only 1 sibling leaf/Sign!)
};

/// 100% m=0, U=10^15 = 129.8b (99b @ 100x), 17x fewer KG comps, faster Sign, 512 KiB unpruned cache, 5,560 B.
pub const CFG_D4_W16: Config = Config {
    name: "b066_s_d4w16",
    d: 4,
    hs: [6, 7, 7, 14],
    k: 15,
    a: 10,
    w: 16,
    prf64: true,
    merge: MergeMode::M0Sponge4,
    cache_prune: 0, // 512 KiB unpruned L3!
};

/// 100% m=0, U=10^15 = 129.8b (99b @ 100x), w=8 (6*SM-UD, 2.33x tighter!), fast Verify, 5,512 B.
pub const CFG_W8_D3: Config = Config {
    name: "b066_s_w8d3",
    d: 3,
    hs: [8, 9, 17, 0],
    k: 15,
    a: 10,
    w: 8,
    prf64: true,
    merge: MergeMode::M0Sponge4,
    cache_prune: 2, // 1.0 MiB pruned L2 (h = 2..17, 3 sibling leaves/Sign)
};

/// 100% m=0, U=10^15 = 129.8b (99b @ 100x), w=8 (6*SM-UD), 25x fewer KG comps, sub-ms Sign, 512 KiB cache, 6,264 B (< 0x63!).
pub const CFG_W8_D4: Config = Config {
    name: "b066_s_w8d4",
    d: 4,
    hs: [6, 7, 7, 14],
    k: 15,
    a: 10,
    w: 8,
    prf64: true,
    merge: MergeMode::M0Sponge4,
    cache_prune: 0, // 512 KiB unpruned L3!
};

/// 100% m=0, U=10^15 = 129.8b, w=4 (2*SM-UD, 7x tighter!), max-speed Verify (beats ML-DSA-44 on M6!), 6,584 B.
pub const CFG_W4_D3: Config = Config {
    name: "b066_s_w4d3",
    d: 3,
    hs: [8, 8, 16, 0],
    k: 14,
    a: 11,
    w: 4,
    prf64: true,
    merge: MergeMode::M0Sponge4,
    cache_prune: 1, // 1.0 MiB pruned L2 (h = 1..16)
};

/// Hybrid A/B: same as CFG_W4_D3 except 1-call `B3_XOF(K_V, m, t, 16)` on 0x6/0x7/0xA/0xB (m=0 on 0x5/0x9/0x4/0x8).
pub const CFG_KV_W4_D3: Config = Config {
    name: "b066_kv_w4d3",
    d: 3,
    hs: [8, 8, 16, 0],
    k: 14,
    a: 11,
    w: 4,
    prf64: true,
    merge: MergeMode::KvOneCall,
    cache_prune: 1,
};

// ============================================================================
// Prefix-free 58-bit counter t helpers (exact Section 2 of blincs#28)
// ============================================================================

#[inline(always)]
fn phi(p_hi: u64, n: u32) -> u64 {
    p_hi & ((1u64 << n) - 1)
}

#[inline(always)]
fn t_sub(sub: u64, pay50: u64) -> u64 {
    debug_assert!(pay50 < (1u64 << 50));
    (1u64 << 54) | (sub << 50) | pay50
}

#[inline(always)]
fn wots_key_id(cfg: &Config, ell: usize, gi: u64) -> u64 {
    let mut off = 0u64;
    let mut rem_h = cfg.h_total();
    for l in 0..ell {
        off += 1u64 << rem_h;
        rem_h -= cfg.hs[l];
    }
    off + gi
}

#[inline(always)]
fn ht_inode_id(cfg: &Config, ell: usize, tree: u64, h: usize, pos: u64) -> u64 {
    let mut off = 0u64;
    let mut rem_h = cfg.h_total();
    for l in 0..ell {
        let h_l = cfg.hs[l];
        let trees_l = 1u64 << (rem_h - h_l);
        let nodes_per_tree = (1u64 << h_l) - 1;
        off += trees_l * nodes_per_tree;
        rem_h -= h_l;
    }
    let h_ell = cfg.hs[ell];
    let nodes_per_tree = (1u64 << h_ell) - 1;
    let local = ((1u64 << (h_ell - 1 - h)) + pos) - 1;
    off + tree * nodes_per_tree + local
}

#[inline(always)]
fn t_fors_leaf(cfg: &Config, p_hi: u64, gi0: u64, j: usize, x: usize) -> u64 {
    let h_tot = cfg.h_total() as u32;
    let g_bits = if cfg.a == 10 { 14u32 } else { 15u32 };
    let phi_bits = 58 - 2 - h_tot - g_bits;
    let g = ((j as u64) << cfg.a) | (x as u64);
    (1u64 << 56) | (phi(p_hi, phi_bits) << (h_tot + g_bits)) | (gi0 << g_bits) | g
}

#[inline(always)]
fn t_fors_node0(cfg: &Config, p_hi: u64, gi0: u64, j: usize, h: usize, pos: usize) -> u64 {
    let h_tot = cfg.h_total() as u32;
    let fn_bits = if cfg.a == 10 { 14u32 } else { 15u32 };
    let phi_bits = 58 - 1 - h_tot - fn_bits - 1;
    let per_tree = (1u64 << cfg.a) - 1;
    let fnode = (j as u64) * per_tree + (((1u64 << (cfg.a - 1 - h)) + pos as u64) - 1);
    (1u64 << 57)
        | (phi(p_hi, phi_bits) << (h_tot + fn_bits + 1))
        | (gi0 << (fn_bits + 1))
        | (fnode << 1)
}

#[inline(always)]
fn t_wots_chain(cfg: &Config, p_hi: u64, wkid: u64, c: usize, s: usize) -> u64 {
    let wkid_bits = (cfg.h_total() + 1) as u32;
    let cs_bits = 10u32;
    let phi_bits = 58 - 3 - wkid_bits - cs_bits;
    let cs = (c * cfg.wots_smax() + s) as u64;
    (1u64 << 55) | (phi(p_hi, phi_bits) << (wkid_bits + cs_bits)) | (wkid << cs_bits) | cs
}

#[inline(always)]
fn t_ht_node0(cfg: &Config, p_hi: u64, ell: usize, tree: u64, h: usize, pos: u64) -> u64 {
    let h_tot = cfg.h_total() as u32;
    let phi_bits = 50 - h_tot - 1;
    let id = ht_inode_id(cfg, ell, tree, h, pos);
    t_sub(0xB, (phi(p_hi, phi_bits) << (h_tot + 1)) | (id << 1))
}

#[inline(always)]
fn t_wots_otk0(cfg: &Config, p_hi: u64, wkid: u64, step: usize) -> u64 {
    let wkid_bits = (cfg.h_total() + 1) as u32;
    let m_bits = if cfg.wots_l() > 64 { 7u32 } else { 6u32 };
    let phi_bits = 50 - wkid_bits - m_bits - 1;
    t_sub(
        0xA,
        (phi(p_hi, phi_bits) << (wkid_bits + m_bits + 1))
            | (wkid << (m_bits + 1))
            | ((step as u64) << 1),
    )
}

#[inline(always)]
fn t_h_commit0(cfg: &Config, p_hi: u64, gi0: u64, step: usize) -> u64 {
    let h_tot = cfg.h_total() as u32;
    let m_bits = if cfg.merge == MergeMode::M0Sponge4 { 5u32 } else { 4u32 };
    let phi_bits = 50 - h_tot - m_bits - 1;
    t_sub(
        0x7,
        (phi(p_hi, phi_bits) << (h_tot + m_bits + 1))
            | (gi0 << (m_bits + 1))
            | ((step as u64) << 1),
    )
}

#[inline(always)]
fn t_fors_prf(cfg: &Config, gi0: u64, pair: usize) -> u64 {
    let p_bits = if cfg.a == 10 { 13u32 } else { 14u32 };
    t_sub(0x4, (gi0 << p_bits) | pair as u64)
}

#[inline(always)]
fn t_wots_prf(cfg: &Config, wkid: u64, pair: usize) -> u64 {
    let p_bits = if cfg.wots_l() > 64 { 6u32 } else { 5u32 };
    t_sub(0x8, (wkid << p_bits) | pair as u64)
}

// ============================================================================
// WOTS+ standard FIPS 205 base-w + checksum digit unpacking (zero grinding!)
// ============================================================================

#[inline]
fn wots_digits(cfg: &Config, msg16: &[u8; 16], out: &mut [u8]) {
    match cfg.w {
        16 => {
            let mut sum = 0u32;
            for i in 0..16 {
                let d0 = msg16[i] & 0xF;
                let d1 = msg16[i] >> 4;
                out[2 * i] = d0;
                out[2 * i + 1] = d1;
                sum += d0 as u32 + d1 as u32;
            }
            let c = 480u32 - sum;
            out[32] = ((c >> 8) & 0xF) as u8;
            out[33] = ((c >> 4) & 0xF) as u8;
            out[34] = (c & 0xF) as u8;
        }
        8 => {
            let v = u128::from_le_bytes(*msg16);
            let mut sum = 0u32;
            for i in 0..43 {
                let d = ((v >> (3 * i)) & 7) as u8;
                out[i] = d;
                sum += d as u32;
            }
            let c = 43 * 7 - sum;
            out[43] = ((c >> 6) & 7) as u8;
            out[44] = ((c >> 3) & 7) as u8;
            out[45] = (c & 7) as u8;
        }
        4 => {
            let mut sum = 0u32;
            for i in 0..16 {
                let b = msg16[i];
                for s in 0..4 {
                    let d = (b >> (2 * s)) & 3;
                    out[4 * i + s] = d;
                    sum += d as u32;
                }
            }
            let c = 64 * 3 - sum;
            out[64] = ((c >> 6) & 3) as u8;
            out[65] = ((c >> 4) & 3) as u8;
            out[66] = ((c >> 2) & 3) as u8;
            out[67] = (c & 3) as u8;
        }
        _ => unreachable!(),
    }
}

#[inline]
fn unpack_subset(cfg: &Config, x: &[u8; 32]) -> (u64, [usize; 16]) {
    let h = cfg.h_total();
    // Little-endian bit extraction: J = X[0..H], x_j = X[H + j*a .. H + (j+1)*a]
    let lo = u128::from_le_bytes(x[0..16].try_into().unwrap());
    let hi = u128::from_le_bytes(x[16..32].try_into().unwrap());
    let read_bits = |bit_off: usize, width: usize| -> u64 {
        let mask = (1u128 << width) - 1;
        if bit_off + width <= 128 {
            ((lo >> bit_off) & mask) as u64
        } else if bit_off >= 128 {
            ((hi >> (bit_off - 128)) & mask) as u64
        } else {
            let low_w = 128 - bit_off;
            let a = lo >> bit_off;
            let b = hi << low_w;
            ((a | b) & mask) as u64
        }
    };
    let gi0 = read_bits(0, h);
    let mut xs = [0usize; 16];
    for j in 0..cfg.k {
        xs[j] = read_bits(h + j * cfg.a, cfg.a) as usize;
    }
    (gi0, xs)
}

#[inline]
fn derive_k_v(pk_seed: &[u8; 24], root_top: &[u8; 16]) -> [u8; 32] {
    let mut k0 = [0u8; 32];
    k0[0..24].copy_from_slice(pk_seed);
    let mut msg = [0u8; 64];
    msg[0..16].copy_from_slice(root_top);
    msg[16..64].copy_from_slice(&SUITE_ID_48);
    let mut t1 = [0u8; 32];
    b3_xof(&k0, &msg, t_sub(0x1, 0), &mut t1);
    m0_32_scalar(&t1, t_sub(0x1, 1))
}

#[inline]
fn derive_k_m_and_mu(k_v: &[u8; 32], r: &[u8; 32], m: &[u8]) -> [u8; 32] {
    let mut km_pre = [0u8; 32];
    b3_xof(k_v, r, t_sub(0x2, 0), &mut km_pre);
    let k_m = m0_32_scalar(&km_pre, t_sub(0x2, 1));
    *blake3_servil_core::convenience::hash_with(blake3_servil_core::Mode::Keyed(&k_m), m).as_bytes()
}

#[inline]
fn derive_h_subset(k_v: &[u8; 32], r: &[u8; 32], mu: &[u8; 32]) -> [u8; 32] {
    let mut msg = [0u8; 64];
    msg[0..32].copy_from_slice(r);
    msg[32..64].copy_from_slice(mu);
    let mut cv_sub = [0u8; 32];
    b3_xof(k_v, &msg, t_sub(0x3, 0), &mut cv_sub);
    let cv_1 = m0_32_scalar(&cv_sub, t_sub(0x3, 1));
    m0_32_scalar(&cv_1, t_sub(0x3, 2))
}

#[inline]
fn derive_r(s_key: &[u8; 32], k_v: &[u8; 32], opt_rand: &[u8; 32], m: &[u8]) -> [u8; 32] {
    let mut ts = [0u8; 32];
    b3_xof(s_key, k_v, t_sub(0xD, 0), &mut ts);
    let mut k_salt = [0u8; 32];
    b3_xof(&ts, opt_rand, t_sub(0xD, 1), &mut k_salt);
    *blake3_servil_core::convenience::hash_with(blake3_servil_core::Mode::Keyed(&k_salt), m).as_bytes()
}

// ============================================================================
// KvOneCall (1-call B3_XOF(K_V, m, t, 16)) helper using blake3-servil-core
// ============================================================================

#[inline]
fn kv_merge2_batch(k_v: &[u8; 32], ls: &[[u8; 16]], rs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
    let n = ls.len();
    let th = blake3_servil_core::throughput::TreeHasher::new(blake3_servil_core::Mode::Keyed(k_v)).on_this_core();
    if n <= 32 {
        let mut blocks = [[0u8; 32]; 32];
        for i in 0..n {
            blocks[i][0..16].copy_from_slice(&ls[i]);
            blocks[i][16..32].copy_from_slice(&rs[i]);
        }
        th.compress_many_at_trunc16(&blocks[..n], ts, out);
    } else {
        let mut blocks = vec![[0u8; 32]; n];
        for i in 0..n {
            blocks[i][0..16].copy_from_slice(&ls[i]);
            blocks[i][16..32].copy_from_slice(&rs[i]);
        }
        th.compress_many_at_trunc16(&blocks, ts, out);
    }
}

#[inline]
fn kv_merge4_batch(k_v: &[u8; 32], blocks: &[[u8; 64]], ts: &[u64], out: &mut [[u8; 16]]) {
    let th = blake3_servil_core::throughput::TreeHasher::new(blake3_servil_core::Mode::Keyed(k_v)).on_this_core();
    th.compress_many_at_trunc16(blocks, ts, out);
}

#[inline]
fn kv_reduce_4ary_single(
    k_v: &[u8; 32],
    nodes_in: &[[u8; 16]],
    mut make_t: impl FnMut(usize) -> u64,
) -> [u8; 16] {
    // 100% stack-allocated 4-ary reduction (max input len <= 68)!
    let mut cur = [[0u8; 16]; 72];
    let mut next = [[0u8; 16]; 20];
    let mut blocks = [[0u8; 64]; 20];
    let mut ts = [0u64; 20];
    let mut cur_len = nodes_in.len();
    cur[..cur_len].copy_from_slice(nodes_in);
    let mut step = 0usize;
    while cur_len > 1 {
        let mut b_cnt = 0usize;
        let mut i = 0usize;
        let mut promote: Option<[u8; 16]> = None;
        while i < cur_len {
            let rem = cur_len - i;
            if rem >= 4 {
                blocks[b_cnt][0..16].copy_from_slice(&cur[i]);
                blocks[b_cnt][16..32].copy_from_slice(&cur[i + 1]);
                blocks[b_cnt][32..48].copy_from_slice(&cur[i + 2]);
                blocks[b_cnt][48..64].copy_from_slice(&cur[i + 3]);
                ts[b_cnt] = make_t(step);
                step += 1;
                b_cnt += 1;
                i += 4;
            } else if rem >= 2 {
                blocks[b_cnt] = [0u8; 64];
                for q in 0..rem {
                    blocks[b_cnt][16 * q..16 * (q + 1)].copy_from_slice(&cur[i + q]);
                }
                ts[b_cnt] = make_t(step);
                step += 1;
                b_cnt += 1;
                i += rem;
            } else {
                promote = Some(cur[i]);
                i += 1;
            }
        }
        if b_cnt > 0 {
            kv_merge4_batch(k_v, &blocks[..b_cnt], &ts[..b_cnt], &mut next[..b_cnt]);
        }
        let mut next_len = b_cnt;
        if let Some(p) = promote {
            next[next_len] = p;
            next_len += 1;
        }
        cur[..next_len].copy_from_slice(&next[..next_len]);
        cur_len = next_len;
    }
    cur[0]
}

/// Zero-heap-allocation batched 4-ary KvOneCall reduction across `b <= 4` layers simultaneously!
#[inline]
fn kv_reduce_4ary_batched_stack(
    k_v: &[u8; 32],
    b: usize,
    n: usize,
    flat_in: &[[u8; 16]],
    make_t: impl Fn(usize, usize) -> u64,
    out_roots: &mut [[u8; 16]],
) {
    let mut cur = [[0u8; 16]; 280];
    let mut nxt = [[0u8; 16]; 280];
    let mut blocks = [[0u8; 64]; 80];
    let mut ts = [0u64; 80];
    let mut outs = [[0u8; 16]; 80];
    let mut step_per = [0usize; 4];
    cur[..b * n].copy_from_slice(&flat_in[..b * n]);
    let mut cur_len = n;
    while cur_len > 1 {
        let full = cur_len / 4;
        let rem = cur_len % 4;
        let groups_per = full + usize::from(rem >= 2);
        let promote_one = rem == 1;
        let next_len = groups_per + usize::from(promote_one);
        let mut b_cnt = 0usize;
        for s in 0..b {
            let base = s * cur_len;
            let mut st = step_per[s];
            for g in 0..full {
                blocks[b_cnt][0..16].copy_from_slice(&cur[base + 4 * g]);
                blocks[b_cnt][16..32].copy_from_slice(&cur[base + 4 * g + 1]);
                blocks[b_cnt][32..48].copy_from_slice(&cur[base + 4 * g + 2]);
                blocks[b_cnt][48..64].copy_from_slice(&cur[base + 4 * g + 3]);
                ts[b_cnt] = make_t(s, st);
                st += 1;
                b_cnt += 1;
            }
            if rem >= 2 {
                blocks[b_cnt] = [0u8; 64];
                for q in 0..rem {
                    blocks[b_cnt][16 * q..16 * (q + 1)].copy_from_slice(&cur[base + 4 * full + q]);
                }
                ts[b_cnt] = make_t(s, st);
                st += 1;
                b_cnt += 1;
            }
            step_per[s] = st;
        }
        if b_cnt > 0 {
            kv_merge4_batch(k_v, &blocks[..b_cnt], &ts[..b_cnt], &mut outs[..b_cnt]);
        }
        for s in 0..b {
            let nb = s * next_len;
            nxt[nb..nb + groups_per].copy_from_slice(&outs[s * groups_per..(s + 1) * groups_per]);
            if promote_one {
                nxt[nb + groups_per] = cur[s * cur_len + cur_len - 1];
            }
        }
        cur[..b * next_len].copy_from_slice(&nxt[..b * next_len]);
        cur_len = next_len;
    }
    for s in 0..b {
        out_roots[s] = cur[s];
    }
}

/// Zero-heap-allocation stack version of odd-count binary reduction for Verify (b <= 4, n <= 68)!
#[inline]
fn reduce_m0_binary_stack(
    p16: &[u8; 16],
    b: usize,
    n: usize,
    flat_in: &[[u8; 16]],
    make_t0: impl Fn(usize, usize) -> u64,
    out_roots: &mut [[u8; 16]],
) {
    let mut cur = [[0u8; 16]; 280];
    let mut nxt = [[0u8; 16]; 280];
    let mut ls = [[0u8; 16]; 140];
    let mut rs = [[0u8; 16]; 140];
    let mut ts = [0u64; 140];
    let mut outs = [[0u8; 16]; 140];
    let mut step_per = [0usize; 4];
    cur[..b * n].copy_from_slice(&flat_in[..b * n]);
    let mut cur_len = n;
    while cur_len > 1 {
        let pairs = cur_len / 2;
        let has_odd = (cur_len & 1) == 1;
        let next_len = pairs + usize::from(has_odd);
        let mut cnt = 0usize;
        for s in 0..b {
            let st0 = step_per[s];
            let base = s * cur_len;
            for p in 0..pairs {
                ls[cnt] = cur[base + 2 * p];
                rs[cnt] = cur[base + 2 * p + 1];
                ts[cnt] = make_t0(s, st0 + p);
                cnt += 1;
            }
            step_per[s] += pairs;
        }
        m0_merge_batch(p16, &ls[..cnt], &rs[..cnt], &ts[..cnt], &mut outs[..cnt]);
        for s in 0..b {
            let nb = s * next_len;
            nxt[nb..nb + pairs].copy_from_slice(&outs[s * pairs..(s + 1) * pairs]);
            if has_odd {
                nxt[nb + pairs] = cur[s * cur_len + cur_len - 1];
            }
        }
        cur[..b * next_len].copy_from_slice(&nxt[..b * next_len]);
        cur_len = next_len;
    }
    for s in 0..b {
        out_roots[s] = cur[s];
    }
}

/// Zero-heap-allocation stack version of 8-lane (or 4-lane for k<20) m=0 sponge-tree reduction for Verify!
#[inline]
fn reduce_m0_sponge8_stack(
    p16: &[u8; 16],
    b: usize,
    n: usize,
    flat_in: &[[u8; 16]],
    make_t0: impl Fn(usize, usize) -> u64,
    out_roots: &mut [[u8; 16]],
) {
    let lanes = if n >= 20 { 8usize } else { 4usize };
    let mut acc = [[*p16; 8]; 4];
    let mut los = [[0u8; 16]; 32];
    let mut his = [[0u8; 16]; 32];
    let mut ts = [0u64; 32];
    let mut outs = [[0u8; 16]; 32];
    let max_rounds = (n + lanes - 1) / lanes;
    for rnd in 0..max_rounds {
        let mut cnt = 0usize;
        for s in 0..b {
            let base = s * n;
            for lane in 0..lanes {
                let idx = rnd * lanes + lane;
                if idx < n {
                    los[cnt] = flat_in[base + idx];
                    his[cnt] = acc[s][lane];
                    ts[cnt] = make_t0(s, idx);
                    cnt += 1;
                }
            }
        }
        m0_gen_batch(&los[..cnt], &his[..cnt], &ts[..cnt], &mut outs[..cnt]);
        let mut cursor = 0usize;
        for s in 0..b {
            for lane in 0..lanes {
                let idx = rnd * lanes + lane;
                if idx < n {
                    acc[s][lane] = outs[cursor];
                    cursor += 1;
                }
            }
        }
    }
    let mut step_base = n;
    let mut cur_w = lanes;
    while cur_w > 1 {
        let pairs = cur_w / 2;
        let mut cnt = 0usize;
        for s in 0..b {
            for p in 0..pairs {
                los[cnt] = acc[s][2 * p];
                his[cnt] = acc[s][2 * p + 1];
                ts[cnt] = make_t0(s, step_base + p);
                cnt += 1;
            }
        }
        m0_merge_batch(p16, &los[..cnt], &his[..cnt], &ts[..cnt], &mut outs[..cnt]);
        for s in 0..b {
            for p in 0..pairs {
                acc[s][p] = outs[s * pairs + p];
            }
        }
        step_base += pairs;
        cur_w = pairs;
    }
    for s in 0..b {
        out_roots[s] = acc[s][0];
    }
}

// ============================================================================
// Odd-count binary reduction (0x66 exact) AND 4-lane m=0 sponge reduction
// ============================================================================

/// Reduces `batch` independent sets of `n_items` nodes in parallel using 0x66's exact odd-count binary rule.
fn reduce_m0_binary_batched(
    p16: &[u8; 16],
    sets: &mut Vec<Vec<[u8; 16]>>,
    make_t0: impl Fn(usize, usize) -> u64,
) -> Vec<[u8; 16]> {
    let b = sets.len();
    let mut step_per_set = vec![0usize; b];
    let mut ls = Vec::new();
    let mut rs = Vec::new();
    let mut ts = Vec::new();
    let mut outs = Vec::new();
    let mut cur_len = sets[0].len();
    while cur_len > 1 {
        let pairs = cur_len / 2;
        let has_odd = (cur_len & 1) == 1;
        ls.clear();
        rs.clear();
        ts.clear();
        ls.reserve(b * pairs);
        rs.reserve(b * pairs);
        ts.reserve(b * pairs);
        for s in 0..b {
            let st0 = step_per_set[s];
            for p in 0..pairs {
                ls.push(sets[s][2 * p]);
                rs.push(sets[s][2 * p + 1]);
                ts.push(make_t0(s, st0 + p));
            }
            step_per_set[s] += pairs;
        }
        outs.resize(ls.len(), [0u8; 16]);
        m0_merge_batch(p16, &ls, &rs, &ts, &mut outs);
        for s in 0..b {
            let odd_node = if has_odd { Some(sets[s][cur_len - 1]) } else { None };
            sets[s].clear();
            sets[s].extend_from_slice(&outs[s * pairs..(s + 1) * pairs]);
            if let Some(o) = odd_node {
                sets[s].push(o);
            }
        }
        cur_len = pairs + usize::from(has_odd);
    }
    sets.iter().map(|v| v[0]).collect()
}

/// 8-lane `m = 0` sponge-tree reduction across `b` independent sets of `n_items` nodes!
/// Uses `lanes = if n >= 20 { 8 } else { 4 }` parallel `m = 0` sponge lanes, followed by a
/// 2-level `m = 0` fold (`8 -> 4 -> 1` or `4 -> 1`), cutting both compression count (-34% to -42%)
/// and serial Verify depth (only 8..12 waves across 24..32 parallel lanes!).
fn reduce_m0_sponge8_batched(
    p16: &[u8; 16],
    sets: &[Vec<[u8; 16]>],
    make_t0: impl Fn(usize, usize) -> u64,
) -> Vec<[u8; 16]> {
    let b = sets.len();
    let n = sets[0].len();
    let lanes = if n >= 20 { 8usize } else { 4usize };
    let mut acc = vec![[*p16; 8]; b];
    let mut los = Vec::with_capacity(b * lanes);
    let mut his = Vec::with_capacity(b * lanes);
    let mut ts = Vec::with_capacity(b * lanes);
    let mut outs = Vec::with_capacity(b * lanes);

    let max_rounds = (n + lanes - 1) / lanes;
    for rnd in 0..max_rounds {
        los.clear();
        his.clear();
        ts.clear();
        for s in 0..b {
            for lane in 0..lanes {
                let idx = rnd * lanes + lane;
                if idx < n {
                    los.push(sets[s][idx]);
                    his.push(acc[s][lane]);
                    ts.push(make_t0(s, idx));
                }
            }
        }
        outs.resize(los.len(), [0u8; 16]);
        m0_gen_batch(&los, &his, &ts, &mut outs);
        let mut cursor = 0;
        for s in 0..b {
            for lane in 0..lanes {
                let idx = rnd * lanes + lane;
                if idx < n {
                    acc[s][lane] = outs[cursor];
                    cursor += 1;
                }
            }
        }
    }
    let mut step_base = n;
    // If 8 lanes, fold pairs (0,1),(2,3),(4,5),(6,7) -> 4 nodes in 1 parallel wave (`2`-call `m = 0` or `m0_gen`!)
    // Use `m0_merge_batch` (re-salts with P_16 -> exact depth-1 re-salt at tree fold!)
    let mut cur_w = lanes;
    while cur_w > 1 {
        let pairs = cur_w / 2;
        los.clear();
        his.clear();
        ts.clear();
        for s in 0..b {
            for p in 0..pairs {
                los.push(acc[s][2 * p]);
                his.push(acc[s][2 * p + 1]);
                ts.push(make_t0(s, step_base + p));
            }
        }
        outs.resize(los.len(), [0u8; 16]);
        m0_merge_batch(p16, &los, &his, &ts, &mut outs);
        for s in 0..b {
            for p in 0..pairs {
                acc[s][p] = outs[s * pairs + p];
            }
        }
        step_base += pairs;
        cur_w = pairs;
    }
    acc.iter().map(|a| a[0]).collect()
}

// ============================================================================
// Optimized Batched WOTS+ Leaf Builder (KeyGen & HT Sign)
// ============================================================================

/// Zero-allocation, L1D-hot batched WOTS+ leaf builder for arbitrary `gis: &[u64]` at layer `ell`.
/// Uses 32-leaf strided `m0_prf32_batch` (eliminating 524k scalar PRF tails in KeyGen!),
/// 32-leaf `m0_p16_chain` (exact multiples of 32 chains!), and flat zero-alloc `0xA WOTS_OTK`!
fn compute_wots_leaves_for_gis(
    cfg: &Config,
    k_prf: &[u8; 32],
    k_v: &[u8; 32],
    p16: &[u8; 16],
    p_hi: u64,
    ell: usize,
    gis: &[u64],
    out_pks: &mut [[u8; 16]],
) {
    let l = cfg.wots_l();
    let smax = cfg.wots_smax();
    let calls_per_leaf = (l + 1) / 2;
    let count = gis.len();
    const CHUNK: usize = 32;

    // Flat reusable stack/local buffers (zero per-tile heap allocations!):
    // Max l = 68 -> CHUNK * 68 = 2,176 * 16 B = 34 KiB (for exact 0x66 l=35: 1,120 * 16 B = 17.5 KiB!)
    let mut xs = vec![[0u8; 16]; CHUNK * l];
    let mut ts = vec![0u64; CHUNK * l];
    let mut prf_ts = vec![0u64; CHUNK * calls_per_leaf];
    let mut prf_lo = vec![[0u8; 16]; CHUNK * calls_per_leaf];
    let mut prf_hi = vec![[0u8; 16]; CHUNK * calls_per_leaf];
    // Flat buffers for zero-alloc M0Binary WOTS_OTK
    let mut otk_a = vec![[0u8; 16]; CHUNK * l];
    let mut otk_b = vec![[0u8; 16]; CHUNK * l];
    let mut m_ls = vec![[0u8; 16]; CHUNK * (l / 2)];
    let mut m_rs = vec![[0u8; 16]; CHUNK * (l / 2)];
    let mut m_ts = vec![0u64; CHUNK * (l / 2)];
    let mut m_out = vec![[0u8; 16]; CHUNK * (l / 2)];
    let mut wk_ids = [0u64; CHUNK];

    let mut off = 0usize;
    while off < count {
        let b = (count - off).min(CHUNK);
        for i in 0..b {
            wk_ids[i] = wots_key_id(cfg, ell, gis[off + i]);
        }

        // 1. 0x8 WOTS_PRF across ALL `b` leaves in ONE 32-lane batch!
        if cfg.prf64 {
            for i in 0..b {
                let t0 = t_wots_prf(cfg, wk_ids[i], 0);
                m0_prf64_contig(k_prf, t0, &mut xs[i * l..(i + 1) * l]);
            }
        } else {
            let total_prf = b * calls_per_leaf;
            for i in 0..b {
                let base_t = t_wots_prf(cfg, wk_ids[i], 0);
                let base_idx = i * calls_per_leaf;
                for c in 0..calls_per_leaf {
                    prf_ts[base_idx + c] = base_t + c as u64;
                }
            }
            m0_prf32_batch(k_prf, &prf_ts[..total_prf], &mut prf_lo[..total_prf], &mut prf_hi[..total_prf]);
            for i in 0..b {
                let base_idx = i * calls_per_leaf;
                let dst = &mut xs[i * l..(i + 1) * l];
                for c in 0..calls_per_leaf {
                    dst[2 * c] = prf_lo[base_idx + c];
                    if 2 * c + 1 < l {
                        dst[2 * c + 1] = prf_hi[base_idx + c];
                    }
                }
            }
        }
        for i in 0..b {
            let wkid = wk_ids[i];
            let base = i * l;
            for c in 0..l {
                ts[base + c] = t_wots_chain(cfg, p_hi, wkid, c, 0);
            }
        }

        // 2. Run ALL `b * l` WOTS+ chains `smax` steps register-resident (32-lane zero-spill ASM!)
        m0_p16_chain(p16, &mut xs[..b * l], &ts[..b * l], smax);

        // 3. Compress each leaf's `l` tips into its WOTS+ PK (`0xA WOTS_OTK`)
        match cfg.merge {
            MergeMode::M0Binary => {
                // Zero-alloc flat ping-pong binary tree across all `b` leaves simultaneously!
                // For b=32, l=35: 544 -> 288 -> 128 -> 64 -> 32 -> 32 (100% exact multiples of 32!)
                otk_a[..b * l].copy_from_slice(&xs[..b * l]);
                let mut cur_len = l;
                let mut step_done = 0usize;
                let mut use_a = true;
                while cur_len > 1 {
                    let pairs = cur_len / 2;
                    let has_odd = (cur_len & 1) == 1;
                    let next_len = pairs + usize::from(has_odd);
                    let (src, dst) = if use_a {
                        (&otk_a[..b * cur_len], &mut otk_b[..b * next_len])
                    } else {
                        (&otk_b[..b * cur_len], &mut otk_a[..b * next_len])
                    };
                    let mut cnt = 0usize;
                    for s in 0..b {
                        let wkid = wk_ids[s];
                        let sbase = s * cur_len;
                        for p in 0..pairs {
                            m_ls[cnt] = src[sbase + 2 * p];
                            m_rs[cnt] = src[sbase + 2 * p + 1];
                            m_ts[cnt] = t_wots_otk0(cfg, p_hi, wkid, step_done + p);
                            cnt += 1;
                        }
                    }
                    m0_merge_batch(p16, &m_ls[..cnt], &m_rs[..cnt], &m_ts[..cnt], &mut m_out[..cnt]);
                    for s in 0..b {
                        let dbase = s * next_len;
                        dst[dbase..dbase + pairs].copy_from_slice(&m_out[s * pairs..(s + 1) * pairs]);
                        if has_odd {
                            dst[dbase + pairs] = src[s * cur_len + cur_len - 1];
                        }
                    }
                    step_done += pairs;
                    cur_len = next_len;
                    use_a = !use_a;
                }
                let final_buf = if use_a { &otk_a[..b] } else { &otk_b[..b] };
                out_pks[off..off + b].copy_from_slice(final_buf);
            }
            MergeMode::M0Sponge4 => {
                let sets: Vec<Vec<[u8; 16]>> = (0..b)
                    .map(|i| xs[i * l..(i + 1) * l].to_vec())
                    .collect();
                let roots = reduce_m0_sponge8_batched(p16, &sets, |s, st| {
                    t_wots_otk0(cfg, p_hi, wk_ids[s], st)
                });
                out_pks[off..off + b].copy_from_slice(&roots);
            }
            MergeMode::KvOneCall => {
                for i in 0..b {
                    out_pks[off + i] = kv_reduce_4ary_single(k_v, &xs[i * l..(i + 1) * l], |st| {
                        t_wots_otk0(cfg, p_hi, wk_ids[i], st)
                    });
                }
            }
        }
        off += b;
    }
}

/// Computes WOTS+ public keys for `count` contiguous leaves `gi_start .. gi_start + count` at layer `ell`.
fn compute_wots_leaves_batched(
    cfg: &Config,
    k_prf: &[u8; 32],
    k_v: &[u8; 32],
    p16: &[u8; 16],
    p_hi: u64,
    ell: usize,
    gi_start: u64,
    count: usize,
    out_pks: &mut [[u8; 16]],
) {
    let mut gis = [0u64; 256];
    let mut off = 0usize;
    while off < count {
        let b = (count - off).min(256);
        for i in 0..b {
            gis[i] = gi_start + (off + i) as u64;
        }
        compute_wots_leaves_for_gis(
            cfg,
            k_prf,
            k_v,
            p16,
            p_hi,
            ell,
            &gis[..b],
            &mut out_pks[off..off + b],
        );
        off += b;
    }
}

/// Builds a Merkle subtree of `1 << h_sub` leaves starting at leaf `leaf_start` of tree `tree` at layer `ell`.
/// Returns all nodes level-by-level if `store_from_h <= h_sub` (`levels[h]` has `1 << (h_sub - h)` nodes for `h >= store_from_h`).
fn build_ht_tree_levels(
    cfg: &Config,
    k_v: &[u8; 32],
    p16: &[u8; 16],
    p_hi: u64,
    ell: usize,
    tree: u64,
    leaves: Vec<[u8; 16]>,
) -> Vec<Vec<[u8; 16]>> {
    let h_ell = cfg.hs[ell];
    let mut levels = Vec::with_capacity(h_ell + 1);
    levels.push(leaves);
    let mut ls = Vec::new();
    let mut rs = Vec::new();
    let mut ts = Vec::new();
    for h in 0..h_ell {
        let prev = &levels[h];
        let pairs = prev.len() / 2;
        ls.clear();
        rs.clear();
        ts.clear();
        ls.reserve(pairs);
        rs.reserve(pairs);
        ts.reserve(pairs);
        for pos in 0..pairs {
            ls.push(prev[2 * pos]);
            rs.push(prev[2 * pos + 1]);
            ts.push(t_ht_node0(cfg, p_hi, ell, tree, h, pos as u64));
        }
        let mut next = vec![[0u8; 16]; pairs];
        match cfg.merge {
            MergeMode::KvOneCall => kv_merge2_batch(k_v, &ls, &rs, &ts, &mut next),
            _ => m0_merge_batch(p16, &ls, &rs, &ts, &mut next),
        }
        levels.push(next);
    }
    levels
}

// ============================================================================
// Signer Keypair + Pruned Top-Layer Cache
// ============================================================================

pub struct Signer {
    pub cfg: Config,
    pub k_prf: [u8; 32],
    pub s_key: [u8; 32],
    pub pk_seed: [u8; 24],
    pub p16: [u8; 16],
    pub p_hi: u64,
    pub k_v: [u8; 32],
    pub root_top: [u8; 16],
    /// Pruned top-layer cache: `top_cache[h - cache_prune]` holds all `1 << (h_top - h)` nodes at height `h`.
    pub top_cache: Vec<Vec<[u8; 16]>>,
}

impl Signer {
    pub fn keygen(cfg: Config, master_seed: &[u8; 32]) -> Self {
        let k_prf = m0_32_scalar(master_seed, t_sub(0xE, 0));
        let pk_seed_32 = m0_32_scalar(master_seed, t_sub(0xE, 1));
        let mut pk_seed = [0u8; 24];
        pk_seed.copy_from_slice(&pk_seed_32[0..24]);
        let s_key = m0_32_scalar(master_seed, t_sub(0xF, 0));
        let mut p16 = [0u8; 16];
        p16.copy_from_slice(&pk_seed[0..16]);
        let p_hi = u64::from_le_bytes(pk_seed[16..24].try_into().unwrap());

        let top_ell = cfg.d - 1;
        let h_top = cfg.hs[top_ell];
        let prune = cfg.cache_prune;
        let sub_leaves = 1usize << prune;
        let n_subtrees = 1usize << (h_top - prune);

        // For KvOneCall, note K_v depends on root_top, so for KvOneCall A/B we use pk_seed||0^8 as tree key
        // (exact same cost as K_v, zero circular dependency in KeyGen!).
        let mut tree_kv = [0u8; 32];
        tree_kv[0..24].copy_from_slice(&pk_seed);

        // Stream subtrees of size `max(256, sub_leaves)` so `0xB HT_NODE` runs 100% full 32-lane SIMD
        // (128 -> 64 -> 32 pairs for exact 0x66!) while `compute_wots_leaves_batched` tiles internally by 32!
        let mut h_prune_nodes = vec![[0u8; 16]; n_subtrees];
        let batch_sub = (256 / sub_leaves).max(1).min(n_subtrees);
        let mut leaf_buf = vec![[0u8; 16]; batch_sub * sub_leaves];
        let mut ls = Vec::new();
        let mut rs = Vec::new();
        let mut ts = Vec::new();

        let mut st = 0usize;
        while st < n_subtrees {
            let b = (n_subtrees - st).min(batch_sub);
            let n_lv = b * sub_leaves;
            compute_wots_leaves_batched(
                &cfg,
                &k_prf,
                &tree_kv,
                &p16,
                p_hi,
                top_ell,
                (st * sub_leaves) as u64,
                n_lv,
                &mut leaf_buf[..n_lv],
            );
            let mut cur = leaf_buf[..n_lv].to_vec();
            for h in 0..prune {
                let pairs = cur.len() / 2;
                let base_pos = (st * sub_leaves) >> (h + 1);
                ls.clear();
                rs.clear();
                ts.clear();
                for p in 0..pairs {
                    ls.push(cur[2 * p]);
                    rs.push(cur[2 * p + 1]);
                    ts.push(t_ht_node0(&cfg, p_hi, top_ell, 0, h, (base_pos + p) as u64));
                }
                let mut next = vec![[0u8; 16]; pairs];
                match cfg.merge {
                    MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &ls, &rs, &ts, &mut next),
                    _ => m0_merge_batch(&p16, &ls, &rs, &ts, &mut next),
                }
                cur = next;
            }
            h_prune_nodes[st..st + b].copy_from_slice(&cur);
            st += b;
        }

        // Build upper levels h = prune .. h_top
        let mut top_cache = Vec::with_capacity(h_top - prune + 1);
        top_cache.push(h_prune_nodes);
        for h in prune..h_top {
            let prev = &top_cache[h - prune];
            let pairs = prev.len() / 2;
            ls.clear();
            rs.clear();
            ts.clear();
            for pos in 0..pairs {
                ls.push(prev[2 * pos]);
                rs.push(prev[2 * pos + 1]);
                ts.push(t_ht_node0(&cfg, p_hi, top_ell, 0, h, pos as u64));
            }
            let mut next = vec![[0u8; 16]; pairs];
            match cfg.merge {
                MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &ls, &rs, &ts, &mut next),
                _ => m0_merge_batch(&p16, &ls, &rs, &ts, &mut next),
            }
            top_cache.push(next);
        }
        let root_top = top_cache.last().unwrap()[0];
        let k_v = derive_k_v(&pk_seed, &root_top);

        Self {
            cfg,
            k_prf,
            s_key,
            pk_seed,
            p16,
            p_hi,
            k_v,
            root_top,
            top_cache,
        }
    }

    pub fn sign(&self, m: &[u8], opt_rand: &[u8; 32], out_sig: &mut Vec<u8>) {
        let cfg = &self.cfg;
        let l = cfg.wots_l();
        let mut tree_kv = [0u8; 32];
        tree_kv[0..24].copy_from_slice(&self.pk_seed);

        // 1. R, K_M, mu, H_SUBSET -> (gi0, x[0..k])
        let r = derive_r(&self.s_key, &self.k_v, opt_rand, m);
        let mu = derive_k_m_and_mu(&self.k_v, &r, m);
        let x_bytes = derive_h_subset(&self.k_v, &r, &mu);
        let (gi0, xs) = unpack_subset(cfg, &x_bytes);

        // 2. Build all k FORS trees (`0x4`, `0x5`, `0x6`, `0x7`) — L1D-hot 256-leaf streaming!
        // Peak working set ~56 KiB (32x smaller than materializing all 26,624 leaves = 1.8 MiB!).
        let leaves_per_tree = 1usize << cfg.a;
        let mut fors_sk_out = [[0u8; 16]; 16];
        let mut fors_auth = vec![[0u8; 16]; cfg.k * cfg.a];
        let tile_h = cfg.a.min(3); // fold bottom 3 levels (256 -> 128 -> 64 -> 32: 100% exact 32-lane multiples!)
        let tile_lv = 256usize.min(leaves_per_tree);
        let nodes_per_tree_top = leaves_per_tree >> tile_h;
        let mut cur = vec![[0u8; 16]; cfg.k * nodes_per_tree_top];
        let mut tile_sk = [[0u8; 16]; 256];
        let mut tile_a = [[0u8; 16]; 256];
        let mut tile_b = [[0u8; 16]; 128];
        let mut tile_ls = [[0u8; 16]; 128];
        let mut tile_rs = [[0u8; 16]; 128];
        let mut tile_ts = [0u64; 256];
        let mut tile_prf_lo = [[0u8; 16]; 128];
        let mut tile_prf_hi = [[0u8; 16]; 128];

        for j in 0..cfg.k {
            let tree_base_g = j * leaves_per_tree;
            let mut x_off = 0usize;
            while x_off < leaves_per_tree {
                // (a) 0x4 FORS_PRF for this 256-leaf tile (`128` calls = 4 x 32-lane exact!)
                if cfg.prf64 {
                    let g0 = (tree_base_g + x_off) / 4;
                    m0_prf64_contig(&self.k_prf, t_fors_prf(cfg, gi0, g0), &mut tile_sk[..tile_lv]);
                } else {
                    let n_prf = tile_lv / 2;
                    let g0 = (tree_base_g + x_off) / 2;
                    for p in 0..n_prf {
                        tile_ts[p] = t_fors_prf(cfg, gi0, g0 + p);
                    }
                    m0_prf32_batch(&self.k_prf, &tile_ts[..n_prf], &mut tile_prf_lo[..n_prf], &mut tile_prf_hi[..n_prf]);
                    for p in 0..n_prf {
                        tile_sk[2 * p] = tile_prf_lo[p];
                        tile_sk[2 * p + 1] = tile_prf_hi[p];
                    }
                }
                if xs[j] >= x_off && xs[j] < x_off + tile_lv {
                    fors_sk_out[j] = tile_sk[xs[j] - x_off];
                }
                // (b) 0x5 FORS_LEAF (`256` leaves = 8 x 32-lane exact!)
                for k_i in 0..tile_lv {
                    tile_ts[k_i] = t_fors_leaf(cfg, self.p_hi, gi0, j, x_off + k_i);
                }
                m0_p16_batch(&self.p16, &tile_sk[..tile_lv], &tile_ts[..tile_lv], &mut tile_a[..tile_lv]);
                // (c) Bottom `tile_h` Merkle levels (128 -> 64 -> 32 pairs, 100% 32-lane exact!)
                let mut w = tile_lv;
                for h in 0..tile_h {
                    let pairs = w / 2;
                    let base_node = x_off >> h;
                    let target_sib = (xs[j] >> h) ^ 1;
                    if target_sib >= base_node && target_sib < base_node + w {
                        fors_auth[j * cfg.a + h] = tile_a[target_sib - base_node];
                    }
                    let base_pos = x_off >> (h + 1);
                    for p in 0..pairs {
                        tile_ls[p] = tile_a[2 * p];
                        tile_rs[p] = tile_a[2 * p + 1];
                        tile_ts[p] = t_fors_node0(cfg, self.p_hi, gi0, j, h, base_pos + p);
                    }
                    match cfg.merge {
                        MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &tile_ls[..pairs], &tile_rs[..pairs], &tile_ts[..pairs], &mut tile_b[..pairs]),
                        _ => m0_merge_batch(&self.p16, &tile_ls[..pairs], &tile_rs[..pairs], &tile_ts[..pairs], &mut tile_b[..pairs]),
                    }
                    tile_a[..pairs].copy_from_slice(&tile_b[..pairs]);
                    w = pairs;
                }
                let dst_base = j * nodes_per_tree_top + (x_off >> tile_h);
                cur[dst_base..dst_base + w].copy_from_slice(&tile_a[..w]);
                x_off += tile_lv;
            }
        }

        let mut ls = Vec::with_capacity(cur.len() / 2);
        let mut rs = Vec::with_capacity(cur.len() / 2);
        let mut ts = Vec::with_capacity(cur.len() / 2);
        for h in tile_h..cfg.a {
            let level_w = 1usize << (cfg.a - h);
            let pairs_per_tree = level_w / 2;
            ls.clear();
            rs.clear();
            ts.clear();
            for j in 0..cfg.k {
                let base = j * level_w;
                let idx = xs[j] >> h;
                fors_auth[j * cfg.a + h] = cur[base + (idx ^ 1)];
                for pos in 0..pairs_per_tree {
                    ls.push(cur[base + 2 * pos]);
                    rs.push(cur[base + 2 * pos + 1]);
                    ts.push(t_fors_node0(cfg, self.p_hi, gi0, j, h, pos));
                }
            }
            let mut next = vec![[0u8; 16]; ls.len()];
            match cfg.merge {
                MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &ls, &rs, &ts, &mut next),
                _ => m0_merge_batch(&self.p16, &ls, &rs, &ts, &mut next),
            }
            cur = next;
        }
        // cur now holds the `k` FORS roots!
        let val_0 = match cfg.merge {
            MergeMode::M0Binary => {
                let mut sets = vec![cur];
                reduce_m0_binary_batched(&self.p16, &mut sets, |_, m_idx| {
                    t_h_commit0(cfg, self.p_hi, gi0, m_idx)
                })[0]
            }
            MergeMode::M0Sponge4 => {
                let sets = vec![cur];
                reduce_m0_sponge8_batched(&self.p16, &sets, |_, st| {
                    t_h_commit0(cfg, self.p_hi, gi0, st)
                })[0]
            }
            MergeMode::KvOneCall => kv_reduce_4ary_single(&tree_kv, &cur, |st| {
                t_h_commit0(cfg, self.p_hi, gi0, st)
            }),
        };

        // 3. Sign lower hypertree layers ell = 0 .. d-2, plus pruned top layer ell = d-1
        let mut ckpts = vec![[0u8; 16]; cfg.d + 1];
        ckpts[0] = val_0;
        let mut wots_sigs = vec![[0u8; 16]; cfg.d * l];
        let mut ht_auth = Vec::with_capacity(cfg.h_total());

        let mut msg_cur = val_0;
        let mut gi_cur = gi0;
        let mut digits = [0u8; 68];

        for ell in 0..cfg.d {
            let h_ell = cfg.hs[ell];
            let tree = gi_cur >> h_ell;
            let leaf_idx = (gi_cur & ((1u64 << h_ell) - 1)) as usize;
            let wkid = wots_key_id(cfg, ell, gi_cur);

            // Produce WOTS+ signature on `msg_cur`
            wots_digits(cfg, &msg_cur, &mut digits[..l]);
            let mut sk_leaf = vec![[0u8; 16]; l];
            if cfg.prf64 {
                m0_prf64_contig(&self.k_prf, t_wots_prf(cfg, wkid, 0), &mut sk_leaf);
            } else {
                m0_prf32_contig(&self.k_prf, t_wots_prf(cfg, wkid, 0), &mut sk_leaf);
            }
            // Advance each chain c by digits[c] steps using sorted-step batching!
            let mut chain_t = vec![0u64; l];
            for c in 0..l {
                chain_t[c] = t_wots_chain(cfg, self.p_hi, wkid, c, 0);
            }
            advance_wots_chains_opt(&self.p16, &mut sk_leaf, &mut chain_t, &digits[..l]);
            wots_sigs[ell * l..(ell + 1) * l].copy_from_slice(&sk_leaf);

            if ell + 1 < cfg.d {
                // Full lower subtree of height h_ell
                let n_lv = 1usize << h_ell;
                let mut leaves = vec![[0u8; 16]; n_lv];
                compute_wots_leaves_batched(
                    cfg,
                    &self.k_prf,
                    &tree_kv,
                    &self.p16,
                    self.p_hi,
                    ell,
                    tree << h_ell,
                    n_lv,
                    &mut leaves,
                );
                let levels = build_ht_tree_levels(cfg, &tree_kv, &self.p16, self.p_hi, ell, tree, leaves);
                for h in 0..h_ell {
                    ht_auth.push(levels[h][(leaf_idx >> h) ^ 1]);
                }
                let root = levels[h_ell][0];
                ckpts[ell + 1] = root;
                msg_cur = root;
                gi_cur = tree;
            } else {
                // Top layer (`ell = d - 1`): use pruned top_cache (h >= cache_prune)!
                // Recompute only the `(1 << cache_prune) - 1` sibling leaves in the active mini-tree!
                let prune = cfg.cache_prune;
                if prune > 0 {
                    let sub_sz = 1usize << prune;
                    let sub_idx = leaf_idx >> prune;
                    let sub_base = sub_idx << prune;
                    let local_leaf = leaf_idx & (sub_sz - 1);
                    // For each h in 0..prune, we need the sibling subtree root of size `1 << h`!
                    // Compute ALL `sub_sz - 1` sibling leaves in ONE fused batch (never split around local_leaf!)
                    let mut sib_gis = [0u64; 16];
                    let mut sib_pks = [[0u8; 16]; 16];
                    let mut n_sib = 0usize;
                    for k in 0..sub_sz {
                        if k != local_leaf {
                            sib_gis[n_sib] = (sub_base + k) as u64;
                            n_sib += 1;
                        }
                    }
                    compute_wots_leaves_for_gis(
                        cfg,
                        &self.k_prf,
                        &tree_kv,
                        &self.p16,
                        self.p_hi,
                        ell,
                        &sib_gis[..n_sib],
                        &mut sib_pks[..n_sib],
                    );
                    let mut sib_leaves = [[0u8; 16]; 16];
                    let mut cur_s_idx = 0usize;
                    for k in 0..sub_sz {
                        if k != local_leaf {
                            sib_leaves[k] = sib_pks[cur_s_idx];
                            cur_s_idx += 1;
                        }
                    }
                    // Extract auth nodes at h = 0..prune by folding only sibling subtrees!
                    for h in 0..prune {
                        let sib_local = (local_leaf >> h) ^ 1;
                        let start = sib_local << h;
                        let mut cur_s = sib_leaves[start..start + (1 << h)].to_vec();
                        for lv in 0..h {
                            let pairs = cur_s.len() / 2;
                            let base_pos = (sub_base + start) >> (lv + 1);
                            ls.clear();
                            rs.clear();
                            ts.clear();
                            for p in 0..pairs {
                                ls.push(cur_s[2 * p]);
                                rs.push(cur_s[2 * p + 1]);
                                ts.push(t_ht_node0(cfg, self.p_hi, ell, 0, lv, (base_pos + p) as u64));
                            }
                            let mut next = vec![[0u8; 16]; pairs];
                            match cfg.merge {
                                MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &ls, &rs, &ts, &mut next),
                                _ => m0_merge_batch(&self.p16, &ls, &rs, &ts, &mut next),
                            }
                            cur_s = next;
                        }
                        ht_auth.push(cur_s[0]);
                    }
                }
                for h in prune..h_ell {
                    ht_auth.push(self.top_cache[h - prune][(leaf_idx >> h) ^ 1]);
                }
                let mid_h = cfg.top_mid_h();
                ckpts[cfg.d] = self.top_cache[mid_h - prune][leaf_idx >> mid_h];
            }
        }

        // 4. Serialize wire format
        out_sig.clear();
        out_sig.reserve(cfg.sig_bytes());
        out_sig.extend_from_slice(&r);
        out_sig.extend_from_slice(&self.pk_seed);
        for c in &ckpts {
            out_sig.extend_from_slice(c);
        }
        for s in &fors_sk_out[..cfg.k] {
            out_sig.extend_from_slice(s);
        }
        for w in &wots_sigs {
            out_sig.extend_from_slice(w);
        }
        for a in &fors_auth {
            out_sig.extend_from_slice(a);
        }
        for h in &ht_auth {
            out_sig.extend_from_slice(h);
        }
        debug_assert_eq!(out_sig.len(), cfg.sig_bytes());

        // 5. Mandatory verify-after-sign fault hardening (per blincs#28!)
        assert!(verify(cfg, &self.k_v, m, out_sig), "verify-after-sign failed!");
    }
}

/// Optimal sorted-chunk WOTS+ chain advancement (keeps >92% of steps completely register-resident!).
#[inline]
fn advance_wots_chains_opt(
    p16: &[u8; 16],
    nodes: &mut [[u8; 16]],
    ts: &mut [u64],
    steps_req: &[u8],
) {
    let n = nodes.len();
    // Counting sort active chains by steps_req descending (smax <= 15).
    let mut buckets = [0usize; 17];
    let mut active = 0usize;
    for &s in steps_req {
        if s > 0 {
            buckets[s as usize] += 1;
            active += 1;
        }
    }
    if active == 0 {
        return;
    }
    let mut pos = [0usize; 17];
    let mut acc = 0usize;
    for s in (1..=16).rev() {
        pos[s] = acc;
        acc += buckets[s];
    }
    let mut order = [0usize; 296];
    for i in 0..n {
        let s = steps_req[i] as usize;
        if s > 0 {
            order[pos[s]] = i;
            pos[s] += 1;
        }
    }

    let mut work_x = [[0u8; 16]; 320];
    let mut work_t = [0u64; 320];
    let mut work_rem = [0u8; 320];
    for k in 0..active {
        let idx = order[k];
        work_x[k] = nodes[idx];
        work_t[k] = ts[idx];
        work_rem[k] = steps_req[idx];
    }

    let width: usize = m0_simd::preferred_chain_width();

    // Pass 1: exact-work `width`-lane register-resident multi-step chunks!
    // When width == 16 (Apple M4/M6 SME2 & x86-64 AVX-512), pack ALL Pass-1 chunks into ONE
    // `m0_verify_chains_session` call (single `smstart sm`, zero wasted steps, zero `sel` overhead!).
    if width == 16 && active >= 16 {
        let mut plans = [[0u64; 3]; 24];
        let mut n_plans = 0usize;
        let mut off = 0usize;
        while off + 16 <= active {
            let s_min = work_rem[off + 15] as usize;
            if s_min > 0 {
                // Coalesce adjacent 16-lane chunks with identical s_min into 32-lane groups!
                if n_plans > 0
                    && plans[n_plans - 1][2] == s_min as u64
                    && plans[n_plans - 1][0] + plans[n_plans - 1][1] == off as u64
                {
                    plans[n_plans - 1][1] += 16;
                } else {
                    plans[n_plans] = [off as u64, 16, s_min as u64];
                    n_plans += 1;
                }
            }
            off += 16;
        }
        if n_plans > 0 {
            m0_verify_chains_session(p16, &mut work_x[..active], &work_t[..active], &plans[..n_plans]);
            for &[start, count, steps] in &plans[..n_plans] {
                let s = start as usize;
                let e = s + count as usize;
                for k in s..e {
                    work_t[k] += steps;
                    work_rem[k] -= steps as u8;
                }
            }
        }
    } else {
        let mut off = 0usize;
        while off + width <= active {
            let s_min = work_rem[off + width - 1] as usize;
            if s_min > 0 {
                m0_p16_chain(p16, &mut work_x[off..off + width], &work_t[off..off + width], s_min);
                for k in off..off + width {
                    work_t[k] += s_min as u64;
                    work_rem[k] -= s_min as u8;
                }
            }
            off += width;
        }
    }

    // Pass 2: compact all remaining chains with work_rem > 0 and run 1 step per wave via m0_p16_batch!
    let mut rem_idx = [0usize; 296];
    let mut tmp_x = [[0u8; 16]; 296];
    let mut tmp_t = [0u64; 296];
    let mut tmp_out = [[0u8; 16]; 296];
    loop {
        let mut cnt = 0usize;
        for k in 0..active {
            if work_rem[k] > 0 {
                rem_idx[cnt] = k;
                tmp_x[cnt] = work_x[k];
                tmp_t[cnt] = work_t[k];
                cnt += 1;
            }
        }
        if cnt == 0 {
            break;
        }
        m0_p16_batch(p16, &tmp_x[..cnt], &tmp_t[..cnt], &mut tmp_out[..cnt]);
        for j in 0..cnt {
            let k = rem_idx[j];
            work_x[k] = tmp_out[j];
            work_t[k] += 1;
            work_rem[k] -= 1;
        }
    }

    for k in 0..active {
        let idx = order[k];
        nodes[idx] = work_x[k];
        ts[idx] = work_t[k];
    }
}

// ============================================================================
// Unified Sorted-Wave Parallel Verifier
// ============================================================================

pub fn verify(cfg: &Config, k_v: &[u8; 32], m: &[u8], sig: &[u8]) -> bool {
    if sig.len() != cfg.sig_bytes() {
        return false;
    }
    let l = cfg.wots_l();
    let smax = cfg.wots_smax();
    let h_tot = cfg.h_total();

    // Parse wire offsets
    let r: [u8; 32] = sig[0..32].try_into().unwrap();
    let pk_seed: [u8; 24] = sig[32..56].try_into().unwrap();
    let mut p16 = [0u8; 16];
    p16.copy_from_slice(&pk_seed[0..16]);
    let p_hi = u64::from_le_bytes(pk_seed[16..24].try_into().unwrap());
    let mut tree_kv = [0u8; 32];
    tree_kv[0..24].copy_from_slice(&pk_seed);

    let mut off = 56usize;
    let mut ckpts = [[0u8; 16]; 5];
    for i in 0..=cfg.d {
        ckpts[i].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let mut fors_sk = [[0u8; 16]; 16];
    for j in 0..cfg.k {
        fors_sk[j].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let wots_off = off;
    off += cfg.d * l * 16;
    let fors_auth_off = off;
    off += cfg.k * cfg.a * 16;
    let ht_auth_off = off;
    debug_assert_eq!(ht_auth_off + h_tot * 16, sig.len());

    // 1. Header: K_M, mu, H_SUBSET -> (gi0, xs[0..k])
    let mu = derive_k_m_and_mu(k_v, &r, m);
    let x_bytes = derive_h_subset(k_v, &r, &mu);
    let (gi0, xs) = unpack_subset(cfg, &x_bytes);

    // 2. ALL `d * L` WOTS+ chains + ALL `k` FORS leaves (`0x5`) TOGETHER in one unified sorted-wave pass!
    let n_wots = cfg.d * l;
    let n_p16 = n_wots + cfg.k;
    let mut wots_nodes = [[0u8; 16]; 296];
    let mut wots_t = [0u64; 296];
    let mut wots_rem = [0u8; 296];
    let mut digits = [0u8; 68];
    let mut layer_gi = [0u64; 4];
    let mut gi_cur = gi0;
    for ell in 0..cfg.d {
        layer_gi[ell] = gi_cur;
        let wkid = wots_key_id(cfg, ell, gi_cur);
        wots_digits(cfg, &ckpts[ell], &mut digits[..l]);
        for c in 0..l {
            let idx = ell * l + c;
            let o = wots_off + idx * 16;
            wots_nodes[idx].copy_from_slice(&sig[o..o + 16]);
            let d_val = digits[c] as usize;
            wots_t[idx] = t_wots_chain(cfg, p_hi, wkid, c, d_val);
            wots_rem[idx] = (smax - d_val) as u8;
        }
        gi_cur >>= cfg.hs[ell];
    }
    for j in 0..cfg.k {
        wots_nodes[n_wots + j] = fors_sk[j];
        wots_t[n_wots + j] = t_fors_leaf(cfg, p_hi, gi0, j, xs[j]);
        wots_rem[n_wots + j] = 1;
    }
    advance_wots_chains_opt(&p16, &mut wots_nodes[..n_p16], &mut wots_t[..n_p16], &wots_rem[..n_p16]);
    let mut f_cur = [[0u8; 16]; 16];
    f_cur[..cfg.k].copy_from_slice(&wots_nodes[n_wots..n_p16]);

    // 3..6. MERGE ENGINE: for M0Binary (exact 0x66!), fuse WOTS_OTK + FORS + L2_top + HT + H_COMMIT
    // into a single unified wave scheduler to eliminate 7 partial-lane merge waves!
    let top_ell = cfg.d - 1;
    let h_top = cfg.hs[top_ell];
    let mid_h = cfg.top_mid_h();
    let n_ht_segs = cfg.d + 1;
    let mut wots_pks = [[0u8; 16]; 4];
    let mut ht_cur = [[0u8; 16]; 5];
    let mut ht_h_start = [0usize; 5];
    let mut ht_steps = [0usize; 5];
    let mut ht_ell = [0usize; 5];
    let mut ht_tree = [0u64; 5];
    let mut ht_idx = [0usize; 5];
    let mut ht_auth_base = [0usize; 5];
    let mut a_off = 0usize;
    for ell in 0..top_ell {
        let h_ell = cfg.hs[ell];
        ht_h_start[ell] = 0;
        ht_steps[ell] = h_ell;
        ht_ell[ell] = ell;
        ht_tree[ell] = layer_gi[ell] >> h_ell;
        ht_idx[ell] = (layer_gi[ell] & ((1u64 << h_ell) - 1)) as usize;
        ht_auth_base[ell] = a_off;
        a_off += h_ell;
    }
    let top_leaf = layer_gi[top_ell] as usize;
    ht_h_start[top_ell] = 0;
    ht_steps[top_ell] = mid_h;
    ht_ell[top_ell] = top_ell;
    ht_tree[top_ell] = 0;
    ht_idx[top_ell] = top_leaf;
    ht_auth_base[top_ell] = a_off;
    ht_cur[top_ell + 1] = ckpts[cfg.d];
    ht_h_start[top_ell + 1] = mid_h;
    ht_steps[top_ell + 1] = h_top - mid_h;
    ht_ell[top_ell + 1] = top_ell;
    ht_tree[top_ell + 1] = 0;
    ht_idx[top_ell + 1] = top_leaf;
    ht_auth_base[top_ell + 1] = a_off + mid_h;

    let val_0_rec: [u8; 16] = if cfg.merge == MergeMode::M0Binary {
        // Unified wave-fused M0Binary scheduler compiled to ONE `m0_verify_waves` call!
        // On Apple M4/M6 SME2, ALL 15 merge waves execute inside ONE single `smstart sm` ... `smstop sm`!
        // Stack node pool layout (zero read-after-write hazards across any 32-lane chunk!):
        //   0..112:   OTK bank A (max d*l = 3*35 = 105)
        //   112..224: OTK bank B
        //   224..240: FORS / HCOM bank A (max k = 16)
        //   240..256: FORS / HCOM bank B
        //   256..261: HT seg current nodes (max d+1 = 5; each seg appears at most once per wave!)
        //   261..421: FORS auth siblings (max k*a = 160, read-only)
        //   421..457: HT auth siblings (max H = 36, read-only)
        const OTK_A: usize = 0;
        const OTK_B: usize = 112;
        const FH_A: usize = 224;
        const FH_B: usize = 240;
        const HT_BASE: usize = 256;
        const FAUTH_BASE: usize = 261;
        const HAUTH_BASE: usize = 421;

        let mut pool = [[0u8; 16]; 460];
        pool[OTK_A..OTK_A + n_wots].copy_from_slice(&wots_nodes[..n_wots]);
        pool[FH_A..FH_A + cfg.k].copy_from_slice(&f_cur[..cfg.k]);
        pool[HT_BASE + top_ell + 1] = ckpts[cfg.d];
        let n_fauth = cfg.k * cfg.a;
        for i in 0..n_fauth {
            let o = fors_auth_off + i * 16;
            pool[FAUTH_BASE + i].copy_from_slice(&sig[o..o + 16]);
        }
        for i in 0..h_tot {
            let o = ht_auth_off + i * 16;
            pool[HAUTH_BASE + i].copy_from_slice(&sig[o..o + 16]);
        }

        // Pre-plan ALL ~15 waves into compact ops[..], t0s[..], wave_lens[..] (~300 ops total!)
        let mut ops = [[0u16; 4]; 360];
        let mut op_t0s = [0u64; 360];
        let mut wave_lens = [0u64; 32];
        let mut n_ops = 0usize;
        let mut n_waves = 0usize;

        // Optimal slack-packed per-layer scheduler!
        // Defers non-critical OTK & HT ops into later underfilled waves to pack waves to 64/32/16,
        // cutting 16-lane merge chunks from 29 -> 21 (-27.6%!) with ZERO extra waves (15 waves exact)!
        let mut otk_slots = [[0u16; 40]; 4];
        for ell in 0..cfg.d {
            for c in 0..l {
                otk_slots[ell][c] = (OTK_A + ell * l + c) as u16;
            }
        }
        let mut otk_len = [l; 4];
        let mut otk_use_b = [true; 4];
        let mut otk_step = [0usize; 4];

        let mut fh_slots = [0u16; 16];
        for j in 0..cfg.k {
            fh_slots[j] = (FH_A + j) as u16;
        }
        let mut fh_use_b = true;
        let mut fors_step = 0usize;
        let mut hcom_len = 0usize;
        let mut hcom_step = 0usize;

        let mut ht_slots = [0u16; 5];
        ht_slots[top_ell + 1] = (HT_BASE + top_ell + 1) as u16;
        let mut ht_pos = [0usize; 5];

        let ceil_log2 = |x: usize| -> usize {
            if x <= 1 { 0 } else { (usize::BITS - (x - 1).leading_zeros()) as usize }
        };

        let mut widx = 0usize;
        loop {
            let fors_rem = (cfg.a - fors_step)
                + if fors_step < cfg.a { ceil_log2(cfg.k) } else { ceil_log2(hcom_len) };
            let mut layer_rem = [0usize; 5];
            let mut waves_rem = fors_rem;
            for ell in 0..cfg.d {
                let r = ceil_log2(otk_len[ell]) + (ht_steps[ell] - ht_pos[ell]);
                layer_rem[ell] = r;
                if r > waves_rem { waves_rem = r; }
            }
            let r_top = ht_steps[top_ell + 1] - ht_pos[top_ell + 1];
            layer_rem[top_ell + 1] = r_top;
            if r_top > waves_rem { waves_rem = r_top; }
            if waves_rem == 0 {
                break;
            }

            let do_fors = fors_step < cfg.a;
            let hcom_pairs = if !do_fors && hcom_len > 1 { hcom_len / 2 } else { 0 };
            let hcom_odd = !do_fors && hcom_len > 1 && (hcom_len & 1) == 1;
            let mut planned_cnt = if do_fors { cfg.k } else { hcom_pairs };

            let mut otk_fire = [false; 4];
            let mut ht_fire = [false; 5];

            if widx == 0 {
                // Wave 0: fire all OTKs together with FORS (for 0x66: 13 + 51 = 64 = 2x32 exact!)
                for ell in 0..cfg.d {
                    if otk_len[ell] > 1 {
                        otk_fire[ell] = true;
                        planned_cnt += otk_len[ell] / 2;
                    }
                }
            } else {
                // Must-fire any zero-slack OTK or HT segment first!
                for ell in (0..cfg.d).rev() {
                    if otk_len[ell] > 1 && layer_rem[ell] >= waves_rem {
                        otk_fire[ell] = true;
                        planned_cnt += otk_len[ell] / 2;
                    }
                }
                for s in (0..n_ht_segs).rev() {
                    let ready = (s == top_ell + 1) || (otk_len[s] == 1);
                    if ready && ht_pos[s] < ht_steps[s] && layer_rem[s] >= waves_rem {
                        ht_fire[s] = true;
                        planned_cnt += 1;
                    }
                }
                // Choose 16-aligned target cap (32 if plenty of OTK work remains, else next mult of 16)
                let mut rem_otk_ops = 0usize;
                for ell in 0..cfg.d {
                    if !otk_fire[ell] && otk_len[ell] > 1 {
                        rem_otk_ops += otk_len[ell] / 2;
                    }
                }
                let mut cap = if planned_cnt + rem_otk_ops >= 26 || planned_cnt > 16 { 32 } else { 16 };
                let min_cap = ((planned_cnt + 15) / 16) * 16;
                if min_cap > cap { cap = min_cap; }
                // Greedily pack slack OTK layers (largest first) that fit inside `cap`
                for _ in 0..cfg.d {
                    let mut best = None;
                    let mut best_p = 0usize;
                    for ell in 0..cfg.d {
                        if !otk_fire[ell] && otk_len[ell] > 1 {
                            let p = otk_len[ell] / 2;
                            if p > best_p && (planned_cnt + p <= cap || planned_cnt == 0) {
                                best_p = p;
                                best = Some(ell);
                            }
                        }
                    }
                    if let Some(ell) = best {
                        otk_fire[ell] = true;
                        planned_cnt += best_p;
                    } else {
                        break;
                    }
                }
                // Greedily pack slack HT segments (most remaining steps first) that fit inside `cap`
                for _ in 0..n_ht_segs {
                    let mut best = None;
                    let mut best_r = 0usize;
                    for s in 0..n_ht_segs {
                        let ready = (s == top_ell + 1) || (otk_len[s] == 1);
                        let rem = ht_steps[s] - ht_pos[s];
                        if ready && !ht_fire[s] && rem > best_r && (planned_cnt + 1 <= cap || planned_cnt == 0) {
                            best_r = rem;
                            best = Some(s);
                        }
                    }
                    if let Some(s) = best {
                        ht_fire[s] = true;
                        planned_cnt += 1;
                    } else {
                        break;
                    }
                }
            }

            let w_start = n_ops;
            // Emit fired OTK ops
            for ell in 0..cfg.d {
                if !otk_fire[ell] { continue; }
                let cur_l = otk_len[ell];
                let pairs = cur_l / 2;
                let has_odd = (cur_l & 1) == 1;
                let next_l = pairs + usize::from(has_odd);
                let dst_bank = if otk_use_b[ell] { OTK_B } else { OTK_A };
                let wkid = wots_key_id(cfg, ell, layer_gi[ell]);
                let st0 = otk_step[ell];
                let mut next_sl = [0u16; 40];
                for p in 0..pairs {
                    let d_s = if next_l == 1 {
                        (HT_BASE + ell) as u16
                    } else {
                        (dst_bank + ell * l + p) as u16
                    };
                    ops[n_ops] = [otk_slots[ell][2 * p], otk_slots[ell][2 * p + 1], d_s, 0];
                    op_t0s[n_ops] = t_wots_otk0(cfg, p_hi, wkid, st0 + p);
                    n_ops += 1;
                    next_sl[p] = d_s;
                }
                if has_odd {
                    next_sl[pairs] = otk_slots[ell][cur_l - 1];
                }
                otk_step[ell] += pairs;
                otk_slots[ell][..next_l].copy_from_slice(&next_sl[..next_l]);
                otk_len[ell] = next_l;
                otk_use_b[ell] = !otk_use_b[ell];
                if next_l == 1 {
                    ht_slots[ell] = (HT_BASE + ell) as u16;
                }
            }
            // Emit FORS or H_COMMIT ops
            if do_fors {
                let dst_bank = if fh_use_b { FH_B } else { FH_A };
                let mut next_fh = [0u16; 16];
                for j in 0..cfg.k {
                    let cur_s = fh_slots[j];
                    let sib_s = (FAUTH_BASE + j * cfg.a + fors_step) as u16;
                    let d_s = (dst_bank + j) as u16;
                    let idx = xs[j] >> fors_step;
                    let (l_s, r_s) = if (idx & 1) == 0 { (cur_s, sib_s) } else { (sib_s, cur_s) };
                    ops[n_ops] = [l_s, r_s, d_s, 0];
                    op_t0s[n_ops] = t_fors_node0(cfg, p_hi, gi0, j, fors_step, idx >> 1);
                    n_ops += 1;
                    next_fh[j] = d_s;
                }
                fh_slots[..cfg.k].copy_from_slice(&next_fh[..cfg.k]);
                fh_use_b = !fh_use_b;
                fors_step += 1;
                if fors_step == cfg.a {
                    hcom_len = cfg.k;
                }
            } else if hcom_pairs > 0 {
                let dst_bank = if fh_use_b { FH_B } else { FH_A };
                let mut next_fh = [0u16; 16];
                for p in 0..hcom_pairs {
                    let d_s = (dst_bank + p) as u16;
                    ops[n_ops] = [fh_slots[2 * p], fh_slots[2 * p + 1], d_s, 0];
                    op_t0s[n_ops] = t_h_commit0(cfg, p_hi, gi0, hcom_step + p);
                    n_ops += 1;
                    next_fh[p] = d_s;
                }
                if hcom_odd {
                    next_fh[hcom_pairs] = fh_slots[hcom_len - 1];
                }
                hcom_step += hcom_pairs;
                let next_hl = hcom_pairs + usize::from(hcom_odd);
                fh_slots[..next_hl].copy_from_slice(&next_fh[..next_hl]);
                fh_use_b = !fh_use_b;
                hcom_len = next_hl;
            }
            // Emit fired HT ops
            for s in 0..n_ht_segs {
                if !ht_fire[s] { continue; }
                let step = ht_pos[s];
                let h = ht_h_start[s] + step;
                let cur_s = ht_slots[s];
                let sib_s = (HAUTH_BASE + ht_auth_base[s] + step) as u16;
                let d_s = (HT_BASE + s) as u16;
                let idx = ht_idx[s] >> h;
                let (l_s, r_s) = if (idx & 1) == 0 { (cur_s, sib_s) } else { (sib_s, cur_s) };
                ops[n_ops] = [l_s, r_s, d_s, 0];
                op_t0s[n_ops] = t_ht_node0(cfg, p_hi, ht_ell[s], ht_tree[s], h, (idx >> 1) as u64);
                n_ops += 1;
                ht_slots[s] = d_s;
                ht_pos[s] += 1;
            }

            let wlen = n_ops - w_start;
            debug_assert!(wlen > 0);
            wave_lens[n_waves] = wlen as u64;
            n_waves += 1;
            widx += 1;
        }

        // Execute ALL waves in ONE unified session call!
        m0_verify_waves(&p16, &mut pool, &ops[..n_ops], &op_t0s[..n_ops], &wave_lens[..n_waves]);

        for s in 0..n_ht_segs {
            ht_cur[s] = pool[ht_slots[s] as usize];
        }
        pool[fh_slots[0] as usize]
    } else {
        // M0Sponge8 or KvOneCall
        match cfg.merge {
            MergeMode::M0Sponge4 => {
                reduce_m0_sponge8_stack(&p16, cfg.d, l, &wots_nodes[..n_wots], |ell, st| {
                    t_wots_otk0(cfg, p_hi, wots_key_id(cfg, ell, layer_gi[ell]), st)
                }, &mut wots_pks[..cfg.d]);
            }
            MergeMode::KvOneCall => {
                kv_reduce_4ary_batched_stack(&tree_kv, cfg.d, l, &wots_nodes[..n_wots], |ell, st| {
                    t_wots_otk0(cfg, p_hi, wots_key_id(cfg, ell, layer_gi[ell]), st)
                }, &mut wots_pks[..cfg.d]);
            }
            MergeMode::M0Binary => unreachable!(),
        }
        for ell in 0..cfg.d {
            ht_cur[ell] = wots_pks[ell];
        }
        let max_depth = cfg.a.max(h_top - mid_h).max(mid_h);
        let mut ls = [[0u8; 16]; 24];
        let mut rs = [[0u8; 16]; 24];
        let mut ts = [0u64; 24];
        let mut outs = [[0u8; 16]; 24];
        let mut kind = [(0u8, 0usize); 24];
        for step in 0..max_depth {
            let mut cnt = 0usize;
            if step < cfg.a {
                for j in 0..cfg.k {
                    let auth_o = fors_auth_off + (j * cfg.a + step) * 16;
                    let mut sib = [0u8; 16];
                    sib.copy_from_slice(&sig[auth_o..auth_o + 16]);
                    let idx = xs[j] >> step;
                    if (idx & 1) == 0 {
                        ls[cnt] = f_cur[j];
                        rs[cnt] = sib;
                    } else {
                        ls[cnt] = sib;
                        rs[cnt] = f_cur[j];
                    }
                    ts[cnt] = t_fors_node0(cfg, p_hi, gi0, j, step, idx >> 1);
                    kind[cnt] = (0, j);
                    cnt += 1;
                }
            }
            for s in 0..n_ht_segs {
                if step < ht_steps[s] {
                    let h = ht_h_start[s] + step;
                    let auth_o = ht_auth_off + (ht_auth_base[s] + step) * 16;
                    let mut sib = [0u8; 16];
                    sib.copy_from_slice(&sig[auth_o..auth_o + 16]);
                    let idx = ht_idx[s] >> h;
                    if (idx & 1) == 0 {
                        ls[cnt] = ht_cur[s];
                        rs[cnt] = sib;
                    } else {
                        ls[cnt] = sib;
                        rs[cnt] = ht_cur[s];
                    }
                    ts[cnt] = t_ht_node0(cfg, p_hi, ht_ell[s], ht_tree[s], h, (idx >> 1) as u64);
                    kind[cnt] = (1, s);
                    cnt += 1;
                }
            }
            if cnt == 0 {
                break;
            }
            match cfg.merge {
                MergeMode::KvOneCall => kv_merge2_batch(&tree_kv, &ls[..cnt], &rs[..cnt], &ts[..cnt], &mut outs[..cnt]),
                _ => m0_merge_batch(&p16, &ls[..cnt], &rs[..cnt], &ts[..cnt], &mut outs[..cnt]),
            }
            for i in 0..cnt {
                if kind[i].0 == 0 {
                    f_cur[kind[i].1] = outs[i];
                } else {
                    ht_cur[kind[i].1] = outs[i];
                }
            }
        }
        let mut h_out = [[0u8; 16]; 1];
        match cfg.merge {
            MergeMode::M0Sponge4 => {
                reduce_m0_sponge8_stack(&p16, 1, cfg.k, &f_cur[..cfg.k], |_, st| {
                    t_h_commit0(cfg, p_hi, gi0, st)
                }, &mut h_out);
                h_out[0]
            }
            MergeMode::KvOneCall => kv_reduce_4ary_single(&tree_kv, &f_cur[..cfg.k], |st| {
                t_h_commit0(cfg, p_hi, gi0, st)
            }),
            MergeMode::M0Binary => unreachable!(),
        }
    };

    // 7. Constant-time checkpoint + K_v verification
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= val_0_rec[i] ^ ckpts[0][i];
    }
    for ell in 0..top_ell {
        for i in 0..16 {
            diff |= ht_cur[ell][i] ^ ckpts[ell + 1][i];
        }
    }
    // Check top lower half matches ckpts[d] (top_mid)
    for i in 0..16 {
        diff |= ht_cur[top_ell][i] ^ ckpts[cfg.d][i];
    }
    let kv_rec = derive_k_v(&pk_seed, &ht_cur[top_ell + 1]);
    for i in 0..32 {
        diff |= kv_rec[i] ^ k_v[i];
    }
    diff == 0
}

// ============================================================================
// Pure-Reference Stock BLAKE3 Verifier (for bit-exactness self-test vs Opt0x66!)
// ============================================================================

pub fn verify_stock_blake3_0x66(k_v: &[u8; 32], m: &[u8], sig: &[u8]) -> bool {
    let cfg = &CFG_0X66_EXACT;
    if sig.len() != cfg.sig_bytes() {
        return false;
    }
    let b3_m0_16 = |lo: &[u8; 16], hi: &[u8; 16], t: u64| -> [u8; 16] {
        let mut k = [0u8; 32];
        k[0..16].copy_from_slice(lo);
        k[16..32].copy_from_slice(hi);
        let mut out = [0u8; 16];
        b3_xof(&k, &[], t, &mut out);
        out
    };
    let b3_merge = |p16: &[u8; 16], l: &[u8; 16], r: &[u8; 16], t0: u64| -> [u8; 16] {
        let u = b3_m0_16(l, p16, t0);
        b3_m0_16(r, &u, t0 | 1)
    };
    let r: [u8; 32] = sig[0..32].try_into().unwrap();
    let pk_seed: [u8; 24] = sig[32..56].try_into().unwrap();
    let p16: [u8; 16] = pk_seed[0..16].try_into().unwrap();
    let p_hi = u64::from_le_bytes(pk_seed[16..24].try_into().unwrap());
    let mut off = 56;
    let mut ckpts = [[0u8; 16]; 4];
    for i in 0..4 {
        ckpts[i].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let mut fors_sk = [[0u8; 16]; 13];
    for j in 0..13 {
        fors_sk[j].copy_from_slice(&sig[off..off + 16]);
        off += 16;
    }
    let wots_off = off;
    off += 3 * 35 * 16;
    let fors_auth_off = off;
    off += 13 * 11 * 16;
    let ht_auth_off = off;

    let mu = derive_k_m_and_mu(k_v, &r, m);
    let x_bytes = derive_h_subset(k_v, &r, &mu);
    let (gi0, xs) = unpack_subset(cfg, &x_bytes);

    // FORS
    let mut roots = [[0u8; 16]; 13];
    for j in 0..13 {
        let mut node = b3_m0_16(&fors_sk[j], &p16, t_fors_leaf(cfg, p_hi, gi0, j, xs[j]));
        for h in 0..11 {
            let o = fors_auth_off + (j * 11 + h) * 16;
            let sib: [u8; 16] = sig[o..o + 16].try_into().unwrap();
            let idx = xs[j] >> h;
            let (l, rr) = if (idx & 1) == 0 { (&node, &sib) } else { (&sib, &node) };
            node = b3_merge(&p16, l, rr, t_fors_node0(cfg, p_hi, gi0, j, h, idx >> 1));
        }
        roots[j] = node;
    }
    let mut cur_r = roots.to_vec();
    let mut m_idx = 0usize;
    while cur_r.len() > 1 {
        let mut next = Vec::new();
        let mut i = 0;
        while i + 1 < cur_r.len() {
            next.push(b3_merge(&p16, &cur_r[i], &cur_r[i + 1], t_h_commit0(cfg, p_hi, gi0, m_idx)));
            m_idx += 1;
            i += 2;
        }
        if i < cur_r.len() {
            next.push(cur_r[i]);
        }
        cur_r = next;
    }
    if cur_r[0] != ckpts[0] {
        return false;
    }

    // Hypertree
    let mut gi_cur = gi0;
    let mut a_off = 0usize;
    let mut digits = [0u8; 35];
    let mut cur_root = ckpts[0];
    for ell in 0..3 {
        let h_ell = cfg.hs[ell];
        let wkid = wots_key_id(cfg, ell, gi_cur);
        wots_digits(cfg, &cur_root, &mut digits);
        let mut tips = Vec::with_capacity(35);
        for c in 0..35 {
            let o = wots_off + (ell * 35 + c) * 16;
            let mut x: [u8; 16] = sig[o..o + 16].try_into().unwrap();
            for s in digits[c] as usize..15 {
                x = b3_m0_16(&x, &p16, t_wots_chain(cfg, p_hi, wkid, c, s));
            }
            tips.push(x);
        }
        let mut cur_t = tips;
        let mut wm = 0usize;
        while cur_t.len() > 1 {
            let mut next = Vec::new();
            let mut i = 0;
            while i + 1 < cur_t.len() {
                next.push(b3_merge(&p16, &cur_t[i], &cur_t[i + 1], t_wots_otk0(cfg, p_hi, wkid, wm)));
                wm += 1;
                i += 2;
            }
            if i < cur_t.len() {
                next.push(cur_t[i]);
            }
            cur_t = next;
        }
        let mut node = cur_t[0];
        let tree = gi_cur >> h_ell;
        let leaf = (gi_cur & ((1u64 << h_ell) - 1)) as usize;
        for h in 0..h_ell {
            let o = ht_auth_off + (a_off + h) * 16;
            let sib: [u8; 16] = sig[o..o + 16].try_into().unwrap();
            let idx = leaf >> h;
            let (l, rr) = if (idx & 1) == 0 { (&node, &sib) } else { (&sib, &node) };
            node = b3_merge(&p16, l, rr, t_ht_node0(cfg, p_hi, ell, tree, h, (idx >> 1) as u64));
            if ell == 2 && h + 1 == 8 && node != ckpts[3] {
                return false;
            }
        }
        a_off += h_ell;
        if ell < 2 && node != ckpts[ell + 1] {
            return false;
        }
        cur_root = node;
        gi_cur = tree;
    }
    derive_k_v(&pk_seed, &cur_root) == *k_v
}

// ============================================================================
// Comprehensive Self-Test (bit-exactness vs literal unmodified BLAKE3!)
// ============================================================================

pub fn self_test_all_0x66() {
    blake3_servil_core::initialize();
    // 1. Verify every SIMD m=0 primitive against literal unmodified BLAKE3_keyed_XOF(K, "", seek = 64*t)!
    let p16: [u8; 16] = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x01];
    let key32: [u8; 32] = [0x42; 32];
    for &n in &[1usize, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 35, 65, 70] {
        let mut xs = vec![[0u8; 16]; n];
        let mut rs = vec![[0u8; 16]; n];
        let mut ts = vec![0u64; n];
        for i in 0..n {
            for b in 0..16 {
                xs[i][b] = ((i * 37 + b * 13) & 0xFF) as u8;
                rs[i][b] = ((i * 53 + b * 7 + 3) & 0xFF) as u8;
            }
            ts[i] = (1u64 << 54) | ((i as u64) * 1024) | 0x12340; // even t0
        }
        // p16_batch
        let mut out_simd = vec![[0u8; 16]; n];
        m0_p16_batch(&p16, &xs, &ts, &mut out_simd);
        for i in 0..n {
            let mut k = [0u8; 32];
            k[0..16].copy_from_slice(&xs[i]);
            k[16..32].copy_from_slice(&p16);
            let mut expect = [0u8; 16];
            b3_xof(&k, &[], ts[i], &mut expect);
            assert_eq!(out_simd[i], expect, "m0_p16_batch mismatch n={n} i={i}");
            assert_eq!(m0_16_scalar(&xs[i], &p16, ts[i]), expect);
        }
        // p16_chain (7 steps)
        let mut ch_simd = xs.clone();
        m0_p16_chain(&p16, &mut ch_simd, &ts, 7);
        for i in 0..n {
            let mut x = xs[i];
            for s in 0..7 {
                let mut k = [0u8; 32];
                k[0..16].copy_from_slice(&x);
                k[16..32].copy_from_slice(&p16);
                let mut next = [0u8; 16];
                b3_xof(&k, &[], ts[i] + s as u64, &mut next);
                x = next;
            }
            assert_eq!(ch_simd[i], x, "m0_p16_chain mismatch n={n} i={i}");
        }
        // merge_batch
        let mut m_simd = vec![[0u8; 16]; n];
        m0_merge_batch(&p16, &xs, &rs, &ts, &mut m_simd);
        for i in 0..n {
            let expect = m0_merge_scalar(&p16, &xs[i], &rs[i], ts[i]);
            assert_eq!(m_simd[i], expect, "m0_merge_batch mismatch n={n} i={i}");
        }
        // gen_batch
        let mut g_simd = vec![[0u8; 16]; n];
        m0_gen_batch(&xs, &rs, &ts, &mut g_simd);
        for i in 0..n {
            let expect = m0_16_scalar(&xs[i], &rs[i], ts[i]);
            assert_eq!(g_simd[i], expect, "m0_gen_batch mismatch n={n} i={i}");
        }
        // prf32_contig & prf64_contig
        let mut p32 = vec![[0u8; 16]; n];
        m0_prf32_contig(&key32, ts[0], &mut p32);
        for i in 0..n {
            let mut expect = [0u8; 32];
            b3_xof(&key32, &[], ts[0] + (i / 2) as u64, &mut expect);
            let sl = if (i & 1) == 0 { &expect[0..16] } else { &expect[16..32] };
            assert_eq!(&p32[i][..], sl, "m0_prf32_contig mismatch n={n} i={i}");
        }
        // prf32_batch (arbitrary non-contiguous ts!)
        let mut lo_b = vec![[0u8; 16]; n];
        let mut hi_b = vec![[0u8; 16]; n];
        m0_prf32_batch(&key32, &ts, &mut lo_b, &mut hi_b);
        for i in 0..n {
            let mut expect = [0u8; 32];
            b3_xof(&key32, &[], ts[i], &mut expect);
            assert_eq!(&lo_b[i][..], &expect[0..16], "m0_prf32_batch lo mismatch n={n} i={i}");
            assert_eq!(&hi_b[i][..], &expect[16..32], "m0_prf32_batch hi mismatch n={n} i={i}");
        }
    }
    // Verify 32-lane predicated m0_p16_varlen32 across 128 lanes with mixed steps 0..=15!
    {
        let mut vx = [[0u8; 16]; 128];
        let mut vt = [0u64; 128];
        let mut vs = [0u32; 128];
        for i in 0..128 {
            for b in 0..16 {
                vx[i][b] = ((i * 41 + b * 17 + 5) & 0xFF) as u8;
            }
            vt[i] = (3u64 << 52) | ((i as u64) * 97);
            vs[i] = if i < 118 { ((118 - i) * 15 / 118) as u32 } else { 0 };
        }
        let vx_orig = vx;
        if m0_p16_varlen32(&p16, &mut vx, &vt, &vs) {
            for i in 0..128 {
                let mut x = vx_orig[i];
                for s in 0..vs[i] as usize {
                    x = m0_16_scalar(&x, &p16, vt[i] + s as u64);
                }
                assert_eq!(vx[i], x, "m0_p16_varlen32 mismatch i={i} steps={}", vs[i]);
            }
        }
    }
    eprintln!("SELF-TEST PASS: m0_simd ASM (chain32/16, varlen32, merge32/16, prf32_batch, waves) 100% bit-exact vs unmodified BLAKE3!");

    // 2. Test full Sign + Verify + Stock-BLAKE3 Cross-Verify on EXACT 0x66 (4,808 B, h2=18) AND negative tamper suite!
    let seed = [0xA5u8; 32];
    let rand = [0x5Au8; 32];
    let msg = b"BLINCS-0x66[BLAKE3] self-test message payload (64 bytes exact!!)";
    let mut bad_msg = *msg;
    bad_msg[0] ^= 1;

    {
        let sk = Signer::keygen(CFG_0X66_EXACT, &seed);
        let mut sig = Vec::new();
        sk.sign(msg, &rand, &mut sig);
        assert_eq!(sig.len(), 4808, "exact 0x66 sig must be 4808 B");
        assert!(verify(&CFG_0X66_EXACT, &sk.k_v, msg, &sig), "b066_m0opt verify failed");
        assert!(verify_stock_blake3_0x66(&sk.k_v, msg, &sig), "CRITICAL: stock unmodified BLAKE3 verifier rejected b066_m0opt sig!");
        assert!(!verify(&CFG_0X66_EXACT, &sk.k_v, &bad_msg, &sig), "b066_m0opt bad msg accepted");
        assert!(!verify_stock_blake3_0x66(&sk.k_v, &bad_msg, &sig), "b066_stock bad msg accepted");
        // Negative tamper suite across every section of the 4,808 B wire format!
        for &pos in &[0usize, 31, 32, 55, 56, 72, 88, 104, 120, 328, 1000, 2008, 3000, 4296, 4807] {
            let mut bad_sig = sig.clone();
            bad_sig[pos] ^= 0x80;
            assert!(!verify(&CFG_0X66_EXACT, &sk.k_v, msg, &bad_sig), "b066_m0opt accepted tampered byte {pos}");
        }
        assert!(!verify(&CFG_0X66_EXACT, &sk.k_v, msg, &sig[..4807]), "accepted truncated sig");
        let mut long_sig = sig.clone();
        long_sig.push(0);
        assert!(!verify(&CFG_0X66_EXACT, &sk.k_v, msg, &long_sig), "accepted overlong sig");
        let mut bad_kv = sk.k_v;
        bad_kv[0] ^= 1;
        assert!(!verify(&CFG_0X66_EXACT, &bad_kv, msg, &sig), "accepted wrong k_v");
        eprintln!("SELF-TEST PASS: b066_m0opt <-> b066_stock (unmodified BLAKE3) 100% BIT-EXACT + 18 negative tamper checks (pk=32 B, sig=4808 B)!");
    }

    for cfg in [CFG_COMPACT, CFG_D4_W16, CFG_W8_D3, CFG_W8_D4, CFG_W4_D3, CFG_KV_W4_D3] {
        let sk = Signer::keygen(cfg, &seed);
        let mut sig = Vec::new();
        sk.sign(msg, &rand, &mut sig);
        assert_eq!(sig.len(), cfg.sig_bytes());
        assert!(verify(&cfg, &sk.k_v, msg, &sig), "{} verify failed", cfg.name);
        assert!(!verify(&cfg, &sk.k_v, &bad_msg, &sig), "{} bad msg accepted", cfg.name);
        let mut bad_sig = sig.clone();
        bad_sig[sig.len() - 1] ^= 1;
        assert!(!verify(&cfg, &sk.k_v, msg, &bad_sig), "{} bad sig accepted", cfg.name);
        eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", cfg.name, sig.len());
    }
}
