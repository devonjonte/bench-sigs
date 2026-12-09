//! Round-2 zero-spill, in-register-transpose SIMD `m = 0` BLAKE3 keyed XOF kernels.
//!
//! Key microarchitectural wins over Round 1:
//! 1. Zero register spills: 16-lane AVX-512 (`rounds16`: 29/32 `zmm` regs) and 4-lane NEON
//!    (`rounds4`: 30/32 `v` regs) with explicit 4-column lockstep scheduling to saturate all
//!    vector pipes (Apple M6/M4 4-wide NEON, Zen 5 / Ice Lake 2x512-bit AVX-512) without spilling.
//! 2. True in-register SIMD 4x4 word transpose (12 vector ops, zero scalar loads, zero bounds checks)
//!    using strided lane order (`[0,4,8,12, 1,5,9,13, 2,6,10,14, 3,7,11,15]` on AVX-512 and
//!    `[0,2,4,6, 1,3,5,7]` on AVX2), so no lane-crossing un-permute is ever needed on load or store.
//! 3. Zero-spill register-resident `m0_p16_chain` (all `steps` consecutive WOTS+ steps in registers)
//!    and fused 2-call `m0_merge_batch` (`u` stays in SIMD registers between Call 0 and Call 1).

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
pub fn m0_merge_scalar(p16: &[u8; 16], l: &[u8; 16], r: &[u8; 16], t0: u64) -> [u8; 16] {
    let u = m0_16_scalar(l, p16, t0);
    m0_16_scalar(r, &u, t0 | 1)
}

// ============================================================================
// Apple M4 / M6 SME2 32/16-lane streaming-SVE assembly backend (macOS aarch64)
// ============================================================================
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
mod sme2 {
    use super::*;
    use std::sync::atomic::{AtomicU8, Ordering};

    unsafe extern "C" {
        fn sysctlbyname(
            name: *const core::ffi::c_char,
            oldp: *mut core::ffi::c_void,
            oldlenp: *mut usize,
            newp: *const core::ffi::c_void,
            newlen: usize,
        ) -> i32;
        fn m0_sme2_p16_chain35(p16: *const u8, xs: *mut u8, t_bases: *const u64, groups35: usize, steps: usize) -> u64;
        fn m0_sme2_p16_chain32(p16: *const u8, xs: *mut u8, t_bases: *const u64, groups32: usize, steps: usize) -> u64;
        fn m0_sme2_p16_chain16(p16: *const u8, xs: *mut u8, t_bases: *const u64, groups16: usize, steps: usize) -> u64;
        fn m0_sme2_p16_batch32(p16: *const u8, xs: *const u8, ts: *const u64, out: *mut u8, groups32: usize) -> u64;
        fn m0_sme2_merge_batch32(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups32: usize) -> u64;
        fn m0_sme2_merge_batch16(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups16: usize) -> u64;
        fn m0_sme2_prf32_batch32(key: *const u8, ts: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups32: usize) -> u64;
        fn m0_sme2_p16_varlen32(p16: *const u8, xs: *mut u8, ts: *const u64, steps_u32: *const u32, groups32: usize) -> u64;
        fn m0_sme2_verify_chains_session(
            p16: *const u8,
            xs: *mut u8,
            ts: *const u64,
            plans_u64: *const [u64; 3],
            n_plans: usize,
        ) -> u64;
        fn m0_sme2_verify_waves_session(
            p16: *const u8,
            nodes: *mut u8,
            ops_u16x4: *const [u16; 4],
            t0s: *const u64,
            wave_lens: *const u64,
            n_waves: usize,
        ) -> u64;
    }

    static HAS_SME2: AtomicU8 = AtomicU8::new(0); // 0=unknown, 1=no, 2=yes

    #[inline]
    pub fn available() -> bool {
        let v = HAS_SME2.load(Ordering::Relaxed);
        if v != 0 {
            return v == 2;
        }
        let mut val: i32 = 0;
        let mut len: usize = core::mem::size_of::<i32>();
        let ok = unsafe {
            sysctlbyname(
                b"hw.optional.arm.FEAT_SME2\0".as_ptr() as *const core::ffi::c_char,
                &mut val as *mut i32 as *mut core::ffi::c_void,
                &mut len,
                core::ptr::null(),
                0,
            ) == 0 && val == 1
        };
        HAS_SME2.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
        ok
    }

    pub unsafe fn p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) -> bool {
        let n = xs.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            if m0_sme2_p16_batch32(p16.as_ptr(), xs.as_ptr() as *const u8, ts.as_ptr(), out.as_mut_ptr() as *mut u8, g32) == 0 {
                return false;
            }
            done = g32 * 32;
        }
        let rem = n - done;
        if rem >= 16 {
            out[done..done + 16].copy_from_slice(&xs[done..done + 16]);
            if m0_sme2_p16_chain16(p16.as_ptr(), out[done..].as_mut_ptr() as *mut u8, ts[done..].as_ptr(), 1, 1) == 0 {
                return false;
            }
            done += 16;
        }
        if done < n {
            neon::p16_batch(p16, &xs[done..], &ts[done..], &mut out[done..]);
        }
        true
    }

    pub unsafe fn p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) -> bool {
        if steps == 0 { return true; }
        let n = xs.len();
        let mut done = 0usize;
        // 35-lane hybrid (32 SME2 + 3 scalar GPRs): exact match for BLINCS-0x66 L=35!
        let g35 = n / 35;
        if g35 > 0 && steps >= 2 {
            if m0_sme2_p16_chain35(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, t_bases.as_ptr(), g35, steps) == 0 {
                return false;
            }
            done = g35 * 35;
        }
        let g32 = (n - done) / 32;
        if g32 > 0 {
            if m0_sme2_p16_chain32(p16.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, t_bases[done..].as_ptr(), g32, steps) == 0 {
                return false;
            }
            done += g32 * 32;
        }
        let g16 = (n - done) / 16;
        if g16 > 0 {
            if m0_sme2_p16_chain16(p16.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, t_bases[done..].as_ptr(), g16, steps) == 0 {
                return false;
            }
            done += g16 * 16;
        }
        let rem = n - done;
        if rem >= 10 && steps >= 3 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            px[..rem].copy_from_slice(&xs[done..n]);
            pt[..rem].copy_from_slice(&t_bases[done..n]);
            if m0_sme2_p16_chain16(p16.as_ptr(), px.as_mut_ptr() as *mut u8, pt.as_ptr(), 1, steps) == 0 {
                return false;
            }
            xs[done..n].copy_from_slice(&px[..rem]);
        } else if rem > 0 {
            neon::p16_chain(p16, &mut xs[done..], &t_bases[done..], steps);
        }
        true
    }

    pub unsafe fn verify_chains_session(
        p16: &[u8; 16],
        xs: &mut [[u8; 16]],
        ts: &[u64],
        plans: &[[u64; 3]],
    ) -> bool {
        m0_sme2_verify_chains_session(
            p16.as_ptr(),
            xs.as_mut_ptr() as *mut u8,
            ts.as_ptr(),
            plans.as_ptr(),
            plans.len(),
        ) != 0
    }

    pub unsafe fn p16_varlen32(p16: &[u8; 16], xs: &mut [[u8; 16]], ts: &[u64], steps: &[u32]) -> bool {
        debug_assert_eq!(xs.len() % 32, 0);
        let g32 = xs.len() / 32;
        if g32 == 0 { return true; }
        m0_sme2_p16_varlen32(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, ts.as_ptr(), steps.as_ptr(), g32) != 0
    }

    pub unsafe fn merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) -> bool {
        let n = ls.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            if m0_sme2_merge_batch32(
                p16.as_ptr(),
                ls.as_ptr() as *const u8,
                rs.as_ptr() as *const u8,
                t0s.as_ptr(),
                out.as_mut_ptr() as *mut u8,
                g32,
            ) == 0 {
                return false;
            }
            done = g32 * 32;
        }
        let g16 = (n - done) / 16;
        if g16 > 0 {
            if m0_sme2_merge_batch16(
                p16.as_ptr(),
                ls[done..].as_ptr() as *const u8,
                rs[done..].as_ptr() as *const u8,
                t0s[done..].as_ptr(),
                out[done..].as_mut_ptr() as *mut u8,
                g16,
            ) == 0 {
                return false;
            }
            done += g16 * 16;
        }
        if done < n {
            neon::merge_batch(p16, &ls[done..], &rs[done..], &t0s[done..], &mut out[done..]);
        }
        true
    }

    pub unsafe fn verify_waves(
        p16: &[u8; 16],
        nodes: &mut [[u8; 16]],
        ops: &[[u16; 4]],
        t0s: &[u64],
        wave_lens: &[u64],
    ) -> bool {
        m0_sme2_verify_waves_session(
            p16.as_ptr(),
            nodes.as_mut_ptr() as *mut u8,
            ops.as_ptr(),
            t0s.as_ptr(),
            wave_lens.as_ptr(),
            wave_lens.len(),
        ) != 0
    }

    pub unsafe fn prf32_batch(key: &[u8; 32], ts: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) -> bool {
        let n = ts.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            if m0_sme2_prf32_batch32(
                key.as_ptr(),
                ts.as_ptr(),
                out_lo.as_mut_ptr() as *mut u8,
                out_hi.as_mut_ptr() as *mut u8,
                g32,
            ) == 0 {
                return false;
            }
            done = g32 * 32;
        }
        for i in done..n {
            let b32 = m0_32_scalar(key, ts[i]);
            out_lo[i].copy_from_slice(&b32[0..16]);
            out_hi[i].copy_from_slice(&b32[16..32]);
        }
        true
    }

    pub unsafe fn prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) -> bool {
        let n_calls = (out.len() + 1) / 2;
        let full_g32 = (out.len() / 64).min(n_calls / 32);
        if full_g32 == 0 {
            return false;
        }
        let mut ts_buf = [0u64; 512];
        let mut lo_buf = [[0u8; 16]; 512];
        let mut hi_buf = [[0u8; 16]; 512];
        let mut done_g = 0usize;
        while done_g < full_g32 {
            let g = (full_g32 - done_g).min(16);
            let cnt = g * 32;
            let t0 = t_start + (done_g * 32) as u64;
            for k in 0..cnt {
                ts_buf[k] = t0 + k as u64;
            }
            if m0_sme2_prf32_batch32(
                key.as_ptr(),
                ts_buf.as_ptr(),
                lo_buf.as_mut_ptr() as *mut u8,
                hi_buf.as_mut_ptr() as *mut u8,
                g,
            ) == 0 {
                return false;
            }
            let base = done_g * 64;
            for k in 0..cnt {
                out[base + 2 * k] = lo_buf[k];
                out[base + 2 * k + 1] = hi_buf[k];
            }
            done_g += g;
        }
        let done_items = full_g32 * 64;
        if done_items < out.len() {
            neon::prf32_contig(key, t_start + (full_g32 * 32) as u64, &mut out[done_items..]);
        }
        true
    }
}

// ============================================================================
// Linux AArch64 NEON hand-generated zero-spill lockstep assembly backend
// ============================================================================
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
mod neon_asm {
    use super::*;

    unsafe extern "C" {
        fn m0_neon_p16_chain5(p16: *const u8, xs: *mut u8, t_bases: *const u64, groups5: usize, steps: usize);
        fn m0_neon_p16_chain4(p16: *const u8, xs: *mut u8, t_bases: *const u64, groups4: usize, steps: usize);
        fn m0_neon_p16_batch4(p16: *const u8, xs: *const u8, ts: *const u64, out: *mut u8, groups4: usize);
        fn m0_neon_merge_batch4(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups4: usize);
        fn m0_neon_prf32_batch4(key: *const u8, ts: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups4: usize);
    }

    pub unsafe fn p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let g = xs.len() / 4;
        if g > 0 {
            m0_neon_p16_batch4(p16.as_ptr(), xs.as_ptr() as *const u8, ts.as_ptr(), out.as_mut_ptr() as *mut u8, g);
        }
        for i in (g * 4)..xs.len() {
            out[i] = m0_16_scalar(&xs[i], p16, ts[i]);
        }
    }

    pub unsafe fn p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let n = xs.len();
        let mut done = 0usize;
        // 5-lane hybrid (4 NEON + 1 scalar GPR): exact divisor of BLINCS-0x66 L=35 = 7 x 5!
        let g5 = n / 5;
        if g5 > 0 {
            m0_neon_p16_chain5(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, t_bases.as_ptr(), g5, steps);
            done = g5 * 5;
        }
        let g4 = (n - done) / 4;
        if g4 > 0 {
            m0_neon_p16_chain4(p16.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, t_bases[done..].as_ptr(), g4, steps);
            done += g4 * 4;
        }
        for i in done..n {
            let mut x = xs[i];
            for s in 0..steps {
                x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
            }
            xs[i] = x;
        }
    }

    pub unsafe fn merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let g = ls.len() / 4;
        if g > 0 {
            m0_neon_merge_batch4(
                p16.as_ptr(),
                ls.as_ptr() as *const u8,
                rs.as_ptr() as *const u8,
                t0s.as_ptr(),
                out.as_mut_ptr() as *mut u8,
                g,
            );
        }
        for i in (g * 4)..ls.len() {
            out[i] = m0_merge_scalar(p16, &ls[i], &rs[i], t0s[i]);
        }
    }

    pub unsafe fn prf32_batch(key: &[u8; 32], ts: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) {
        let g = ts.len() / 4;
        if g > 0 {
            m0_neon_prf32_batch4(
                key.as_ptr(),
                ts.as_ptr(),
                out_lo.as_mut_ptr() as *mut u8,
                out_hi.as_mut_ptr() as *mut u8,
                g,
            );
        }
        for i in (g * 4)..ts.len() {
            let b32 = m0_32_scalar(key, ts[i]);
            out_lo[i].copy_from_slice(&b32[0..16]);
            out_hi[i].copy_from_slice(&b32[16..32]);
        }
    }
}

// ============================================================================
// Linux x86-64 AVX-512 (32/16-lane zero-spill) + AVX2 (8-lane vpshufb) assembly
// ============================================================================
#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
mod x86_asm {
    use super::*;

    unsafe extern "C" {
        fn m0_avx512_p16_chain32(p16: *const u8, xs: *mut u8, ts: *const u64, groups32: usize, steps: usize);
        fn m0_avx512_p16_chain16(p16: *const u8, xs: *mut u8, ts: *const u64, groups16: usize, steps: usize);
        fn m0_avx512_p16_batch32(p16: *const u8, xs: *const u8, ts: *const u64, out: *mut u8, groups32: usize);
        fn m0_avx512_merge_batch32(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups32: usize);
        fn m0_avx512_merge_batch16(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups16: usize);
        fn m0_avx512_prf32_batch32(key: *const u8, ts: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups32: usize);
        fn m0_avx512_p16_varlen32(p16: *const u8, xs: *mut u8, ts: *const u64, steps_u32: *const u32, groups32: usize);

        fn m0_avx2_p16_chain8(p16: *const u8, xs: *mut u8, ts: *const u64, groups8: usize, steps: usize);
        fn m0_avx2_p16_batch8(p16: *const u8, xs: *const u8, ts: *const u64, out: *mut u8, groups8: usize);
        fn m0_avx2_merge_batch8(p16: *const u8, ls: *const u8, rs: *const u8, t0s: *const u64, out: *mut u8, groups8: usize);
        fn m0_avx2_prf32_batch8(key: *const u8, ts: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups8: usize);
    }

    pub unsafe fn avx512_p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let n = xs.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            m0_avx512_p16_batch32(p16.as_ptr(), xs.as_ptr() as *const u8, ts.as_ptr(), out.as_mut_ptr() as *mut u8, g32);
            done = g32 * 32;
        }
        if n - done >= 16 {
            out[done..done + 16].copy_from_slice(&xs[done..done + 16]);
            m0_avx512_p16_chain16(p16.as_ptr(), out[done..].as_mut_ptr() as *mut u8, ts[done..].as_ptr(), 1, 1);
            done += 16;
        }
        let rem = n - done;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            px[..rem].copy_from_slice(&xs[done..n]);
            pt[..rem].copy_from_slice(&ts[done..n]);
            m0_avx512_p16_chain16(p16.as_ptr(), px.as_mut_ptr() as *mut u8, pt.as_ptr(), 1, 1);
            out[done..n].copy_from_slice(&px[..rem]);
        } else if rem > 0 {
            avx2_p16_batch(p16, &xs[done..], &ts[done..], &mut out[done..]);
        }
    }

    pub unsafe fn avx512_p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let n = xs.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            m0_avx512_p16_chain32(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, t_bases.as_ptr(), g32, steps);
            done = g32 * 32;
        }
        let g16 = (n - done) / 16;
        if g16 > 0 {
            m0_avx512_p16_chain16(p16.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, t_bases[done..].as_ptr(), g16, steps);
            done += g16 * 16;
        }
        let rem = n - done;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            px[..rem].copy_from_slice(&xs[done..n]);
            pt[..rem].copy_from_slice(&t_bases[done..n]);
            m0_avx512_p16_chain16(p16.as_ptr(), px.as_mut_ptr() as *mut u8, pt.as_ptr(), 1, steps);
            xs[done..n].copy_from_slice(&px[..rem]);
        } else if rem > 0 {
            avx2_p16_chain(p16, &mut xs[done..], &t_bases[done..], steps);
        }
    }

    pub unsafe fn avx512_p16_varlen32(p16: &[u8; 16], xs: &mut [[u8; 16]], ts: &[u64], steps: &[u32]) {
        debug_assert_eq!(xs.len() % 32, 0);
        let g32 = xs.len() / 32;
        if g32 > 0 {
            m0_avx512_p16_varlen32(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, ts.as_ptr(), steps.as_ptr(), g32);
        }
    }

    pub unsafe fn avx512_merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let n = ls.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            m0_avx512_merge_batch32(
                p16.as_ptr(),
                ls.as_ptr() as *const u8,
                rs.as_ptr() as *const u8,
                t0s.as_ptr(),
                out.as_mut_ptr() as *mut u8,
                g32,
            );
            done = g32 * 32;
        }
        let g16 = (n - done) / 16;
        if g16 > 0 {
            m0_avx512_merge_batch16(
                p16.as_ptr(),
                ls[done..].as_ptr() as *const u8,
                rs[done..].as_ptr() as *const u8,
                t0s[done..].as_ptr(),
                out[done..].as_mut_ptr() as *mut u8,
                g16,
            );
            done += g16 * 16;
        }
        let rem = n - done;
        if rem >= 9 {
            let mut pl = [[0u8; 16]; 16];
            let mut pr = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            pl[..rem].copy_from_slice(&ls[done..n]);
            pr[..rem].copy_from_slice(&rs[done..n]);
            pt[..rem].copy_from_slice(&t0s[done..n]);
            m0_avx512_merge_batch16(
                p16.as_ptr(),
                pl.as_ptr() as *const u8,
                pr.as_ptr() as *const u8,
                pt.as_ptr(),
                po.as_mut_ptr() as *mut u8,
                1,
            );
            out[done..n].copy_from_slice(&po[..rem]);
        } else if rem > 0 {
            avx2_merge_batch(p16, &ls[done..], &rs[done..], &t0s[done..], &mut out[done..]);
        }
    }

    pub unsafe fn avx512_prf32_batch(key: &[u8; 32], ts: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) {
        let n = ts.len();
        let g32 = n / 32;
        let mut done = 0usize;
        if g32 > 0 {
            m0_avx512_prf32_batch32(
                key.as_ptr(),
                ts.as_ptr(),
                out_lo.as_mut_ptr() as *mut u8,
                out_hi.as_mut_ptr() as *mut u8,
                g32,
            );
            done = g32 * 32;
        }
        if done < n {
            avx2_prf32_batch(key, &ts[done..], &mut out_lo[done..], &mut out_hi[done..]);
        }
    }

    pub unsafe fn avx2_p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
        let g = xs.len() / 8;
        let mut done = 0usize;
        if g > 0 {
            m0_avx2_p16_batch8(p16.as_ptr(), xs.as_ptr() as *const u8, ts.as_ptr(), out.as_mut_ptr() as *mut u8, g);
            done = g * 8;
        }
        let rem = xs.len() - done;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            px[..rem].copy_from_slice(&xs[done..]);
            pt[..rem].copy_from_slice(&ts[done..]);
            m0_avx2_p16_batch8(p16.as_ptr(), px.as_ptr() as *const u8, pt.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            out[done..].copy_from_slice(&po[..rem]);
        } else {
            for i in done..xs.len() {
                out[i] = m0_16_scalar(&xs[i], p16, ts[i]);
            }
        }
    }

    pub unsafe fn avx2_p16_chain(p16: &[u8; 16], xs: &mut [[u8; 16]], t_bases: &[u64], steps: usize) {
        if steps == 0 { return; }
        let g = xs.len() / 8;
        let mut done = 0usize;
        if g > 0 {
            m0_avx2_p16_chain8(p16.as_ptr(), xs.as_mut_ptr() as *mut u8, t_bases.as_ptr(), g, steps);
            done = g * 8;
        }
        let rem = xs.len() - done;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            px[..rem].copy_from_slice(&xs[done..]);
            pt[..rem].copy_from_slice(&t_bases[done..]);
            m0_avx2_p16_chain8(p16.as_ptr(), px.as_mut_ptr() as *mut u8, pt.as_ptr(), 1, steps);
            xs[done..].copy_from_slice(&px[..rem]);
        } else {
            for i in done..xs.len() {
                let mut x = xs[i];
                for s in 0..steps {
                    x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
                }
                xs[i] = x;
            }
        }
    }

    pub unsafe fn avx2_merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
        let g = ls.len() / 8;
        let mut done = 0usize;
        if g > 0 {
            m0_avx2_merge_batch8(
                p16.as_ptr(),
                ls.as_ptr() as *const u8,
                rs.as_ptr() as *const u8,
                t0s.as_ptr(),
                out.as_mut_ptr() as *mut u8,
                g,
            );
            done = g * 8;
        }
        let rem = ls.len() - done;
        if rem >= 4 {
            let mut pl = [[0u8; 16]; 8];
            let mut pr = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&ls[done..]);
            pr[..rem].copy_from_slice(&rs[done..]);
            pt[..rem].copy_from_slice(&t0s[done..]);
            m0_avx2_merge_batch8(
                p16.as_ptr(),
                pl.as_ptr() as *const u8,
                pr.as_ptr() as *const u8,
                pt.as_ptr(),
                po.as_mut_ptr() as *mut u8,
                1,
            );
            out[done..].copy_from_slice(&po[..rem]);
        } else {
            for i in done..ls.len() {
                out[i] = m0_merge_scalar(p16, &ls[i], &rs[i], t0s[i]);
            }
        }
    }

    pub unsafe fn avx2_prf32_batch(key: &[u8; 32], ts: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) {
        let g = ts.len() / 8;
        let mut done = 0usize;
        if g > 0 {
            m0_avx2_prf32_batch8(
                key.as_ptr(),
                ts.as_ptr(),
                out_lo.as_mut_ptr() as *mut u8,
                out_hi.as_mut_ptr() as *mut u8,
                g,
            );
            done = g * 8;
        }
        for i in done..ts.len() {
            let b32 = m0_32_scalar(key, ts[i]);
            out_lo[i].copy_from_slice(&b32[0..16]);
            out_hi[i].copy_from_slice(&b32[16..32]);
        }
    }
}

// ============================================================================
// AArch64 NEON backend (zero-spill lockstep 4-column rounds4 — Apple M6/M4 & AmpereOne)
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
    unsafe fn load_trans4_ptr(ptr: *const [u8; 16]) -> [uint32x4_t; 4] {
        let p = ptr as *const u8;
        let r0 = vreinterpretq_u32_u8(vld1q_u8(p));
        let r1 = vreinterpretq_u32_u8(vld1q_u8(p.add(16)));
        let r2 = vreinterpretq_u32_u8(vld1q_u8(p.add(32)));
        let r3 = vreinterpretq_u32_u8(vld1q_u8(p.add(48)));
        transpose4(r0, r1, r2, r3)
    }

    #[inline(always)]
    unsafe fn store_trans4_ptr(cols: [uint32x4_t; 4], ptr: *mut [u8; 16]) {
        let rows = transpose4(cols[0], cols[1], cols[2], cols[3]);
        let p = ptr as *mut u8;
        vst1q_u8(p, vreinterpretq_u8_u32(rows[0]));
        vst1q_u8(p.add(16), vreinterpretq_u8_u32(rows[1]));
        vst1q_u8(p.add(32), vreinterpretq_u8_u32(rows[2]));
        vst1q_u8(p.add(48), vreinterpretq_u8_u32(rows[3]));
    }

    #[inline(always)]
    unsafe fn load_t4_ptr(ptr: *const u64) -> (uint32x4_t, uint32x4_t) {
        let a = vreinterpretq_u32_u64(vld1q_u64(ptr));
        let b = vreinterpretq_u32_u64(vld1q_u64(ptr.add(2)));
        (vuzp1q_u32(a, b), vuzp2q_u32(a, b))
    }

    /// Zero-spill lockstep 4-column `m = 0` 7-round core (fills all 4 NEON pipes simultaneously!).
    #[inline(always)]
    unsafe fn rounds4(s: &mut [uint32x4_t; 16], tbl: uint8x16_t) {
        macro_rules! step4 {
            ($a0:expr,$b0:expr,$c0:expr,$d0:expr,
             $a1:expr,$b1:expr,$c1:expr,$d1:expr,
             $a2:expr,$b2:expr,$c2:expr,$d2:expr,
             $a3:expr,$b3:expr,$c3:expr,$d3:expr) => {
                s[$a0] = vaddq_u32(s[$a0], s[$b0]);
                s[$a1] = vaddq_u32(s[$a1], s[$b1]);
                s[$a2] = vaddq_u32(s[$a2], s[$b2]);
                s[$a3] = vaddq_u32(s[$a3], s[$b3]);
                s[$d0] = rot16(veorq_u32(s[$d0], s[$a0]));
                s[$d1] = rot16(veorq_u32(s[$d1], s[$a1]));
                s[$d2] = rot16(veorq_u32(s[$d2], s[$a2]));
                s[$d3] = rot16(veorq_u32(s[$d3], s[$a3]));
                s[$c0] = vaddq_u32(s[$c0], s[$d0]);
                s[$c1] = vaddq_u32(s[$c1], s[$d1]);
                s[$c2] = vaddq_u32(s[$c2], s[$d2]);
                s[$c3] = vaddq_u32(s[$c3], s[$d3]);
                s[$b0] = rot12(veorq_u32(s[$b0], s[$c0]));
                s[$b1] = rot12(veorq_u32(s[$b1], s[$c1]));
                s[$b2] = rot12(veorq_u32(s[$b2], s[$c2]));
                s[$b3] = rot12(veorq_u32(s[$b3], s[$c3]));
                s[$a0] = vaddq_u32(s[$a0], s[$b0]);
                s[$a1] = vaddq_u32(s[$a1], s[$b1]);
                s[$a2] = vaddq_u32(s[$a2], s[$b2]);
                s[$a3] = vaddq_u32(s[$a3], s[$b3]);
                s[$d0] = rot8(veorq_u32(s[$d0], s[$a0]), tbl);
                s[$d1] = rot8(veorq_u32(s[$d1], s[$a1]), tbl);
                s[$d2] = rot8(veorq_u32(s[$d2], s[$a2]), tbl);
                s[$d3] = rot8(veorq_u32(s[$d3], s[$a3]), tbl);
                s[$c0] = vaddq_u32(s[$c0], s[$d0]);
                s[$c1] = vaddq_u32(s[$c1], s[$d1]);
                s[$c2] = vaddq_u32(s[$c2], s[$d2]);
                s[$c3] = vaddq_u32(s[$c3], s[$d3]);
                s[$b0] = rot7(veorq_u32(s[$b0], s[$c0]));
                s[$b1] = rot7(veorq_u32(s[$b1], s[$c1]));
                s[$b2] = rot7(veorq_u32(s[$b2], s[$c2]));
                s[$b3] = rot7(veorq_u32(s[$b3], s[$c3]));
            };
        }
        for _ in 0..7 {
            step4!(0, 4, 8, 12,  1, 5, 9, 13,  2, 6, 10, 14,  3, 7, 11, 15);
            step4!(0, 5, 10, 15, 1, 6, 11, 12, 2, 7, 8, 13,   3, 4, 9, 14);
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
        while i + 4 <= n {
            let x0 = load_trans4_ptr(xs.as_ptr().add(i));
            let (t0l, t0h) = load_t4_ptr(ts.as_ptr().add(i));
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4_ptr(
                [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            i += 4;
        }
        let rem = n - i;
        if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans4_ptr(px.as_ptr());
            let (t0l, t0h) = load_t4_ptr(pt.as_ptr());
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4_ptr(
                [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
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
        while i + 4 <= n {
            let mut x0 = load_trans4_ptr(xs.as_ptr().add(i));
            let (mut t0l, t0h) = load_t4_ptr(t_bases.as_ptr().add(i));
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds4(&mut s0, tbl);
                x0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
                t0l = vaddq_u32(t0l, one);
            }
            store_trans4_ptr(x0, xs.as_mut_ptr().add(i));
            i += 4;
        }
        let rem = n - i;
        if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&t_bases[i..n]);
            let mut x0 = load_trans4_ptr(px.as_ptr());
            let (mut t0l, t0h) = load_t4_ptr(pt.as_ptr());
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds4(&mut s0, tbl);
                x0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
                t0l = vaddq_u32(t0l, one);
            }
            store_trans4_ptr(x0, px.as_mut_ptr());
            xs[i..n].copy_from_slice(&px[..rem]);
        } else if rem == 1 {
            let mut x = xs[i];
            for s in 0..steps {
                x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
            }
            xs[i] = x;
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
        while i + 4 <= n {
            let l0 = load_trans4_ptr(ls.as_ptr().add(i));
            let (t0l, t0h) = load_t4_ptr(t0s.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            let u0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
            let r0 = load_trans4_ptr(rs.as_ptr().add(i));
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t0l, one), t0h, zero, flg];
            rounds4(&mut q0, tbl);
            store_trans4_ptr(
                [veorq_u32(q0[0], q0[8]), veorq_u32(q0[1], q0[9]), veorq_u32(q0[2], q0[10]), veorq_u32(q0[3], q0[11])],
                out.as_mut_ptr().add(i),
            );
            i += 4;
        }
        let rem = n - i;
        if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut pr = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&ls[i..n]);
            pr[..rem].copy_from_slice(&rs[i..n]);
            pt[..rem].copy_from_slice(&t0s[i..n]);
            let l0 = load_trans4_ptr(pl.as_ptr());
            let (t0l, t0h) = load_t4_ptr(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            let u0 = [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])];
            let r0 = load_trans4_ptr(pr.as_ptr());
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], vorrq_u32(t0l, one), t0h, zero, flg];
            rounds4(&mut q0, tbl);
            store_trans4_ptr(
                [veorq_u32(q0[0], q0[8]), veorq_u32(q0[1], q0[9]), veorq_u32(q0[2], q0[10]), veorq_u32(q0[3], q0[11])],
                po.as_mut_ptr(),
            );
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
        while i + 4 <= n {
            let l0 = load_trans4_ptr(los.as_ptr().add(i));
            let h0 = load_trans4_ptr(his.as_ptr().add(i));
            let (t0l, t0h) = load_t4_ptr(ts.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4_ptr(
                [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            i += 4;
        }
        let rem = n - i;
        if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut ph = [[0u8; 16]; 4];
            let mut pt = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&los[i..n]);
            ph[..rem].copy_from_slice(&his[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let l0 = load_trans4_ptr(pl.as_ptr());
            let h0 = load_trans4_ptr(ph.as_ptr());
            let (t0l, t0h) = load_t4_ptr(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds4(&mut s0, tbl);
            store_trans4_ptr(
                [veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
            out[i..n].copy_from_slice(&po[..rem]);
        } else if rem == 1 {
            out[i] = m0_16_scalar(&los[i], &his[i], ts[i]);
        }
    }

    pub unsafe fn prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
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
        while c + 4 <= n_calls && 2 * (c + 4) <= out.len() {
            let t0 = t_start + c as u64;
            let l0 = [t0 as u32, (t0 + 1) as u32, (t0 + 2) as u32, (t0 + 3) as u32];
            let h0 = [(t0 >> 32) as u32, ((t0 + 1) >> 32) as u32, ((t0 + 2) >> 32) as u32, ((t0 + 3) >> 32) as u32];
            let mut s0 = [kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7], iv[0], iv[1], iv[2], iv[3], vld1q_u32(l0.as_ptr()), vld1q_u32(h0.as_ptr()), zero, flg];
            rounds4(&mut s0, tbl);
            let a_lo = transpose4(veorq_u32(s0[0], s0[8]), veorq_u32(s0[1], s0[9]), veorq_u32(s0[2], s0[10]), veorq_u32(s0[3], s0[11]));
            let a_hi = transpose4(veorq_u32(s0[4], s0[12]), veorq_u32(s0[5], s0[13]), veorq_u32(s0[6], s0[14]), veorq_u32(s0[7], s0[15]));
            for k in 0..4 {
                vst1q_u8(out[2 * (c + k)].as_mut_ptr(), vreinterpretq_u8_u32(a_lo[k]));
                vst1q_u8(out[2 * (c + k) + 1].as_mut_ptr(), vreinterpretq_u8_u32(a_hi[k]));
            }
            c += 4;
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
// x86-64 AVX-512 backend: ZERO-SPILL `rounds16` + PURE IN-REGISTER 16x4 TRANSPOSE!
// ============================================================================
#[cfg(target_arch = "x86_64")]
mod avx512 {
    use super::*;
    use core::arch::x86_64::*;

    // Strided 16-lane order produced directly by 2 unpacks (NO cross-lane permute needed!):
    //   lane k in 0..16 holds item `LANE_MAP[k]`:
    //   [0, 4, 8, 12,  1, 5, 9, 13,  2, 6, 10, 14,  3, 7, 11, 15]
    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn load_trans16_strided(ptr: *const [u8; 16]) -> [__m512i; 4] {
        let p = ptr as *const __m512i;
        let r0 = _mm512_loadu_si512(p);
        let r1 = _mm512_loadu_si512(p.add(1));
        let r2 = _mm512_loadu_si512(p.add(2));
        let r3 = _mm512_loadu_si512(p.add(3));
        let a0 = _mm512_unpacklo_epi32(r0, r1);
        let a1 = _mm512_unpackhi_epi32(r0, r1);
        let b0 = _mm512_unpacklo_epi32(r2, r3);
        let b1 = _mm512_unpackhi_epi32(r2, r3);
        [
            _mm512_unpacklo_epi64(a0, b0),
            _mm512_unpackhi_epi64(a0, b0),
            _mm512_unpacklo_epi64(a1, b1),
            _mm512_unpackhi_epi64(a1, b1),
        ]
    }

    /// Exact inverse of `load_trans16_strided` (also just 8 unpacks + 4 vector stores!).
    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn store_trans16_strided(cols: [__m512i; 4], ptr: *mut [u8; 16]) {
        // cols[w] = [x0.w, x4.w, x8.w, x12.w | x1.w, x5.w, x9.w, x13.w | ...]
        let a0 = _mm512_unpacklo_epi32(cols[0], cols[1]); // [x0.0, x0.1, x4.0, x4.1 | x1.0, x1.1, x5.0, x5.1 | ...]
        let a1 = _mm512_unpackhi_epi32(cols[0], cols[1]); // [x8.0, x8.1, x12.0, x12.1 | ...]
        let b0 = _mm512_unpacklo_epi32(cols[2], cols[3]); // [x0.2, x0.3, x4.2, x4.3 | ...]
        let b1 = _mm512_unpackhi_epi32(cols[2], cols[3]); // [x8.2, x8.3, x12.2, x12.3 | ...]
        let p = ptr as *mut __m512i;
        _mm512_storeu_si512(p, _mm512_unpacklo_epi64(a0, b0));        // [x0 | x1 | x2 | x3]
        _mm512_storeu_si512(p.add(1), _mm512_unpackhi_epi64(a0, b0)); // [x4 | x5 | x6 | x7]
        _mm512_storeu_si512(p.add(2), _mm512_unpacklo_epi64(a1, b1)); // [x8 | x9 | x10 | x11]
        _mm512_storeu_si512(p.add(3), _mm512_unpackhi_epi64(a1, b1)); // [x12 | x13 | x14 | x15]
    }

    /// Loads 16 `u64` counters directly into strided `(t_lo, t_hi)` using 2 loads + 2 `vpermt2d`!
    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn load_t16_strided(ptr: *const u64) -> (__m512i, __m512i) {
        // Items 0..7 are in t0 as 32-bit pairs (2*k, 2*k+1); items 8..15 are in t1 as (16+2*(k-8), 17+2*(k-8))!
        let t0 = _mm512_loadu_si512(ptr as *const __m512i);
        let t1 = _mm512_loadu_si512((ptr as *const __m512i).add(1));
        // Lane order: [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15]
        let idx_lo = _mm512_setr_epi32(
            0, 8, 16, 24,  2, 10, 18, 26,  4, 12, 20, 28,  6, 14, 22, 30,
        );
        let idx_hi = _mm512_setr_epi32(
            1, 9, 17, 25,  3, 11, 19, 27,  5, 13, 21, 29,  7, 15, 23, 31,
        );
        (
            _mm512_permutex2var_epi32(t0, idx_lo, t1),
            _mm512_permutex2var_epi32(t0, idx_hi, t1),
        )
    }

    /// Zero-spill lockstep 4-column `m = 0` 7-round AVX-512 core (fits in 16+4+4+2+3 = 29/32 `zmm`!).
    #[target_feature(enable = "avx512f,avx512vl")]
    #[inline]
    unsafe fn rounds16(s: &mut [__m512i; 16]) {
        macro_rules! step4 {
            ($a0:expr,$b0:expr,$c0:expr,$d0:expr,
             $a1:expr,$b1:expr,$c1:expr,$d1:expr,
             $a2:expr,$b2:expr,$c2:expr,$d2:expr,
             $a3:expr,$b3:expr,$c3:expr,$d3:expr) => {
                s[$a0] = _mm512_add_epi32(s[$a0], s[$b0]);
                s[$a1] = _mm512_add_epi32(s[$a1], s[$b1]);
                s[$a2] = _mm512_add_epi32(s[$a2], s[$b2]);
                s[$a3] = _mm512_add_epi32(s[$a3], s[$b3]);
                s[$d0] = _mm512_ror_epi32::<16>(_mm512_xor_si512(s[$d0], s[$a0]));
                s[$d1] = _mm512_ror_epi32::<16>(_mm512_xor_si512(s[$d1], s[$a1]));
                s[$d2] = _mm512_ror_epi32::<16>(_mm512_xor_si512(s[$d2], s[$a2]));
                s[$d3] = _mm512_ror_epi32::<16>(_mm512_xor_si512(s[$d3], s[$a3]));
                s[$c0] = _mm512_add_epi32(s[$c0], s[$d0]);
                s[$c1] = _mm512_add_epi32(s[$c1], s[$d1]);
                s[$c2] = _mm512_add_epi32(s[$c2], s[$d2]);
                s[$c3] = _mm512_add_epi32(s[$c3], s[$d3]);
                s[$b0] = _mm512_ror_epi32::<12>(_mm512_xor_si512(s[$b0], s[$c0]));
                s[$b1] = _mm512_ror_epi32::<12>(_mm512_xor_si512(s[$b1], s[$c1]));
                s[$b2] = _mm512_ror_epi32::<12>(_mm512_xor_si512(s[$b2], s[$c2]));
                s[$b3] = _mm512_ror_epi32::<12>(_mm512_xor_si512(s[$b3], s[$c3]));
                s[$a0] = _mm512_add_epi32(s[$a0], s[$b0]);
                s[$a1] = _mm512_add_epi32(s[$a1], s[$b1]);
                s[$a2] = _mm512_add_epi32(s[$a2], s[$b2]);
                s[$a3] = _mm512_add_epi32(s[$a3], s[$b3]);
                s[$d0] = _mm512_ror_epi32::<8>(_mm512_xor_si512(s[$d0], s[$a0]));
                s[$d1] = _mm512_ror_epi32::<8>(_mm512_xor_si512(s[$d1], s[$a1]));
                s[$d2] = _mm512_ror_epi32::<8>(_mm512_xor_si512(s[$d2], s[$a2]));
                s[$d3] = _mm512_ror_epi32::<8>(_mm512_xor_si512(s[$d3], s[$a3]));
                s[$c0] = _mm512_add_epi32(s[$c0], s[$d0]);
                s[$c1] = _mm512_add_epi32(s[$c1], s[$d1]);
                s[$c2] = _mm512_add_epi32(s[$c2], s[$d2]);
                s[$c3] = _mm512_add_epi32(s[$c3], s[$d3]);
                s[$b0] = _mm512_ror_epi32::<7>(_mm512_xor_si512(s[$b0], s[$c0]));
                s[$b1] = _mm512_ror_epi32::<7>(_mm512_xor_si512(s[$b1], s[$c1]));
                s[$b2] = _mm512_ror_epi32::<7>(_mm512_xor_si512(s[$b2], s[$c2]));
                s[$b3] = _mm512_ror_epi32::<7>(_mm512_xor_si512(s[$b3], s[$c3]));
            };
        }
        for _ in 0..7 {
            step4!(0, 4, 8, 12,  1, 5, 9, 13,  2, 6, 10, 14,  3, 7, 11, 15);
            step4!(0, 5, 10, 15, 1, 6, 11, 12, 2, 7, 8, 13,   3, 4, 9, 14);
        }
    }

    /// Dual 16-lane (32-lane!) interleaved AVX-512 core — saturates all 4 of Zen 5's 512-bit pipes
    /// (+37% faster KeyGen & Sign on 9700X / EPYC 9255 vs rounds16!).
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
            let x0 = load_trans16_strided(xs.as_ptr().add(i));
            let x1 = load_trans16_strided(xs.as_ptr().add(i + 16));
            let (t0l, t0h) = load_t16_strided(ts.as_ptr().add(i));
            let (t1l, t1h) = load_t16_strided(ts.as_ptr().add(i + 16));
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            store_trans16_strided(
                [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])],
                out.as_mut_ptr().add(i + 16),
            );
            i += 32;
        }
        while i + 16 <= n {
            let x0 = load_trans16_strided(xs.as_ptr().add(i));
            let (t0l, t0h) = load_t16_strided(ts.as_ptr().add(i));
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            i += 16;
        }
        let rem = n - i;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans16_strided(px.as_ptr());
            let (t0l, t0h) = load_t16_strided(pt.as_ptr());
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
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
            let mut x0 = load_trans16_strided(xs.as_ptr().add(i));
            let mut x1 = load_trans16_strided(xs.as_ptr().add(i + 16));
            let (mut t0l, t0h) = load_t16_strided(t_bases.as_ptr().add(i));
            let (mut t1l, t1h) = load_t16_strided(t_bases.as_ptr().add(i + 16));
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                let mut s1 = [x1[0], x1[1], x1[2], x1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
                rounds32(&mut s0, &mut s1);
                x0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
                x1 = [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])];
                t0l = _mm512_add_epi32(t0l, one);
                t1l = _mm512_add_epi32(t1l, one);
            }
            store_trans16_strided(x0, xs.as_mut_ptr().add(i));
            store_trans16_strided(x1, xs.as_mut_ptr().add(i + 16));
            i += 32;
        }
        while i + 16 <= n {
            let mut x0 = load_trans16_strided(xs.as_ptr().add(i));
            let (mut t0l, t0h) = load_t16_strided(t_bases.as_ptr().add(i));
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds16(&mut s0);
                x0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
                t0l = _mm512_add_epi32(t0l, one);
            }
            store_trans16_strided(x0, xs.as_mut_ptr().add(i));
            i += 16;
        }
        let rem = n - i;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pt = [0u64; 16];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&t_bases[i..n]);
            let mut x0 = load_trans16_strided(px.as_ptr());
            let (mut t0l, t0h) = load_t16_strided(pt.as_ptr());
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds16(&mut s0);
                x0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
                t0l = _mm512_add_epi32(t0l, one);
            }
            store_trans16_strided(x0, px.as_mut_ptr());
            xs[i..n].copy_from_slice(&px[..rem]);
        } else if rem > 0 {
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
            let l0 = load_trans16_strided(ls.as_ptr().add(i));
            let l1 = load_trans16_strided(ls.as_ptr().add(i + 16));
            let (t0l, t0h) = load_t16_strided(t0s.as_ptr().add(i));
            let (t1l, t1h) = load_t16_strided(t0s.as_ptr().add(i + 16));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let u1 = [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])];
            let r0 = load_trans16_strided(rs.as_ptr().add(i));
            let r1 = load_trans16_strided(rs.as_ptr().add(i + 16));
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            let mut q1 = [r1[0], r1[1], r1[2], r1[3], u1[0], u1[1], u1[2], u1[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t1l, one), t1h, zero, flg];
            rounds32(&mut q0, &mut q1);
            store_trans16_strided(
                [_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])],
                out.as_mut_ptr().add(i),
            );
            store_trans16_strided(
                [_mm512_xor_si512(q1[0], q1[8]), _mm512_xor_si512(q1[1], q1[9]), _mm512_xor_si512(q1[2], q1[10]), _mm512_xor_si512(q1[3], q1[11])],
                out.as_mut_ptr().add(i + 16),
            );
            i += 32;
        }
        while i + 16 <= n {
            let l0 = load_trans16_strided(ls.as_ptr().add(i));
            let (t0l, t0h) = load_t16_strided(t0s.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let r0 = load_trans16_strided(rs.as_ptr().add(i));
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            rounds16(&mut q0);
            store_trans16_strided(
                [_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])],
                out.as_mut_ptr().add(i),
            );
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
            let l0 = load_trans16_strided(pl.as_ptr());
            let (t0l, t0h) = load_t16_strided(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            let u0 = [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])];
            let r0 = load_trans16_strided(pr.as_ptr());
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm512_or_si512(t0l, one), t0h, zero, flg];
            rounds16(&mut q0);
            store_trans16_strided(
                [_mm512_xor_si512(q0[0], q0[8]), _mm512_xor_si512(q0[1], q0[9]), _mm512_xor_si512(q0[2], q0[10]), _mm512_xor_si512(q0[3], q0[11])],
                po.as_mut_ptr(),
            );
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
            let l0 = load_trans16_strided(los.as_ptr().add(i));
            let l1 = load_trans16_strided(los.as_ptr().add(i + 16));
            let h0 = load_trans16_strided(his.as_ptr().add(i));
            let h1 = load_trans16_strided(his.as_ptr().add(i + 16));
            let (t0l, t0h) = load_t16_strided(ts.as_ptr().add(i));
            let (t1l, t1h) = load_t16_strided(ts.as_ptr().add(i + 16));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            let mut s1 = [l1[0], l1[1], l1[2], l1[3], h1[0], h1[1], h1[2], h1[3], iv[0], iv[1], iv[2], iv[3], t1l, t1h, zero, flg];
            rounds32(&mut s0, &mut s1);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            store_trans16_strided(
                [_mm512_xor_si512(s1[0], s1[8]), _mm512_xor_si512(s1[1], s1[9]), _mm512_xor_si512(s1[2], s1[10]), _mm512_xor_si512(s1[3], s1[11])],
                out.as_mut_ptr().add(i + 16),
            );
            i += 32;
        }
        while i + 16 <= n {
            let l0 = load_trans16_strided(los.as_ptr().add(i));
            let h0 = load_trans16_strided(his.as_ptr().add(i));
            let (t0l, t0h) = load_t16_strided(ts.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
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
            let l0 = load_trans16_strided(pl.as_ptr());
            let h0 = load_trans16_strided(ph.as_ptr());
            let (t0l, t0h) = load_t16_strided(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds16(&mut s0);
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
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
            let mut ts = [0u64; 16];
            for k in 0..16 {
                ts[k] = t_start + (c + k) as u64;
            }
            let (tl, th) = load_t16_strided(ts.as_ptr());
            let mut s0 = [kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7], iv[0], iv[1], iv[2], iv[3], tl, th, zero, flg];
            rounds16(&mut s0);
            let mut lo16 = [[0u8; 16]; 16];
            let mut hi16 = [[0u8; 16]; 16];
            store_trans16_strided(
                [_mm512_xor_si512(s0[0], s0[8]), _mm512_xor_si512(s0[1], s0[9]), _mm512_xor_si512(s0[2], s0[10]), _mm512_xor_si512(s0[3], s0[11])],
                lo16.as_mut_ptr(),
            );
            store_trans16_strided(
                [_mm512_xor_si512(s0[4], s0[12]), _mm512_xor_si512(s0[5], s0[13]), _mm512_xor_si512(s0[6], s0[14]), _mm512_xor_si512(s0[7], s0[15])],
                hi16.as_mut_ptr(),
            );
            for k in 0..16 {
                out[2 * (c + k)] = lo16[k];
                out[2 * (c + k) + 1] = hi16[k];
            }
            c += 16;
        }
        if 2 * c < out.len() {
            avx2::prf32_contig(key, t_start + c as u64, &mut out[2 * c..]);
        }
    }
}

// ============================================================================
// x86-64 AVX2 backend: ZERO-SPILL `rounds8` + IN-REGISTER 8x4 TRANSPOSE!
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

    /// Strided 8-lane order produced directly by 2 unpacks: `[0, 2, 4, 6 | 1, 3, 5, 7]`!
    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn load_trans8_strided(ptr: *const [u8; 16]) -> [__m256i; 4] {
        let p = ptr as *const __m256i;
        let r0 = _mm256_loadu_si256(p);          // [x0 | x1]
        let r1 = _mm256_loadu_si256(p.add(1));   // [x2 | x3]
        let r2 = _mm256_loadu_si256(p.add(2));   // [x4 | x5]
        let r3 = _mm256_loadu_si256(p.add(3));   // [x6 | x7]
        let a0 = _mm256_unpacklo_epi32(r0, r1);
        let a1 = _mm256_unpackhi_epi32(r0, r1);
        let b0 = _mm256_unpacklo_epi32(r2, r3);
        let b1 = _mm256_unpackhi_epi32(r2, r3);
        [
            _mm256_unpacklo_epi64(a0, b0),
            _mm256_unpackhi_epi64(a0, b0),
            _mm256_unpacklo_epi64(a1, b1),
            _mm256_unpackhi_epi64(a1, b1),
        ]
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn store_trans8_strided(cols: [__m256i; 4], ptr: *mut [u8; 16]) {
        let a0 = _mm256_unpacklo_epi32(cols[0], cols[1]);
        let a1 = _mm256_unpackhi_epi32(cols[0], cols[1]);
        let b0 = _mm256_unpacklo_epi32(cols[2], cols[3]);
        let b1 = _mm256_unpackhi_epi32(cols[2], cols[3]);
        let p = ptr as *mut __m256i;
        _mm256_storeu_si256(p, _mm256_unpacklo_epi64(a0, b0));
        _mm256_storeu_si256(p.add(1), _mm256_unpackhi_epi64(a0, b0));
        _mm256_storeu_si256(p.add(2), _mm256_unpacklo_epi64(a1, b1));
        _mm256_storeu_si256(p.add(3), _mm256_unpackhi_epi64(a1, b1));
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn load_t8_strided(ptr: *const u64) -> (__m256i, __m256i) {
        // Order: [0, 2, 4, 6, 1, 3, 5, 7]
        let t0 = *ptr.add(0);
        let t1 = *ptr.add(1);
        let t2 = *ptr.add(2);
        let t3 = *ptr.add(3);
        let t4 = *ptr.add(4);
        let t5 = *ptr.add(5);
        let t6 = *ptr.add(6);
        let t7 = *ptr.add(7);
        let lo = _mm256_setr_epi32(
            t0 as i32, t2 as i32, t4 as i32, t6 as i32,
            t1 as i32, t3 as i32, t5 as i32, t7 as i32,
        );
        let hi = _mm256_setr_epi32(
            (t0 >> 32) as i32, (t2 >> 32) as i32, (t4 >> 32) as i32, (t6 >> 32) as i32,
            (t1 >> 32) as i32, (t3 >> 32) as i32, (t5 >> 32) as i32, (t7 >> 32) as i32,
        );
        (lo, hi)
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
            let x0 = load_trans8_strided(xs.as_ptr().add(i));
            let (t0l, t0h) = load_t8_strided(ts.as_ptr().add(i));
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8_strided(
                [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
            i += 8;
        }
        let rem = n - i;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&ts[i..n]);
            let x0 = load_trans8_strided(px.as_ptr());
            let (t0l, t0h) = load_t8_strided(pt.as_ptr());
            let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8_strided(
                [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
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
            let mut x0 = load_trans8_strided(xs.as_ptr().add(i));
            let (mut t0l, t0h) = load_t8_strided(t_bases.as_ptr().add(i));
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds8(&mut s0);
                x0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
                t0l = _mm256_add_epi32(t0l, one);
            }
            store_trans8_strided(x0, xs.as_mut_ptr().add(i));
            i += 8;
        }
        let rem = n - i;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 8];
            let mut pt = [0u64; 8];
            px[..rem].copy_from_slice(&xs[i..n]);
            pt[..rem].copy_from_slice(&t_bases[i..n]);
            let mut x0 = load_trans8_strided(px.as_ptr());
            let (mut t0l, t0h) = load_t8_strided(pt.as_ptr());
            for _ in 0..steps {
                let mut s0 = [x0[0], x0[1], x0[2], x0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
                rounds8(&mut s0);
                x0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
                t0l = _mm256_add_epi32(t0l, one);
            }
            store_trans8_strided(x0, px.as_mut_ptr());
            xs[i..n].copy_from_slice(&px[..rem]);
        } else {
            while i < n {
                let mut x = xs[i];
                for s in 0..steps {
                    x = m0_16_scalar(&x, p16, t_bases[i] + s as u64);
                }
                xs[i] = x;
                i += 1;
            }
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
            let l0 = load_trans8_strided(ls.as_ptr().add(i));
            let (t0l, t0h) = load_t8_strided(t0s.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            let u0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
            let r0 = load_trans8_strided(rs.as_ptr().add(i));
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm256_or_si256(t0l, one), t0h, zero, flg];
            rounds8(&mut q0);
            store_trans8_strided(
                [_mm256_xor_si256(q0[0], q0[8]), _mm256_xor_si256(q0[1], q0[9]), _mm256_xor_si256(q0[2], q0[10]), _mm256_xor_si256(q0[3], q0[11])],
                out.as_mut_ptr().add(i),
            );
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
            let l0 = load_trans8_strided(pl.as_ptr());
            let (t0l, t0h) = load_t8_strided(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], p[0], p[1], p[2], p[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            let u0 = [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])];
            let r0 = load_trans8_strided(pr.as_ptr());
            let mut q0 = [r0[0], r0[1], r0[2], r0[3], u0[0], u0[1], u0[2], u0[3], iv[0], iv[1], iv[2], iv[3], _mm256_or_si256(t0l, one), t0h, zero, flg];
            rounds8(&mut q0);
            store_trans8_strided(
                [_mm256_xor_si256(q0[0], q0[8]), _mm256_xor_si256(q0[1], q0[9]), _mm256_xor_si256(q0[2], q0[10]), _mm256_xor_si256(q0[3], q0[11])],
                po.as_mut_ptr(),
            );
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
            let l0 = load_trans8_strided(los.as_ptr().add(i));
            let h0 = load_trans8_strided(his.as_ptr().add(i));
            let (t0l, t0h) = load_t8_strided(ts.as_ptr().add(i));
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8_strided(
                [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])],
                out.as_mut_ptr().add(i),
            );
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
            let l0 = load_trans8_strided(pl.as_ptr());
            let h0 = load_trans8_strided(ph.as_ptr());
            let (t0l, t0h) = load_t8_strided(pt.as_ptr());
            let mut s0 = [l0[0], l0[1], l0[2], l0[3], h0[0], h0[1], h0[2], h0[3], iv[0], iv[1], iv[2], iv[3], t0l, t0h, zero, flg];
            rounds8(&mut s0);
            store_trans8_strided(
                [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])],
                po.as_mut_ptr(),
            );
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
            let mut ts = [0u64; 8];
            for k in 0..8 {
                ts[k] = t_start + (c + k) as u64;
            }
            let (tl, th) = load_t8_strided(ts.as_ptr());
            let mut s0 = [kv[0], kv[1], kv[2], kv[3], kv[4], kv[5], kv[6], kv[7], iv[0], iv[1], iv[2], iv[3], tl, th, zero, flg];
            rounds8(&mut s0);
            let mut lo8 = [[0u8; 16]; 8];
            let mut hi8 = [[0u8; 16]; 8];
            store_trans8_strided(
                [_mm256_xor_si256(s0[0], s0[8]), _mm256_xor_si256(s0[1], s0[9]), _mm256_xor_si256(s0[2], s0[10]), _mm256_xor_si256(s0[3], s0[11])],
                lo8.as_mut_ptr(),
            );
            store_trans8_strided(
                [_mm256_xor_si256(s0[4], s0[12]), _mm256_xor_si256(s0[5], s0[13]), _mm256_xor_si256(s0[6], s0[14]), _mm256_xor_si256(s0[7], s0[15])],
                hi8.as_mut_ptr(),
            );
            for k in 0..8 {
                out[2 * (c + k)] = lo8[k];
                out[2 * (c + k) + 1] = hi8[k];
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
pub fn preferred_chain_width() -> usize {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if sme2::available() {
            return 16;
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        return 4;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") {
            return 16;
        }
        return 8;
    }
    #[allow(unreachable_code)]
    4
}

#[inline]
pub fn m0_p16_batch(p16: &[u8; 16], xs: &[[u8; 16]], ts: &[u64], out: &mut [[u8; 16]]) {
    debug_assert_eq!(xs.len(), ts.len());
    debug_assert_eq!(xs.len(), out.len());
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if xs.len() >= 16 && sme2::available() && unsafe { sme2::p16_batch(p16, xs, ts, out) } {
            return;
        }
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        unsafe { neon_asm::p16_batch(p16, xs, ts, out) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::p16_batch(p16, xs, ts, out) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { x86_asm::avx512_p16_batch(p16, xs, ts, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { x86_asm::avx2_p16_batch(p16, xs, ts, out) };
            return;
        }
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
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if xs.len() >= 10 && sme2::available() && unsafe { sme2::p16_chain(p16, xs, t_bases, steps) } {
            return;
        }
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        unsafe { neon_asm::p16_chain(p16, xs, t_bases, steps) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::p16_chain(p16, xs, t_bases, steps) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { x86_asm::avx512_p16_chain(p16, xs, t_bases, steps) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { x86_asm::avx2_p16_chain(p16, xs, t_bases, steps) };
            return;
        }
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

/// Execute a list of exact-work `(start_lane, count_mult16, steps)` chain plans inside ONE session!
/// On Apple M4/M6 SME2, enters `smstart sm` ONCE for all plans (zero wasted steps, zero `sel` overhead!).
#[inline]
pub fn m0_verify_chains_session(
    p16: &[u8; 16],
    xs: &mut [[u8; 16]],
    ts: &[u64],
    plans: &[[u64; 3]],
) {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if !plans.is_empty() && sme2::available() && unsafe { sme2::verify_chains_session(p16, xs, ts, plans) } {
            return;
        }
    }
    for &[start, count, steps] in plans {
        let s = start as usize;
        let c = count as usize;
        m0_p16_chain(p16, &mut xs[s..s + c], &ts[s..s + c], steps as usize);
    }
}

/// Predicated 32-lane varlen WOTS+/FORS chain engine!
/// `xs`, `ts`, `steps` MUST have length `n` that is a multiple of 32 (pad inactive lanes with `steps = 0`).
/// Returns `true` if handled in hardware 32-lane predicated ASM (Apple M4/M6 SME2 or x86-64 AVX-512).
#[inline]
pub fn m0_p16_varlen32(p16: &[u8; 16], xs: &mut [[u8; 16]], ts: &[u64], steps: &[u32]) -> bool {
    debug_assert_eq!(xs.len(), ts.len());
    debug_assert_eq!(xs.len(), steps.len());
    debug_assert_eq!(xs.len() % 32, 0);
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if sme2::available() && unsafe { sme2::p16_varlen32(p16, xs, ts, steps) } {
            return true;
        }
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { x86_asm::avx512_p16_varlen32(p16, xs, ts, steps) };
            return true;
        }
    }
    false
}

#[inline]
pub fn m0_merge_batch(p16: &[u8; 16], ls: &[[u8; 16]], rs: &[[u8; 16]], t0s: &[u64], out: &mut [[u8; 16]]) {
    debug_assert_eq!(ls.len(), rs.len());
    debug_assert_eq!(ls.len(), t0s.len());
    debug_assert_eq!(ls.len(), out.len());
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if ls.len() >= 16 && sme2::available() && unsafe { sme2::merge_batch(p16, ls, rs, t0s, out) } {
            return;
        }
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        unsafe { neon_asm::merge_batch(p16, ls, rs, t0s, out) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    {
        unsafe { neon::merge_batch(p16, ls, rs, t0s, out) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { x86_asm::avx512_merge_batch(p16, ls, rs, t0s, out) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { x86_asm::avx2_merge_batch(p16, ls, rs, t0s, out) };
            return;
        }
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

/// Run an entire sequence of fused binary merge waves on `nodes`.
/// On Apple M4/M6 SME2, executes ALL waves inside ONE single `smstart sm` ... `smstop sm` session!
#[inline]
pub fn m0_verify_waves(
    p16: &[u8; 16],
    nodes: &mut [[u8; 16]],
    ops: &[[u16; 4]],
    t0s: &[u64],
    wave_lens: &[u64],
) {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if sme2::available() && unsafe { sme2::verify_waves(p16, nodes, ops, t0s, wave_lens) } {
            return;
        }
    }
    let mut ls = [[0u8; 16]; 96];
    let mut rs = [[0u8; 16]; 96];
    let mut out = [[0u8; 16]; 96];
    let mut off = 0usize;
    for &wlen_u64 in wave_lens {
        let wlen = wlen_u64 as usize;
        if wlen == 0 { continue; }
        let mut pos = 0usize;
        while pos < wlen {
            let cnt = (wlen - pos).min(96);
            for k in 0..cnt {
                let op = ops[off + pos + k];
                ls[k] = nodes[op[0] as usize];
                rs[k] = nodes[op[1] as usize];
            }
            m0_merge_batch(p16, &ls[..cnt], &rs[..cnt], &t0s[off + pos..off + pos + cnt], &mut out[..cnt]);
            for k in 0..cnt {
                nodes[ops[off + pos + k][2] as usize] = out[k];
            }
            pos += cnt;
        }
        off += wlen;
    }
}

/// General `ts[]` 32-byte PRF batch (for 32-leaf strided `0x8 WOTS_PRF` and `0x4 FORS_PRF`).
#[inline]
pub fn m0_prf32_batch(key: &[u8; 32], ts: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) {
    debug_assert_eq!(ts.len(), out_lo.len());
    debug_assert_eq!(ts.len(), out_hi.len());
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if ts.len() >= 32 && sme2::available() && unsafe { sme2::prf32_batch(key, ts, out_lo, out_hi) } {
            return;
        }
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        unsafe { neon_asm::prf32_batch(key, ts, out_lo, out_hi) };
        return;
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
            unsafe { x86_asm::avx512_prf32_batch(key, ts, out_lo, out_hi) };
            return;
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe { x86_asm::avx2_prf32_batch(key, ts, out_lo, out_hi) };
            return;
        }
    }
    for i in 0..ts.len() {
        let b32 = m0_32_scalar(key, ts[i]);
        out_lo[i].copy_from_slice(&b32[0..16]);
        out_hi[i].copy_from_slice(&b32[16..32]);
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

#[inline]
pub fn m0_prf32_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
    let n_calls = (out.len() + 1) / 2;
    if n_calls >= 32 {
        let mut ts = [0u64; 512];
        let mut lo = [[0u8; 16]; 512];
        let mut hi = [[0u8; 16]; 512];
        let mut done = 0usize;
        while done < n_calls {
            let cnt = (n_calls - done).min(512);
            for k in 0..cnt {
                ts[k] = t_start + (done + k) as u64;
            }
            m0_prf32_batch(key, &ts[..cnt], &mut lo[..cnt], &mut hi[..cnt]);
            for k in 0..cnt {
                let idx = 2 * (done + k);
                out[idx] = lo[k];
                if idx + 1 < out.len() {
                    out[idx + 1] = hi[k];
                }
            }
            done += cnt;
        }
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if out.len() >= 64 && sme2::available() && unsafe { sme2::prf32_contig(key, t_start, out) } {
            return;
        }
    }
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

#[inline]
pub fn m0_prf64_contig(key: &[u8; 32], t_start: u64, out: &mut [[u8; 16]]) {
    let mut reader = blake3_servil_core::convenience::hash_xof(blake3_servil_core::Mode::Keyed(key), &[]);
    reader.set_position(t_start << 6);
    let bytes = unsafe { core::slice::from_raw_parts_mut(out.as_mut_ptr() as *mut u8, out.len() * 16) };
    reader.fill(bytes);
}

#[inline]
pub fn b3_xof(key: &[u8; 32], msg: &[u8], t: u64, out: &mut [u8]) {
    let mut r = blake3_servil_core::convenience::hash_xof(blake3_servil_core::Mode::Keyed(key), msg);
    r.set_position(t << 6);
    r.fill(out);
}
