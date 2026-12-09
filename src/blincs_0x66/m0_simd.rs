//! Ultra-fast SIMD `m = 0` BLAKE3 keyed XOF kernels (`B3_m0(K, t, 16|32|64)`).
//!
//! Computes literal unmodified `BLAKE3_keyed_XOF(K, b"", seek = 64 * t)` where
//! `block = 0^64`, `block_len = 0`, `flags = KEYED_HASH | CHUNK_START | CHUNK_END | ROOT = 27`.
//! Because all 16 message words are identically zero across all 7 rounds:
//! - Zero message loads, zero message transposes, zero message permutations, zero `+ mx / + my` adds.
//! - On AArch64 NEON, all 16 message registers (`v16..v31`) become free, enabling dual-4-way (8-lane)
//!   interleaving to saturate Apple M4/M6's 4 NEON pipes.
//! - On x86-64 AVX-512, `zmm16..zmm31` enable dual-16-way (32-lane) interleaving with 1-cycle `vprord`.
//! - On x86-64 AVX2, all 16 state words fit in `ymm0..ymm15` with zero stack message reloads.
//! - `m0_p16_chain` keeps WOTS+ chain state transposed in SIMD registers across all `steps`
//!   consecutive steps (`t_lo += 1`) with zero intermediate memory traffic or transposes.
//! - `m0_merge_batch` fuses the 2-call `m = 0` merge (`u = B3_m0(L || P_16, t0)`,
//!   `parent = B3_m0(R || u, t0 | 1)`) completely in SIMD registers.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, unsafe_op_in_unsafe_fn)]

pub const IV: [u32; 8] = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
];
pub const FLAGS_M0: u32 = 27; // CHUNK_START(1) | CHUNK_END(2) | ROOT(8) | KEYED_HASH(16)

#[inline(always)]
fn read_u32x4(b: &[u8; 16]) -> [u32; 4] {
    [
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
        u32::from_le_bytes([b[8], b[9], b[10], b[11]]),
        u32::from_le_bytes([b[12], b[13], b[14], b[15]]),
    ]
}

#[inline(always)]
fn write_u32x4(w: [u32; 4]) -> [u8; 16] {
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&w[0].to_le_bytes());
    out[4..8].copy_from_slice(&w[1].to_le_bytes());
    out[8..12].copy_from_slice(&w[2].to_le_bytes());
    out[12..16].copy_from_slice(&w[3].to_le_bytes());
    out
}

#[inline(always)]
fn g_scalar(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

#[inline(always)]
fn compress_m0_scalar_words(k: [u32; 8], t: u64) -> [u32; 16] {
    let mut s = [
        k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7],
        IV[0], IV[1], IV[2], IV[3], t as u32, (t >> 32) as u32, 0, FLAGS_M0,
    ];
    for _ in 0..7 {
        g_scalar(&mut s, 0, 4, 8, 12);
        g_scalar(&mut s, 1, 5, 9, 13);
        g_scalar(&mut s, 2, 6, 10, 14);
        g_scalar(&mut s, 3, 7, 11, 15);
        g_scalar(&mut s, 0, 5, 10, 15);
        g_scalar(&mut s, 1, 6, 11, 12);
        g_scalar(&mut s, 2, 7, 8, 13);
        g_scalar(&mut s, 3, 4, 9, 14);
    }
    s
}

#[inline(always)]
pub fn m0_16_scalar(lo: &[u8; 16], hi: &[u8; 16], t: u64) -> [u8; 16] {
    let a = read_u32x4(lo);
    let b = read_u32x4(hi);
    let s = compress_m0_scalar_words([a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]], t);
    write_u32x4([s[0] ^ s[8], s[1] ^ s[9], s[2] ^ s[10], s[3] ^ s[11]])
}

#[inline(always)]
pub fn m0_32_scalar(key: &[u8; 32], t: u64) -> [u8; 32] {
    let mut k = [0u32; 8];
    for i in 0..8 {
        k[i] = u32::from_le_bytes(key[4 * i..4 * i + 4].try_into().unwrap());
    }
    let s = compress_m0_scalar_words(k, t);
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&(s[i] ^ s[i + 8]).to_le_bytes());
    }
    out
}

#[inline(always)]
pub fn m0_64_scalar(key: &[u8; 32], t: u64) -> [u8; 64] {
    let mut k = [0u32; 8];
    for i in 0..8 {
        k[i] = u32::from_le_bytes(key[4 * i..4 * i + 4].try_into().unwrap());
    }
    let s = compress_m0_scalar_words(k, t);
    let mut out = [0u8; 64];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&(s[i] ^ s[i + 8]).to_le_bytes());
        out[32 + 4 * i..32 + 4 * i + 4].copy_from_slice(&(s[i + 8] ^ k[i]).to_le_bytes());
    }
    out
}

#[inline(always)]
pub fn m0_merge_scalar(p16: &[u8; 16], l: &[u8; 16], r: &[u8; 16], t0: u64) -> [u8; 16] {
    let u = m0_16_scalar(l, p16, t0);
    m0_16_scalar(r, &u, t0 | 1)
}

// ============================================================================
// AArch64 NEON backend (Apple M4 / M6, AmpereOne)
// ============================================================================
#[cfg(target_arch = "aarch64")]
mod neon {
    use super::*;
    use core::arch::aarch64::*;

    #[inline(always)]
    unsafe fn rot16(x: uint32x4_t) -> uint32x4_t {
        vreinterpretq_u32_u16(vrev32q_u16(vreinterpretq_u16_u32(x)))
    }

    #[inline(always)]
    unsafe fn rot12(x: uint32x4_t) -> uint32x4_t {
        vsliq_n_u32::<20>(vshrq_n_u32::<12>(x), x)
    }

    #[inline(always)]
    unsafe fn rot8(x: uint32x4_t, tbl: uint8x16_t) -> uint32x4_t {
        vreinterpretq_u32_u8(vqtbl1q_u8(vreinterpretq_u8_u32(x), tbl))
    }

    #[inline(always)]
    unsafe fn rot7(x: uint32x4_t) -> uint32x4_t {
        vsliq_n_u32::<25>(vshrq_n_u32::<7>(x), x)
    }

    #[inline(always)]
    unsafe fn rot8_tbl() -> uint8x16_t {
        const IDX: [u8; 16] = [1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12];
        vld1q_u8(IDX.as_ptr())
    }

    #[inline(always)]
    unsafe fn transpose4(r0: uint32x4_t, r1: uint32x4_t, r2: uint32x4_t, r3: uint32x4_t) -> [uint32x4_t; 4] {
        let t0 = vtrn1q_u32(r0, r1);
        let t1 = vtrn2q_u32(r0, r1);
        let t2 = vtrn1q_u32(r2, r3);
        let t3 = vtrn2q_u32(r2, r3);
        let c0 = vreinterpretq_u32_u64(vtrn1q_u64(vreinterpretq_u64_u32(t0), vreinterpretq_u64_u32(t2)));
        let c1 = vreinterpretq_u32_u64(vtrn1q_u64(vreinterpretq_u64_u32(t1), vreinterpretq_u64_u32(t3)));
        let c2 = vreinterpretq_u32_u64(vtrn2q_u64(vreinterpretq_u64_u32(t0), vreinterpretq_u64_u32(t2)));
        let c3 = vreinterpretq_u32_u64(vtrn2q_u64(vreinterpretq_u64_u32(t1), vreinterpretq_u64_u32(t3)));
        [c0, c1, c2, c3]
    }

    #[inline(always)]
    unsafe fn load_trans4(xs: &[[u8; 16]], base: usize) -> [uint32x4_t; 4] {
        let r0 = vreinterpretq_u32_u8(vld1q_u8(xs[base].as_ptr()));
        let r1 = vreinterpretq_u32_u8(vld1q_u8(xs[base + 1].as_ptr()));
        let r2 = vreinterpretq_u32_u8(vld1q_u8(xs[base + 2].as_ptr()));
        let r3 = vreinterpretq_u32_u8(vld1q_u8(xs[base + 3].as_ptr()));
        transpose4(r0, r1, r2, r3)
    }

    #[inline(always)]
    unsafe fn store_trans4(cols: [uint32x4_t; 4], out: &mut [[u8; 16]], base: usize) {
        let rows = transpose4(cols[0], cols[1], cols[2], cols[3]);
        vst1q_u8(out[base].as_mut_ptr(), vreinterpretq_u8_u32(rows[0]));
        vst1q_u8(out[base + 1].as_mut_ptr(), vreinterpretq_u8_u32(rows[1]));
        vst1q_u8(out[base + 2].as_mut_ptr(), vreinterpretq_u8_u32(rows[2]));
        vst1q_u8(out[base + 3].as_mut_ptr(), vreinterpretq_u8_u32(rows[3]));
    }

    #[inline(always)]
    unsafe fn load_t4(ts: &[u64], base: usize) -> (uint32x4_t, uint32x4_t) {
        let lo = [ts[base] as u32, ts[base + 1] as u32, ts[base + 2] as u32, ts[base + 3] as u32];
        let hi = [
            (ts[base] >> 32) as u32,
            (ts[base + 1] >> 32) as u32,
            (ts[base + 2] >> 32) as u32,
            (ts[base + 3] >> 32) as u32,
        ];
        (vld1q_u32(lo.as_ptr()), vld1q_u32(hi.as_ptr()))
    }

    #[inline(always)]
    unsafe fn g4(s: &mut [uint32x4_t; 16], a: usize, b: usize, c: usize, d: usize, tbl: uint8x16_t) {
        s[a] = vaddq_u32(s[a], s[b]);
        s[d] = rot16(veorq_u32(s[d], s[a]));
        s[c] = vaddq_u32(s[c], s[d]);
        s[b] = rot12(veorq_u32(s[b], s[c]));
        s[a] = vaddq_u32(s[a], s[b]);
        s[d] = rot8(veorq_u32(s[d], s[a]), tbl);
        s[c] = vaddq_u32(s[c], s[d]);
        s[b] = rot7(veorq_u32(s[b], s[c]));
    }

    #[inline(always)]
    unsafe fn rounds4(s: &mut [uint32x4_t; 16], tbl: uint8x16_t) {
        for _ in 0..7 {
            g4(s, 0, 4, 8, 12, tbl);
            g4(s, 1, 5, 9, 13, tbl);
            g4(s, 2, 6, 10, 14, tbl);
            g4(s, 3, 7, 11, 15, tbl);
            g4(s, 0, 5, 10, 15, tbl);
            g4(s, 1, 6, 11, 12, tbl);
            g4(s, 2, 7, 8, 13, tbl);
            g4(s, 3, 4, 9, 14, tbl);
        }
    }

    #[inline(always)]
    unsafe fn rounds8(a: &mut [uint32x4_t; 16], b: &mut [uint32x4_t; 16], tbl: uint8x16_t) {
        // Interleave two independent 4-way m=0 instances across all 4 NEON pipes!
        macro_rules! gpair {
            ($i0:expr, $i1:expr, $i2:expr, $i3:expr) => {
                a[$i0] = vaddq_u32(a[$i0], a[$i1]);
                b[$i0] = vaddq_u32(b[$i0], b[$i1]);
                a[$i3] = rot16(veorq_u32(a[$i3], a[$i0]));
                b[$i3] = rot16(veorq_u32(b[$i3], b[$i0]));
                a[$i2] = vaddq_u32(a[$i2], a[$i3]);
                b[$i2] = vaddq_u32(b[$i2], b[$i3]);
                a[$i1] = rot12(veorq_u32(a[$i1], a[$i2]));
                b[$i1] = rot12(veorq_u32(b[$i1], b[$i2]));
                a[$i0] = vaddq_u32(a[$i0], a[$i1]);
                b[$i0] = vaddq_u32(b[$i0], b[$i1]);
                a[$i3] = rot8(veorq_u32(a[$i3], a[$i0]), tbl);
                b[$i3] = rot8(veorq_u32(b[$i3], b[$i0]), tbl);
                a[$i2] = vaddq_u32(a[$i2], a[$i3]);
                b[$i2] = vaddq_u32(b[$i2], b[$i3]);
                a[$i1] = rot7(veorq_u32(a[$i1], a[$i2]));
                b[$i1] = rot7(veorq_u32(b[$i1], b[$i2]));
            };
        }
        for _ in 0..7 {
            gpair!(0, 4, 8, 12);
            gpair!(1, 5, 9, 13);
            gpair!(2, 6, 10, 14);
            gpair!(3, 7, 11, 15);
            gpair!(0, 5, 10, 15);
            gpair!(1, 6, 11, 12);
            gpair!(2, 7, 8, 13);
            gpair!(3, 4, 9, 14);
        }
    }

    pub unsafe fn p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [vdupq_n_u32(pw[0]), vdupq_n_u32(pw[1]), vdupq_n_u32(pw[2]), vdupq_n_u32(pw[3])];
        let iv = [vdupq_n_u32(IV[0]), vdupq_n_u32(IV[1]), vdupq_n_u32(IV[2]), vdupq_n_u32(IV[3])];
        let zero = vdupq_n_u32(0);
        let flg = vdupq_n_u32(FLAGS_M0);
        let tbl = rot8_tbl();
        let n = xs.len();
        let mut i = 0;
        while i + 8 <= n {
            let x0 = load_trans4(xs, i);
            let x1 = load_trans4(xs, i + 4);
            let (t0l, t0h) = load_t4(ts, i);
            let (t1l, t1h) = load_t4(ts, i + 4);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], out, i);
            store_trans4([veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])], out, i + 4);
            i += 8;
        }
        let rem = n - i;
        if rem >= 5 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans4(&px, 0);
            let x1 = load_trans4(&px, 4);
            let (t0l, t0h) = load_t4(&pt, 0);
            let (t1l, t1h) = load_t4(&pt, 4);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], &mut po, 0);
            store_trans4([veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])], &mut po, 4);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans4(&px, 0);
            let (t0l, t0h) = load_t4(&pt, 0);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem == 1 {
            out[i] = m0_16_scalar(&xs[i], p16, ts[i]);
        }
    }

    pub unsafe fn p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let pw = read_u32x4(p16);
        let p = [vdupq_n_u32(pw[0]), vdupq_n_u32(pw[1]), vdupq_n_u32(pw[2]), vdupq_n_u32(pw[3])];
        let iv = [vdupq_n_u32(IV[0]), vdupq_n_u32(IV[1]), vdupq_n_u32(IV[2]), vdupq_n_u32(IV[3])];
        let zero = vdupq_n_u32(0);
        let one = vdupq_n_u32(1);
        let flg = vdupq_n_u32(FLAGS_M0);
        let tbl = rot8_tbl();
        let n = xs.len();
        let mut i = 0;
        while i + 8 <= n {
            let mut x0 = load_trans4(xs, i);
            let mut x1 = load_trans4(xs, i + 4);
            let (mut t0l, t0h) = load_t4(t_bases, i);
            let (mut t1l, t1h) = load_t4(t_bases, i + 4);
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
                rounds8(&mut s0, &mut s1, tbl);
                x0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
                x1 = [veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])];
                t0l = vaddq_u32(t0l, one);
                t1l = vaddq_u32(t1l, one);
            }
            store_trans4(x0, xs, i);
            store_trans4(x1, xs, i + 4);
            i += 8;
        }
        while i + 4 <= n {
            let mut x0 = load_trans4(xs, i);
            let (mut t0l, t0h) = load_t4(t_bases, i);
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds4(&mut s0, tbl);
                x0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
                t0l = vaddq_u32(t0l, one);
            }
            store_trans4(x0, xs, i);
            i += 4;
        }
        while i < n {
            let mut x = xs[i];
            for s in 0..steps {
                x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
            }
            xs[i] = x;
            i += 1;
        }
    }

    pub unsafe fn merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [vdupq_n_u32(pw[0]), vdupq_n_u32(pw[1]), vdupq_n_u32(pw[2]), vdupq_n_u32(pw[3])];
        let iv = [vdupq_n_u32(IV[0]), vdupq_n_u32(IV[1]), vdupq_n_u32(IV[2]), vdupq_n_u32(IV[3])];
        let zero = vdupq_n_u32(0);
        let one = vdupq_n_u32(1);
        let flg = vdupq_n_u32(FLAGS_M0);
        let tbl = rot8_tbl();
        let n = ls.len();
        let mut i = 0;
        while i + 8 <= n {
            let l0 = load_trans4(ls, i);
            let l1 = load_trans4(ls, i + 4);
            let (t0l, t0h) = load_t4(t0s, i);
            let (t1l, t1h) = load_t4(t0s, i + 4);
            // Call 0: u = B3_m0(L || P_16, t0)
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            let u0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
            let u1 = [veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])];
            // Call 1: parent = B3_m0(R || u, t0 | 1) — u stays in registers!
            let r0 = load_trans4(rs, i);
            let r1 = load_trans4(rs, i + 4);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t0l, one), t0h, zero, flg];
            let mut q1 = [r1[0], r1[1], r1[2], r1[3], u1[0], u1[1], u1[2], u1[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t1l, one), t1h, zero, flg];
            rounds8(&mut q0, &mut q1, tbl);
            store_trans4([veorq_u32(q0[0], q0[8]), veorq_u32(q0[1], q0[9]), veorq_u32(q0[2], q0[10]), veorq_u32(q0[3], q0[11])], out, i);
            store_trans4([veorq_u32(q1[0], q1[8]), veorq_u32(q1[1], q1[9]), veorq_u32(q1[2], q1[10]), veorq_u32(q1[3], q1[11])], out, i + 4);
            i += 8;
        }
        let rem = n - i;
        if rem >= 5 {
            let mut pl = [[0u8; 16]; 8];
            let mut pr = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&ls[i..n]);
            pr[..rem].copy_from_slice(&rs[i..n]);
            pt[..rem].copy_from_slice(&t0s[i..n]);
            let l0 = load_trans4(&pl, 0);
            let l1 = load_trans4(&pl, 4);
            let (t0l, t0h) = load_t4(&pt, 0);
            let (t1l, t1h) = load_t4(&pt, 4);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            let u0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
            let u1 = [veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])];
            let r0 = load_trans4(&pr, 0);
            let r1 = load_trans4(&pr, 4);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t0l, one), t0h, zero, flg];
            let mut q1 = [r1[0], r1[1], r1[2], r1[3], u1[0], u1[1], u1[2], u1[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t1l, one), t1h, zero, flg];
            rounds8(&mut q0, &mut q1, tbl);
            store_trans4([veorq_u32(q0[0], q0[8]), veorq_u32(q0[1], q0[9]), veorq_u32(q0[2], q0[10]), veorq_u32(q0[3], q0[11])], &mut po, 0);
            store_trans4([veorq_u32(q1[0], q1[8]), veorq_u32(q1[1], q1[9]), veorq_u32(q1[2], q1[10]), veorq_u32(q1[3], q1[11])], &mut po, 4);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut pr = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&ls[i..n]);
            pr[..rem].copy_from_slice(&rs[i..n]);
            pt[..rem].copy_from_slice(&t0s[i..n]);
            let l0 = load_trans4(&pl, 0);
            let (t0l, t0h) = load_t4(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            let u0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
            let r0 = load_trans4(&pr, 0);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t0l, one), t0h, zero, flg];
            rounds4(&mut q0, tbl);
            store_trans4([veorq_u32(q0[0], q0[8]), veorq_u32(q0[1], q0[9]), veorq_u32(q0[2], q0[10]), veorq_u32(q0[3], q0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem == 1 {
            out[i] = m0_merge_scalar(p16, &ls[i], &rs[i], t0s[i]);
        }
    }

    pub unsafe fn gen_batch(los: &[[u8; 16]], his: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let iv = [vdupq_n_u32(IV[0]), vdupq_n_u32(IV[1]), vdupq_n_u32(IV[2]), vdupq_n_u32(IV[3])];
        let zero = vdupq_n_u32(0);
        let flg = vdupq_n_u32(FLAGS_M0);
        let tbl = rot8_tbl();
        let n = los.len();
        let mut i = 0;
        while i + 8 <= n {
            let l0 = load_trans4(los, i);
            let l1 = load_trans4(los, i + 4);
            let h0 = load_trans4(his, i);
            let h1 = load_trans4(his, i + 4);
            let (t0l, t0h) = load_t4(ts, i);
            let (t1l, t1h) = load_t4(ts, i + 4);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], h1[0], h1[1], h1[2], h1[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], out, i);
            store_trans4([veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])], out, i + 4);
            i += 8;
        }
        let rem = n - i;
        if rem >= 5 {
            let mut pl = [[0u8; 16]; 8];
            let mut ph = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&los[i..n]);
            ph[..rem].copy_from_slice(&his[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let l0 = load_trans4(&pl, 0);
            let l1 = load_trans4(&pl, 4);
            let h0 = load_trans4(&ph, 0);
            let h1 = load_trans4(&ph, 4);
            let (t0l, t0h) = load_t4(&pt, 0);
            let (t1l, t1h) = load_t4(&pt, 4);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], h1[0], h1[1], h1[2], h1[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], &mut po, 0);
            store_trans4([veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11])], &mut po, 4);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut ph = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&los[i..n]);
            ph[..rem].copy_from_slice(&his[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let l0 = load_trans4(&pl, 0);
            let h0 = load_trans4(&ph, 0);
            let (t0l, t0h) = load_t4(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4([veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem == 1 {
            out[i] = m0_16_scalar(&los[i], &his[i], ts[i]);
        }
    }

    pub unsafe fn prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
        // Each call produces 32 B = 2 x [u8; 16]. Total calls = ceil(out.len() / 2).
        let mut kw = [0u32; 8];
        for j in 0..8 {
            kw[j] = u32::from_le_bytes(key[4 * j..4 * j + 4].try_into().unwrap());
        }
        let kv = [
            vdupq_n_u32(kw[0]), vdupq_n_u32(kw[1]), vdupq_n_u32(kw[2]), vdupq_n_u32(kw[3]),
            vdupq_n_u32(kw[4]), vdupq_n_u32(kw[5]), vdupq_n_u32(kw[6]), vdupq_n_u32(kw[7]),
        ];
        let iv = [vdupq_n_u32(IV[0]), vdupq_n_u32(IV[1]), vdupq_n_u32(IV[2]), vdupq_n_u32(IV[3])];
        let zero = vdupq_n_u32(0);
        let flg = vdupq_n_u32(FLAGS_M0);
        let tbl = rot8_tbl();
        let n_calls = (out.len() + 1) / 2;
        let mut c = 0usize;
        while c + 8 <= n_calls && 2 * (c + 8) <= out.len() {
            let t0 = t_start + c as u64;
            let t1 = t0 + 4;
            let l0 = [t0 as u32, (t0 + 1) as u32, (t0 + 2) as u32, (t0 + 3) as u32];
            let h0 = [(t0 >> 32) as u32, ((t0 + 1) >> 32) as u32, ((t0 + 2) >> 32) as u32, ((t0 + 3) >> 32) as u32];
            let l1 = [t1 as u32, (t1 + 1) as u32, (t1 + 2) as u32, (t1 + 3) as u32];
            let h1 = [(t1 >> 32) as u32, ((t1 + 1) >> 32) as u32, ((t1 + 2) >> 32) as u32, ((t1 + 3) >> 32) as u32];
            let mut s0 = [kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7], iv[0], iv[1], iv[2], iv[3], vld1q_u32(l0.as_ptr()), vld1q_u32(h0.as_ptr()), zero, flg];
            let mut s1 = [kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7], iv[0], iv[1], iv[2], iv[3], vld1q_u32(l1.as_ptr()), vld1q_u32(h1.as_ptr()), zero, flg];
            rounds8(&mut s0, &mut s1, tbl);
            let a_lo = transpose4(veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11]));
            let a_hi = transpose4(veorq_u32(s0[4], s0[12]), veorq_u32(s0[5], s0[13]), veorq_u32(s0[6], s0[14]), veorq_u32(s0[7], s0[15]));
            let b_lo = transpose4(veorq_u32(s1[0], s1[8]), veorq_u32(s1[1], s1[9]), veorq_u32(s1[2], s1[10]), veorq_u32(s1[3], s1[11]));
            let b_hi = transpose4(veorq_u32(s1[4], s1[12]), veorq_u32(s1[5], s1[13]), veorq_u32(s1[6], s1[14]), veorq_u32(s1[7], s1[15]));
            for k in 0..4 {
                vst1q_u8(out[2 * (c + k)].as_mut_ptr(), vreinterpretq_u8_u32(a_lo[k]));
                vst1q_u8(out[2 * (c + k) + 1].as_mut_ptr(), vreinterpretq_u8_u32(a_hi[k]));
                vst1q_u8(out[2 * (c + 4 + k)].as_mut_ptr(), vreinterpretq_u8_u32(b_lo[k]));
                vst1q_u8(out[2 * (c + 4 + k) + 1].as_mut_ptr(), vreinterpretq_u8_u32(b_hi[k]));
            }
            c += 8;
        }
        while c < n_calls {
            let b32 = m0_32_scalar(key, t_start + c as u64);
            let idx = 2 * c;
            out[idx].copy_from_slice(&b32[0..16]);
            if idx + 1 < out.len() {
                out[idx + 1].copy_from_slice(&b32[16..32]);
            }
            c += 1;
        }
    }
}

// ============================================================================
// x86-64 AVX-512 backend (9700X, EPYC 9255, Ice Lake)
// ============================================================================
#[cfg(target_arch = "x86_64")]
mod avx512 {
    use super::*;
    use core::arch::x86_64::*;

    #[inline(always)]
    unsafe fn load_trans16(xs: &[[u8; 16]], base: usize) -> [__m512i; 4] {
        // Transpose 16 x 16 B (= 16 x 4 u32) into 4 x __m512i using 4x4 lane-local shuffles + permutes.
        // Fast portable load via stack staging for 4 words x 16 lanes (LLVM folds into vgather/vpunpack):
        let mut w0 = [0u32; 16];
        let mut w1 = [0u32; 16];
        let mut w2 = [0u32; 16];
        let mut w3 = [0u32; 16];
        for k in 0..16 {
            let p = xs[base + k].as_ptr() as *const u32;
            w0[k] = p.add(0).read_unaligned();
            w1[k] = p.add(1).read_unaligned();
            w2[k] = p.add(2).read_unaligned();
            w3[k] = p.add(3).read_unaligned();
        }
        [
            _mm512_loadu_si512(w0.as_ptr() as *const __m512i),
            _mm512_loadu_si512(w1.as_ptr() as *const __m512i),
            _mm512_loadu_si512(w2.as_ptr() as *const __m512i),
            _mm512_loadu_si512(w3.as_ptr() as *const __m512i),
        ]
    }

    #[inline(always)]
    unsafe fn store_trans16(cols: [__m512i; 4], out: &mut [[u8; 16]], base: usize) {
        let mut w0 = [0u32; 16];
        let mut w1 = [0u32; 16];
        let mut w2 = [0u32; 16];
        let mut w3 = [0u32; 16];
        _mm512_storeu_si512(w0.as_mut_ptr() as *mut __m512i, cols[0]);
        _mm512_storeu_si512(w1.as_mut_ptr() as *mut __m512i, cols[1]);
        _mm512_storeu_si512(w2.as_mut_ptr() as *mut __m512i, cols[2]);
        _mm512_storeu_si512(w3.as_mut_ptr() as *mut __m512i, cols[3]);
        for k in 0..16 {
            let p = out[base + k].as_mut_ptr() as *mut u32;
            p.add(0).write_unaligned(w0[k]);
            p.add(1).write_unaligned(w1[k]);
            p.add(2).write_unaligned(w2[k]);
            p.add(3).write_unaligned(w3[k]);
        }
    }

    #[inline(always)]
    unsafe fn load_t16(ts: &[u64], base: usize) -> (__m512i, __m512i) {
        let mut lo = [0u32; 16];
        let mut hi = [0u32; 16];
        for k in 0..16 {
            let t = ts[base + k];
            lo[k] = t as u32;
            hi[k] = (t >> 32) as u32;
        }
        (
            _mm512_loadu_si512(lo.as_ptr() as *const __m512i),
            _mm512_loadu_si512(hi.as_ptr() as *const __m512i),
        )
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn rounds16(s: &mut [__m512i; 16]) {
        macro_rules! g {
            ($a:expr, $b:expr, $c:expr, $d:expr) => {
                s[$a] = _mm512_add_epi32(s[$a], s[$b]);
                s[$d] = _mm512_ror_epi32::<16>(_mm512_xor_si512(s[$d], s[$a]));
                s[$c] = _mm512_add_epi32(s[$c], s[$d]);
                s[$b] = _mm512_ror_epi32::<12>(_mm512_xor_si512(s[$b], s[$c]));
                s[$a] = _mm512_add_epi32(s[$a], s[$b]);
                s[$d] = _mm512_ror_epi32::<8>(_mm512_xor_si512(s[$d], s[$a]));
                s[$c] = _mm512_add_epi32(s[$c], s[$d]);
                s[$b] = _mm512_ror_epi32::<7>(_mm512_xor_si512(s[$b], s[$c]));
            };
        }
        for _ in 0..7 {
            g!(0, 4, 8, 12);
            g!(1, 5, 9, 13);
            g!(2, 6, 10, 14);
            g!(3, 7, 11, 15);
            g!(0, 5, 10, 15);
            g!(1, 6, 11, 12);
            g!(2, 7, 8, 13);
            g!(3, 4, 9, 14);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn rounds32(a: &mut [__m512i; 16], b: &mut [__m512i; 16]) {
        macro_rules! gpair {
            ($i0:expr, $i1:expr, $i2:expr, $i3:expr) => {
                a[$i0] = _mm512_add_epi32(a[$i0], a[$i1]);
                b[$i0] = _mm512_add_epi32(b[$i0], b[$i1]);
                a[$i3] = _mm512_ror_epi32::<16>(_mm512_xor_si512(a[$i3], a[$i0]));
                b[$i3] = _mm512_ror_epi32::<16>(_mm512_xor_si512(b[$i3], b[$i0]));
                a[$i2] = _mm512_add_epi32(a[$i2], a[$i3]);
                b[$i2] = _mm512_add_epi32(b[$i2], b[$i3]);
                a[$i1] = _mm512_ror_epi32::<12>(_mm512_xor_si512(a[$i1], a[$i2]));
                b[$i1] = _mm512_ror_epi32::<12>(_mm512_xor_si512(b[$i1], b[$i2]));
                a[$i0] = _mm512_add_epi32(a[$i0], a[$i1]);
                b[$i0] = _mm512_add_epi32(b[$i0], b[$i1]);
                a[$i3] = _mm512_ror_epi32::<8>(_mm512_xor_si512(a[$i3], a[$i0]));
                b[$i3] = _mm512_ror_epi32::<8>(_mm512_xor_si512(b[$i3], b[$i0]));
                a[$i2] = _mm512_add_epi32(a[$i2], a[$i3]);
                b[$i2] = _mm512_add_epi32(b[$i2], b[$i3]);
                a[$i1] = _mm512_ror_epi32::<7>(_mm512_xor_si512(a[$i1], a[$i2]));
                b[$i1] = _mm512_ror_epi32::<7>(_mm512_xor_si512(b[$i1], b[$i2]));
            };
        }
        for _ in 0..7 {
            gpair!(0, 4, 8, 12);
            gpair!(1, 5, 9, 13);
            gpair!(2, 6, 10, 14);
            gpair!(3, 7, 11, 15);
            gpair!(0, 5, 10, 15);
            gpair!(1, 6, 11, 12);
            gpair!(2, 7, 8, 13);
            gpair!(3, 4, 9, 14);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    pub unsafe fn p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [_mm512_set1_epi32(pw[0] as i32), _mm512_set1_epi32(pw[1] as i32), _mm512_set1_epi32(pw[2] as i32), _mm512_set1_epi32(pw[3] as i32)];
        let iv = [_mm512_set1_epi32(IV[0] as i32), _mm512_set1_epi32(IV[1] as i32), _mm512_set1_epi32(IV[2] as i32), _mm512_set1_epi32(IV[3] as i32)];
        let zero = _mm512_setzero_si512();
        let flg = _mm512_set1_epi32(FLAGS_M0 as i32);
        let n = xs.len();
        let mut i = 0;
        while i + 32 <= n {
            let x0 = load_trans16(xs, i);
            let x1 = load_trans16(xs, i + 16);
            let (t0l, t0h) = load_t16(ts, i);
            let (t1l, t1h) = load_t16(ts, i + 16);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], out, i);
            store_trans16([_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])], out, i + 16);
            i += 32;
        }
        while i + 16 <= n {
            let x0 = load_trans16(xs, i);
            let (t0l, t0h) = load_t16(ts, i);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], out, i);
            i += 16;
        }
        let rem = n - i;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans16(&px, 0);
            let (t0l, t0h) = load_t16(&pt, 0);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem > 0 {
            avx2::p16_batch(p16, &xs[i..], &ts[i..], &mut out[i..]);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    pub unsafe fn p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let pw = read_u32x4(p16);
        let p = [_mm512_set1_epi32(pw[0] as i32), _mm512_set1_epi32(pw[1] as i32), _mm512_set1_epi32(pw[2] as i32), _mm512_set1_epi32(pw[3] as i32)];
        let iv = [_mm512_set1_epi32(IV[0] as i32), _mm512_set1_epi32(IV[1] as i32), _mm512_set1_epi32(IV[2] as i32), _mm512_set1_epi32(IV[3] as i32)];
        let zero = _mm512_setzero_si512();
        let one = _mm512_set1_epi32(1);
        let flg = _mm512_set1_epi32(FLAGS_M0 as i32);
        let n = xs.len();
        let mut i = 0;
        while i + 32 <= n {
            let mut x0 = load_trans16(xs, i);
            let mut x1 = load_trans16(xs, i + 16);
            let (mut t0l, t0h) = load_t16(t_bases, i);
            let (mut t1l, t1h) = load_t16(t_bases, i + 16);
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
                rounds32(&mut s0, &mut s1);
                x0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
                x1 = [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])];
                t0l = _mm512_add_epi32(t0l, one);
                t1l = _mm512_add_epi32(t1l, one);
            }
            store_trans16(x0, xs, i);
            store_trans16(x1, xs, i + 16);
            i += 32;
        }
        while i + 16 <= n {
            let mut x0 = load_trans16(xs, i);
            let (mut t0l, t0h) = load_t16(t_bases, i);
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds16(&mut s0);
                x0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
                t0l = _mm512_add_epi32(t0l, one);
            }
            store_trans16(x0, xs, i);
            i += 16;
        }
        if i < n {
            avx2::p16_chain(p16, &mut xs[i..], &t_bases[i..], steps);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    pub unsafe fn merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [_mm512_set1_epi32(pw[0] as i32), _mm512_set1_epi32(pw[1] as i32), _mm512_set1_epi32(pw[2] as i32), _mm512_set1_epi32(pw[3] as i32)];
        let iv = [_mm512_set1_epi32(IV[0] as i32), _mm512_set1_epi32(IV[1] as i32), _mm512_set1_epi32(IV[2] as i32), _mm512_set1_epi32(IV[3] as i32)];
        let zero = _mm512_setzero_si512();
        let one = _mm512_set1_epi32(1);
        let flg = _mm512_set1_epi32(FLAGS_M0 as i32);
        let n = ls.len();
        let mut i = 0;
        while i + 32 <= n {
            let l0 = load_trans16(ls, i);
            let l1 = load_trans16(ls, i + 16);
            let (t0l, t0h) = load_t16(t0s, i);
            let (t1l, t1h) = load_t16(t0s, i + 16);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let u1 = [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])];
            let r0 = load_trans16(rs, i);
            let r1 = load_trans16(rs, i + 16);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            let mut q1 = [r1[0], r1[1], r1[2], r1[3], u1[0], u1[1], u1[2], u1[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t1l, one), t1h, zero, flg];
            rounds32(&mut q0, &mut q1);
            store_trans16([_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])], out, i);
            store_trans16([_mm512_xor_si512(q1[0], q1[8]), _mm512_xor_si512(q1[1], q1[9]), _mm512_xor_si512(q1[2], q1[10]), _mm512_xor_si512(q1[3], q1[11])], out, i + 16);
            i += 32;
        }
        while i + 16 <= n {
            let l0 = load_trans16(ls, i);
            let (t0l, t0h) = load_t16(t0s, i);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let r0 = load_trans16(rs, i);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            rounds16(&mut q0);
            store_trans16([_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])], out, i);
            i += 16;
        }
        let rem = n - i;
        if rem >= 9 {
            let mut pl = [[0u8; 16]; 16];
            let mut pr = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            pl[..rem].copy_from_slice(&ls[i..n]);
            pr[..rem].copy_from_slice(&rs[i..n]);
            pt[..rem].copy_from_slice(&t0s[i..n]);
            let l0 = load_trans16(&pl, 0);
            let (t0l, t0h) = load_t16(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let r0 = load_trans16(&pr, 0);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            rounds16(&mut q0);
            store_trans16([_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem > 0 {
            avx2::merge_batch(p16, &ls[i..], &rs[i..], &t0s[i..], &mut out[i..]);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    pub unsafe fn gen_batch(los: &[[u8; 16]], his: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let iv = [_mm512_set1_epi32(IV[0] as i32), _mm512_set1_epi32(IV[1] as i32), _mm512_set1_epi32(IV[2] as i32), _mm512_set1_epi32(IV[3] as i32)];
        let zero = _mm512_setzero_si512();
        let flg = _mm512_set1_epi32(FLAGS_M0 as i32);
        let n = los.len();
        let mut i = 0;
        while i + 32 <= n {
            let l0 = load_trans16(los, i);
            let l1 = load_trans16(los, i + 16);
            let h0 = load_trans16(his, i);
            let h1 = load_trans16(his, i + 16);
            let (t0l, t0h) = load_t16(ts, i);
            let (t1l, t1h) = load_t16(ts, i + 16);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], h1[0], h1[1], h1[2], h1[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], out, i);
            store_trans16([_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])], out, i + 16);
            i += 32;
        }
        while i + 16 <= n {
            let l0 = load_trans16(los, i);
            let h0 = load_trans16(his, i);
            let (t0l, t0h) = load_t16(ts, i);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], out, i);
            i += 16;
        }
        let rem = n - i;
        if rem >= 9 {
            let mut pl = [[0u8; 16]; 16];
            let mut ph = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            pl[..rem].copy_from_slice(&los[i..n]);
            ph[..rem].copy_from_slice(&his[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let l0 = load_trans16(&pl, 0);
            let h0 = load_trans16(&ph, 0);
            let (t0l, t0h) = load_t16(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16([_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem > 0 {
            avx2::gen_batch(&los[i..], &his[i..], &ts[i..], &mut out[i..]);
        }
    }

    #[target_feature(enable = "avx512f,avx512vl")]
    pub unsafe fn prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
        let mut kw = [0u32; 8];
        for j in 0..8 {
            kw[j] = u32::from_le_bytes(key[4 * j..4 * j + 4].try_into().unwrap());
        }
        let kv = [
            _mm512_set1_epi32(kw[0] as i32), _mm512_set1_epi32(kw[1] as i32),
            _mm512_set1_epi32(kw[2] as i32), _mm512_set1_epi32(kw[3] as i32),
            _mm512_set1_epi32(kw[4] as i32), _mm512_set1_epi32(kw[5] as i32),
            _mm512_set1_epi32(kw[6] as i32), _mm512_set1_epi32(kw[7] as i32),
        ];
        let iv = [_mm512_set1_epi32(IV[0] as i32), _mm512_set1_epi32(IV[1] as i32), _mm512_set1_epi32(IV[2] as i32), _mm512_set1_epi32(IV[3] as i32)];
        let zero = _mm512_setzero_si512();
        let flg = _mm512_set1_epi32(FLAGS_M0 as i32);
        let n_calls = (out.len() + 1) / 2;
        let mut c = 0usize;
        while c + 16 <= n_calls && 2 * (c + 16) <= out.len() {
            let mut tl = [0u32; 16];
            let mut th = [0u32; 16];
            for k in 0..16 {
                let t = t_start + (c + k) as u64;
                tl[k] = t as u32;
                th[k] = (t >> 32) as u32;
            }
            let mut s0 = [
                kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7],
                iv[0], iv[1], iv[2], iv[3],
                _mm512_loadu_si512(tl.as_ptr() as *const __m512i),
                _mm512_loadu_si512(th.as_ptr() as *const __m512i),
                zero, flg,
            ];
            rounds16(&mut s0);
            let mut w = [[0u32; 16]; 8];
            for j in 0..8 {
                _mm512_storeu_si512(w[j].as_mut_ptr() as *mut __m512i, _mm512_xor_si512(s0[j], s0[j + 8]));
            }
            for k in 0..16 {
                let p0 = out[2 * (c + k)].as_mut_ptr() as *mut u32;
                let p1 = out[2 * (c + k) + 1].as_mut_ptr() as *mut u32;
                p0.add(0).write_unaligned(w[0][k]);
                p0.add(1).write_unaligned(w[1][k]);
                p0.add(2).write_unaligned(w[2][k]);
                p0.add(3).write_unaligned(w[3][k]);
                p1.add(0).write_unaligned(w[4][k]);
                p1.add(1).write_unaligned(w[5][k]);
                p1.add(2).write_unaligned(w[6][k]);
                p1.add(3).write_unaligned(w[7][k]);
            }
            c += 16;
        }
        if 2 * c < out.len() {
            avx2::prf32_contig(key, t_start + c as u64, &mut out[2 * c..]);
        }
    }
}

// ============================================================================
// x86-64 AVX2 backend (Zen 3 + AVX-512 tail handler)
// ============================================================================
#[cfg(target_arch = "x86_64")]
mod avx2 {
    use super::*;
    use core::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn rot16(x: __m256i, m16: __m256i) -> __m256i {
        _mm256_shuffle_epi8(x, m16)
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn rot8(x: __m256i, m8: __m256i) -> __m256i {
        _mm256_shuffle_epi8(x, m8)
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn rot12(x: __m256i) -> __m256i {
        _mm256_or_si256(_mm256_srli_epi32::<12>(x), _mm256_slli_epi32::<20>(x))
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn rot7(x: __m256i) -> __m256i {
        _mm256_or_si256(_mm256_srli_epi32::<7>(x), _mm256_slli_epi32::<25>(x))
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn load_trans8(xs: &[[u8; 16]], base: usize) -> [__m256i; 4] {
        let mut w0 = [0u32; 8];
        let mut w1 = [0u32; 8];
        let mut w2 = [0u32; 8];
        let mut w3 = [0u32; 8];
        for k in 0..8 {
            let p = xs[base + k].as_ptr() as *const u32;
            w0[k] = p.add(0).read_unaligned();
            w1[k] = p.add(1).read_unaligned();
            w2[k] = p.add(2).read_unaligned();
            w3[k] = p.add(3).read_unaligned();
        }
        [
            _mm256_loadu_si256(w0.as_ptr() as *const __m256i),
            _mm256_loadu_si256(w1.as_ptr() as *const __m256i),
            _mm256_loadu_si256(w2.as_ptr() as *const __m256i),
            _mm256_loadu_si256(w3.as_ptr() as *const __m256i),
        ]
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn store_trans8(cols: [__m256i; 4], out: &mut [[u8; 16]], base: usize) {
        let mut w0 = [0u32; 8];
        let mut w1 = [0u32; 8];
        let mut w2 = [0u32; 8];
        let mut w3 = [0u32; 8];
        _mm256_storeu_si256(w0.as_mut_ptr() as *mut __m256i, cols[0]);
        _mm256_storeu_si256(w1.as_mut_ptr() as *mut __m256i, cols[1]);
        _mm256_storeu_si256(w2.as_mut_ptr() as *mut __m256i, cols[2]);
        _mm256_storeu_si256(w3.as_mut_ptr() as *mut __m256i, cols[3]);
        for k in 0..8 {
            let p = out[base + k].as_mut_ptr() as *mut u32;
            p.add(0).write_unaligned(w0[k]);
            p.add(1).write_unaligned(w1[k]);
            p.add(2).write_unaligned(w2[k]);
            p.add(3).write_unaligned(w3[k]);
        }
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn load_t8(ts: &[u64], base: usize) -> (__m256i, __m256i) {
        let mut lo = [0u32; 8];
        let mut hi = [0u32; 8];
        for k in 0..8 {
            let t = ts[base + k];
            lo[k] = t as u32;
            hi[k] = (t >> 32) as u32;
        }
        (
            _mm256_loadu_si256(lo.as_ptr() as *const __m256i),
            _mm256_loadu_si256(hi.as_ptr() as *const __m256i),
        )
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn rounds8(s: &mut [__m256i; 16]) {
        let m16 = _mm256_setr_epi8(
            2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13,
            2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13,
        );
        let m8 = _mm256_setr_epi8(
            1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12,
            1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12,
        );
        macro_rules! g {
            ($a:expr, $b:expr, $c:expr, $d:expr) => {
                s[$a] = _mm256_add_epi32(s[$a], s[$b]);
                s[$d] = rot16(_mm256_xor_si256(s[$d], s[$a]), m16);
                s[$c] = _mm256_add_epi32(s[$c], s[$d]);
                s[$b] = rot12(_mm256_xor_si256(s[$b], s[$c]));
                s[$a] = _mm256_add_epi32(s[$a], s[$b]);
                s[$d] = rot8(_mm256_xor_si256(s[$d], s[$a]), m8);
                s[$c] = _mm256_add_epi32(s[$c], s[$d]);
                s[$b] = rot7(_mm256_xor_si256(s[$b], s[$c]));
            };
        }
        for _ in 0..7 {
            g!(0, 4, 8, 12);
            g!(1, 5, 9, 13);
            g!(2, 6, 10, 14);
            g!(3, 7, 11, 15);
            g!(0, 5, 10, 15);
            g!(1, 6, 11, 12);
            g!(2, 7, 8, 13);
            g!(3, 4, 9, 14);
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [_mm256_set1_epi32(pw[0] as i32), _mm256_set1_epi32(pw[1] as i32), _mm256_set1_epi32(pw[2] as i32), _mm256_set1_epi32(pw[3] as i32)];
        let iv = [_mm256_set1_epi32(IV[0] as i32), _mm256_set1_epi32(IV[1] as i32), _mm256_set1_epi32(IV[2] as i32), _mm256_set1_epi32(IV[3] as i32)];
        let zero = _mm256_setzero_si256();
        let flg = _mm256_set1_epi32(FLAGS_M0 as i32);
        let n = xs.len();
        let mut i = 0;
        while i + 8 <= n {
            let x0 = load_trans8(xs, i);
            let (t0l, t0h) = load_t8(ts, i);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8([_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])], out, i);
            i += 8;
        }
        let rem = n - i;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans8(&px, 0);
            let (t0l, t0h) = load_t8(&pt, 0);
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8([_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else {
            while i < n {
                out[i] = m0_16_scalar(&xs[i], p16, ts[i]);
                i += 1;
            }
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let pw = read_u32x4(p16);
        let p = [_mm256_set1_epi32(pw[0] as i32), _mm256_set1_epi32(pw[1] as i32), _mm256_set1_epi32(pw[2] as i32), _mm256_set1_epi32(pw[3] as i32)];
        let iv = [_mm256_set1_epi32(IV[0] as i32), _mm256_set1_epi32(IV[1] as i32), _mm256_set1_epi32(IV[2] as i32), _mm256_set1_epi32(IV[3] as i32)];
        let zero = _mm256_setzero_si256();
        let one = _mm256_set1_epi32(1);
        let flg = _mm256_set1_epi32(FLAGS_M0 as i32);
        let n = xs.len();
        let mut i = 0;
        while i + 8 <= n {
            let mut x0 = load_trans8(xs, i);
            let (mut t0l, t0h) = load_t8(t_bases, i);
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds8(&mut s0);
                x0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
                t0l = _mm256_add_epi32(t0l, one);
            }
            store_trans8(x0, xs, i);
            i += 8;
        }
        while i < n {
            let mut x = xs[i];
            for s in 0..steps {
                x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
            }
            xs[i] = x;
            i += 1;
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let pw = read_u32x4(p16);
        let p = [_mm256_set1_epi32(pw[0] as i32), _mm256_set1_epi32(pw[1] as i32), _mm256_set1_epi32(pw[2] as i32), _mm256_set1_epi32(pw[3] as i32)];
        let iv = [_mm256_set1_epi32(IV[0] as i32), _mm256_set1_epi32(IV[1] as i32), _mm256_set1_epi32(IV[2] as i32), _mm256_set1_epi32(IV[3] as i32)];
        let zero = _mm256_setzero_si256();
        let one = _mm256_set1_epi32(1);
        let flg = _mm256_set1_epi32(FLAGS_M0 as i32);
        let n = ls.len();
        let mut i = 0;
        while i + 8 <= n {
            let l0 = load_trans8(ls, i);
            let (t0l, t0h) = load_t8(t0s, i);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            let u0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
            let r0 = load_trans8(rs, i);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm256_or_si256(t0l, one), t0h, zero, flg];
            rounds8(&mut q0);
            store_trans8([_mm256_xor_si256(q0[0], q0[8]), _mm256_xor_si256(q0[1], q0[9]), _mm256_xor_si256(q0[2], q0[10]), _mm256_xor_si256(q0[3], q0[11])], out, i);
            i += 8;
        }
        let rem = n - i;
        if rem >= 4 {
            let mut pl = [[0u8; 16]; 8];
            let mut pr = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&ls[i..n]);
            pr[..rem].copy_from_slice(&rs[i..n]);
            pt[..rem].copy_from_slice(&t0s[i..n]);
            let l0 = load_trans8(&pl, 0);
            let (t0l, t0h) = load_t8(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            let u0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
            let r0 = load_trans8(&pr, 0);
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm256_or_si256(t0l, one), t0h, zero, flg];
            rounds8(&mut q0);
            store_trans8([_mm256_xor_si256(q0[0], q0[8]), _mm256_xor_si256(q0[1], q0[9]), _mm256_xor_si256(q0[2], q0[10]), _mm256_xor_si256(q0[3], q0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else {
            while i < n {
                out[i] = m0_merge_scalar(p16, &ls[i], &rs[i], t0s[i]);
                i += 1;
            }
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn gen_batch(los: &[[u8; 16]], his: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let iv = [_mm256_set1_epi32(IV[0] as i32), _mm256_set1_epi32(IV[1] as i32), _mm256_set1_epi32(IV[2] as i32), _mm256_set1_epi32(IV[3] as i32)];
        let zero = _mm256_setzero_si256();
        let flg = _mm256_set1_epi32(FLAGS_M0 as i32);
        let n = los.len();
        let mut i = 0;
        while i + 8 <= n {
            let l0 = load_trans8(los, i);
            let h0 = load_trans8(his, i);
            let (t0l, t0h) = load_t8(ts, i);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8([_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])], out, i);
            i += 8;
        }
        let rem = n - i;
        if rem >= 4 {
            let mut pl = [[0u8; 16]; 8];
            let mut ph = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&los[i..n]);
            ph[..rem].copy_from_slice(&his[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let l0 = load_trans8(&pl, 0);
            let h0 = load_trans8(&ph, 0);
            let (t0l, t0h) = load_t8(&pt, 0);
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8([_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])], &mut po, 0);
            out[i..n].copy_from_slice(&po[..rem]);
        } else {
            while i < n {
                out[i] = m0_16_scalar(&los[i], &his[i], ts[i]);
                i += 1;
            }
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
        let mut kw = [0u32; 8];
        for j in 0..8 {
            kw[j] = u32::from_le_bytes(key[4 * j..4 * j + 4].try_into().unwrap());
        }
        let kv = [
            _mm256_set1_epi32(kw[0] as i32), _mm256_set1_epi32(kw[1] as i32),
            _mm256_set1_epi32(kw[2] as i32), _mm256_set1_epi32(kw[3] as i32),
            _mm256_set1_epi32(kw[4] as i32), _mm256_set1_epi32(kw[5] as i32),
            _mm256_set1_epi32(kw[6] as i32), _mm256_set1_epi32(kw[7] as i32),
        ];
        let iv = [_mm256_set1_epi32(IV[0] as i32), _mm256_set1_epi32(IV[1] as i32), _mm256_set1_epi32(IV[2] as i32), _mm256_set1_epi32(IV[3] as i32)];
        let zero = _mm256_setzero_si256();
        let flg = _mm256_set1_epi32(FLAGS_M0 as i32);
        let n_calls = (out.len() + 1) / 2;
        let mut c = 0usize;
        while c + 8 <= n_calls && 2 * (c + 8) <= out.len() {
            let mut tl = [0u32; 8];
            let mut th = [0u32; 8];
            for k in 0..8 {
                let t = t_start + (c + k) as u64;
                tl[k] = t as u32;
                th[k] = (t >> 32) as u32;
            }
            let mut s0 = [
                kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7],
                iv[0], iv[1], iv[2], iv[3],
                _mm256_loadu_si256(tl.as_ptr() as *const __m256i),
                _mm256_loadu_si256(th.as_ptr() as *const __m256i),
                zero, flg,
            ];
            rounds8(&mut s0);
            let mut w = [[0u32; 8]; 8];
            for j in 0..8 {
                _mm256_storeu_si256(w[j].as_mut_ptr() as *mut __m256i, _mm256_xor_si256(s0[j], s0[j + 8]));
            }
            for k in 0..8 {
                let p0 = out[2 * (c + k)].as_mut_ptr() as *mut u32;
                let p1 = out[2 * (c + k) + 1].as_mut_ptr() as *mut u32;
                p0.add(0).write_unaligned(w[0][k]);
                p0.add(1).write_unaligned(w[1][k]);
                p0.add(2).write_unaligned(w[2][k]);
                p0.add(3).write_unaligned(w[3][k]);
                p1.add(0).write_unaligned(w[4][k]);
                p1.add(1).write_unaligned(w[5][k]);
                p1.add(2).write_unaligned(w[6][k]);
                p1.add(3).write_unaligned(w[7][k]);
            }
            c += 8;
        }
        while c < n_calls {
            let b32 = m0_32_scalar(key, t_start + c as u64);
            let idx = 2 * c;
            out[idx].copy_from_slice(&b32[0..16]);
            if idx + 1 < out.len() {
                out[idx + 1].copy_from_slice(&b32[16..32]);
            }
            c += 1;
        }
    }
}

// ============================================================================
// Public runtime-dispatched API
// ============================================================================

#[inline]
pub fn m0_p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
    debug_assert_eq!(xs.len(), ts.len());
    debug_assert_eq!(xs.len(), out.len());
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::p16_batch(p16, xs, ts, out) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { avx512::p16_batch(p16, xs, ts, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { avx2::p16_batch(p16, xs, ts, out) };
            return;
        }
    }
    #[allow(unreachable_code)]
    for i in 0..xs.len() {
        out[i] = m0_16_scalar(&xs[i], p16, ts[i]);
    }
}

#[inline]
pub fn m0_p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
    debug_assert_eq!(xs.len(), t_bases.len());
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::p16_chain(p16, xs, t_bases, steps) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { avx512::p16_chain(p16, xs, t_bases, steps) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { avx2::p16_chain(p16, xs, t_bases, steps) };
            return;
        }
    }
    #[allow(unreachable_code)]
    for i in 0..xs.len() {
        let mut x = xs[i];
        for s in 0..steps {
            x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
        }
        xs[i] = x;
    }
}

#[inline]
pub fn m0_merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
    debug_assert_eq!(ls.len(), rs.len());
    debug_assert_eq!(ls.len(), t0s.len());
    debug_assert_eq!(ls.len(), out.len());
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::merge_batch(p16, ls, rs, t0s, out) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { avx512::merge_batch(p16, ls, rs, t0s, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { avx2::merge_batch(p16, ls, rs, t0s, out) };
            return;
        }
    }
    #[allow(unreachable_code)]
    for i in 0..ls.len() {
        out[i] = m0_merge_scalar(p16, &ls[i], &rs[i], t0s[i]);
    }
}

#[inline]
pub fn m0_gen_batch(los: &[[u8; 16]], his: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
    debug_assert_eq!(los.len(), his.len());
    debug_assert_eq!(los.len(), ts.len());
    debug_assert_eq!(los.len(), out.len());
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::gen_batch(los, his, ts, out) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { avx512::gen_batch(los, his, ts, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { avx2::gen_batch(los, his, ts, out) };
            return;
        }
    }
    #[allow(unreachable_code)]
    for i in 0..los.len() {
        out[i] = m0_16_scalar(&los[i], &his[i], ts[i]);
    }
}

/// Contiguous 32 B/call `m = 0` PRF (`0x66` base: 2 x 16 B outputs per counter `t`).
#[inline]
pub fn m0_prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::prf32_contig(key, t_start, out) };
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { avx512::prf32_contig(key, t_start, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { avx2::prf32_contig(key, t_start, out) };
            return;
        }
    }
    #[allow(unreachable_code)]
    {
        let n_calls = (out.len() + 1) / 2;
        for c in 0..n_calls {
            let b32 = m0_32_scalar(key, t_start + c as u64);
            let idx = 2 * c;
            out[idx].copy_from_slice(&b32[0..16]);
            if idx + 1 < out.len() {
                out[idx + 1].copy_from_slice(&b32[16..32]);
            }
        }
    }
}

/// Contiguous 64 B/call `m = 0` PRF (4 x 16 B outputs per counter `t`) using `blake3-servil-core`'s
/// Z3-proved `xof0` kernels (AVX-512 x32, AVX2 x8, SME2 x16, NEON p11)!
#[inline]
pub fn m0_prf64_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
    let mut reader = blake3_servil_core::convenience::hash_xof(blake3_servil_core::Mode::Keyed(key), &[]);
    reader.set_position(t_start << 6);
    // Sound: `[[u8; 16]]` has identical layout to `[u8; out.len() * 16]`.
    let bytes = unsafe { core::slice::from_raw_parts_mut(out.as_mut_ptr() as *mut u8, out.len() * 16) };
    reader.fill(bytes);
}

/// Exact single-call literal `BLAKE3_keyed_XOF(key, msg, seek = 64 * t)` into `out`.
#[inline]
pub fn b3_xof(key: &[u8; 32], msg: &[u8], t: u64, out: &mut [u8]) {
    let mut r = blake3_servil_core::convenience::hash_xof(blake3_servil_core::Mode::Keyed(key), msg);
    r.set_position(t << 6);
    r.fill(out);
}
