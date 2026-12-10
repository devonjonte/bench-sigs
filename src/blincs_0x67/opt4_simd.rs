//! Near-optimal Option-4 BLINCS-0x67 fixed-key t=0 BLAKE3 SIMD dispatch
//! (literal unmodified blake3::keyed_hash, block_len in {8, 24, 40}, flags = 27).
//!
//! Backends:
//!   - Linux x86-64 AVX-512F/VL: 16-lane zero-spill zmm0..zmm31 (opt4_avx512_x86_64.S)
//!   - Linux x86-64 AVX2:        8-lane ymm0..ymm15 + vpshufb  (opt4_avx2_x86_64.S)
//!   - macOS Apple M4/M6 SME2:   16-lane zero-spill z0..z31 + single-smstart verify_session (opt4_sme2_aarch64.S)
//!   - Linux AArch64 NEON:       4-lane zero-spill v0..v31 + shl/sri rename (opt4_neon_aarch64.S)
//!   - Exact scalar reference (verified bit-identical to blake3_servil_core Mode::Keyed)

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, unsafe_op_in_unsafe_fn)]

pub const IV: [u32; 4] = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A];
pub const FLAGS_KEYED_SINGLE: u32 = 27; // CHUNK_START(1) | CHUNK_END(2) | ROOT(8) | KEYED_HASH(16)
const PERM: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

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
fn read_key_words(k: &[u8; 32]) -> [u32; 8] {
    let mut w = [0u32; 8];
    for i in 0..8 {
        w[i] = u32::from_le_bytes([k[4 * i], k[4 * i + 1], k[4 * i + 2], k[4 * i + 3]]);
    }
    w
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
fn g_scalar(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(mx);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(my);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

#[inline(always)]
pub fn compress_keyed_single_words(key: &[u8; 32], mut m: [u32; 16], blen: u32) -> [u32; 16] {
    let kw = read_key_words(key);
    let mut s = [
        kw[0], kw[1], kw[2], kw[3], kw[4], kw[5], kw[6], kw[7],
        IV[0], IV[1], IV[2], IV[3], 0, 0, blen, FLAGS_KEYED_SINGLE,
    ];
    for r in 0..7 {
        g_scalar(&mut s, 0, 4, 8, 12, m[0], m[1]);
        g_scalar(&mut s, 1, 5, 9, 13, m[2], m[3]);
        g_scalar(&mut s, 2, 6, 10, 14, m[4], m[5]);
        g_scalar(&mut s, 3, 7, 11, 15, m[6], m[7]);
        g_scalar(&mut s, 0, 5, 10, 15, m[8], m[9]);
        g_scalar(&mut s, 1, 6, 11, 12, m[10], m[11]);
        g_scalar(&mut s, 2, 7, 8, 13, m[12], m[13]);
        g_scalar(&mut s, 3, 4, 9, 14, m[14], m[15]);
        if r < 6 {
            let mut next = [0u32; 16];
            for i in 0..16 {
                next[i] = m[PERM[i]];
            }
            m = next;
        }
    }
    s
}

/// Exact single-block (<= 64 B) literal blake3::keyed_hash (32 B output).
#[inline(always)]
pub fn b3_keyed_le64(key: &[u8; 32], msg: &[u8]) -> [u8; 32] {
    debug_assert!(msg.len() <= 64);
    let mut buf = [0u8; 64];
    buf[..msg.len()].copy_from_slice(msg);
    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes([buf[4 * i], buf[4 * i + 1], buf[4 * i + 2], buf[4 * i + 3]]);
    }
    let s = compress_keyed_single_words(key, m, msg.len() as u32);
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&(s[i] ^ s[i + 8]).to_le_bytes());
    }
    out
}

/// General arbitrary-length literal blake3::keyed_hash (uses blake3-servil-core for > 64 B,
/// fast single-block compress for <= 64 B).
#[inline]
pub fn b3_keyed_any(key: &[u8; 32], msg: &[u8]) -> [u8; 32] {
    if msg.len() <= 64 {
        return b3_keyed_le64(key, msg);
    }
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| blake3_servil_core::initialize());
    *blake3_servil_core::convenience::hash_with(blake3_servil_core::Mode::Keyed(key), msg)
        .as_bytes()
}

/// Zero-copy streaming literal blake3::keyed_hash(key, a || b) (used for R = Pi_32(sk_prf, opt_rand || M)).
#[inline]
pub fn b3_keyed_two(key: &[u8; 32], a: &[u8], b: &[u8]) -> [u8; 32] {
    let total = a.len() + b.len();
    if total <= 64 {
        let mut buf = [0u8; 64];
        buf[..a.len()].copy_from_slice(a);
        buf[a.len()..total].copy_from_slice(b);
        return b3_keyed_le64(key, &buf[..total]);
    }
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| blake3_servil_core::initialize());
    let mut h = blake3_servil_core::convenience::Hasher::new(
        blake3_servil_core::Mode::Keyed(key),
        Some(total as u64),
    );
    h.update(a);
    h.update(b);
    *h.finalize().as_bytes()
}

#[inline(always)]
pub fn prf8_scalar(key: &[u8; 32], addr: u64) -> ([u8; 16], [u8; 16]) {
    let mut m = [0u32; 16];
    m[0] = addr as u32;
    m[1] = (addr >> 32) as u32;
    let s = compress_keyed_single_words(key, m, 8);
    (
        write_u32x4([s[0] ^ s[8], s[1] ^ s[9], s[2] ^ s[10], s[3] ^ s[11]]),
        write_u32x4([s[4] ^ s[12], s[5] ^ s[13], s[6] ^ s[14], s[7] ^ s[15]]),
    )
}

#[inline(always)]
pub fn c1_scalar(key: &[u8; 32], x: &[u8; 16], addr: u64) -> [u8; 16] {
    let xw = read_u32x4(x);
    let mut m = [0u32; 16];
    m[0] = xw[0];
    m[1] = xw[1];
    m[2] = xw[2];
    m[3] = xw[3];
    m[4] = addr as u32;
    m[5] = (addr >> 32) as u32;
    let s = compress_keyed_single_words(key, m, 24);
    write_u32x4([s[0] ^ s[8], s[1] ^ s[9], s[2] ^ s[10], s[3] ^ s[11]])
}

#[inline(always)]
pub fn c1_chain_scalar(key: &[u8; 32], x: &[u8; 16], addr_base: u64, steps: usize) -> [u8; 16] {
    let mut cur = *x;
    for s in 0..steps {
        cur = c1_scalar(key, &cur, addr_base.wrapping_add(s as u64));
    }
    cur
}

#[inline(always)]
pub fn c2_scalar(key: &[u8; 32], l: &[u8; 16], r: &[u8; 16], addr: u64) -> [u8; 16] {
    let lw = read_u32x4(l);
    let rw = read_u32x4(r);
    let mut m = [0u32; 16];
    m[0] = lw[0];
    m[1] = lw[1];
    m[2] = lw[2];
    m[3] = lw[3];
    m[4] = rw[0];
    m[5] = rw[1];
    m[6] = rw[2];
    m[7] = rw[3];
    m[8] = addr as u32;
    m[9] = (addr >> 32) as u32;
    let s = compress_keyed_single_words(key, m, 40);
    write_u32x4([s[0] ^ s[8], s[1] ^ s[9], s[2] ^ s[10], s[3] ^ s[11]])
}

#[inline(always)]
pub fn c2_root32_scalar(key: &[u8; 32], l: &[u8; 16], r: &[u8; 16], addr: u64) -> [u8; 32] {
    let lw = read_u32x4(l);
    let rw = read_u32x4(r);
    let mut m = [0u32; 16];
    m[0] = lw[0];
    m[1] = lw[1];
    m[2] = lw[2];
    m[3] = lw[3];
    m[4] = rw[0];
    m[5] = rw[1];
    m[6] = rw[2];
    m[7] = rw[3];
    m[8] = addr as u32;
    m[9] = (addr >> 32) as u32;
    let s = compress_keyed_single_words(key, m, 40);
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&(s[i] ^ s[i + 8]).to_le_bytes());
    }
    out
}

// ============================================================================
// Platform FFI Backends
// ============================================================================

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
mod x86 {
    use std::sync::atomic::{AtomicU8, Ordering};

    unsafe extern "C" {
        pub fn opt4_avx512_prf8_16(key: *const u8, addrs: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups16: usize);
        pub fn opt4_avx512_c1_batch16(key: *const u8, xs: *const u8, addrs: *const u64, out: *mut u8, groups16: usize);
        pub fn opt4_avx512_c1_chain16(key: *const u8, xs: *mut u8, addrs: *const u64, groups16: usize, steps: usize);
        pub fn opt4_avx512_c1_chain16_x2(key: *const u8, xs: *mut u8, addrs: *const u64, pairs32: usize, steps: usize);
        pub fn opt4_avx512_c2_batch16(key: *const u8, ls: *const u8, rs: *const u8, addrs: *const u64, out: *mut u8, groups16: usize);

        pub fn opt4_avx2_prf8_8(key: *const u8, addrs: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups8: usize);
        pub fn opt4_avx2_c1_batch8(key: *const u8, xs: *const u8, addrs: *const u64, out: *mut u8, groups8: usize);
        pub fn opt4_avx2_c1_chain8(key: *const u8, xs: *mut u8, addrs: *const u64, groups8: usize, steps: usize);
        pub fn opt4_avx2_c1_chain8_x2(key: *const u8, xs: *mut u8, addrs: *const u64, pairs16: usize, steps: usize);
        pub fn opt4_avx2_c2_batch8(key: *const u8, ls: *const u8, rs: *const u8, addrs: *const u64, out: *mut u8, groups8: usize);
    }

    static FEAT: AtomicU8 = AtomicU8::new(0); // 1=scalar, 2=avx2, 3=avx512

    #[inline]
    pub fn level() -> u8 {
        let v = FEAT.load(Ordering::Relaxed);
        if v != 0 {
            return v;
        }
        let l = if std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("avx512vl")
            && std::arch::is_x86_feature_detected!("avx512bw")
        {
            3
        } else if std::arch::is_x86_feature_detected!("avx2") {
            2
        } else {
            1
        };
        FEAT.store(l, Ordering::Relaxed);
        l
    }
}

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
pub mod sme2 {
    use std::sync::atomic::{AtomicU8, Ordering};

    #[repr(C)]
    pub struct VerifySessionArgs {
        pub c1_xs: *mut u8,
        pub c1_addrs: *const u64,
        pub c1_steps_per_grp: *const u64,
        pub n_c1_grps: usize,
        pub c2_nodes: *mut u8,
        pub c2_ops: *const [u16; 4],
        pub c2_addrs: *const u64,
        pub c2_wave_lens: *const u64,
        pub n_c2_waves: usize,
        pub c1_dst_idx: *const u16,
        pub n_c1_lanes: usize,
    }

    unsafe extern "C" {
        fn sysctlbyname(
            name: *const core::ffi::c_char,
            oldp: *mut core::ffi::c_void,
            oldlenp: *mut usize,
            newp: *const core::ffi::c_void,
            newlen: usize,
        ) -> i32;
        pub fn opt4_sme2_prf8_16(key: *const u8, addrs: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups16: usize) -> u64;
        pub fn opt4_sme2_c1_batch16(key: *const u8, xs: *const u8, addrs: *const u64, out: *mut u8, groups16: usize) -> u64;
        pub fn opt4_sme2_c1_chain16(key: *const u8, xs: *mut u8, addrs: *const u64, groups16: usize, steps: usize) -> u64;
        pub fn opt4_sme2_c2_batch16(key: *const u8, ls: *const u8, rs: *const u8, addrs: *const u64, out: *mut u8, groups16: usize) -> u64;
        pub fn opt4_sme2_verify_session(key: *const u8, args: *const VerifySessionArgs) -> u64;
    }

    static HAS_SME2: AtomicU8 = AtomicU8::new(0);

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
            ) == 0
                && val == 1
        };
        HAS_SME2.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
        ok
    }
}

#[cfg(target_arch = "aarch64")]
mod neon_asm {
    unsafe extern "C" {
        pub fn opt4_neon_prf8_4(key: *const u8, addrs: *const u64, out_lo: *mut u8, out_hi: *mut u8, groups4: usize);
        pub fn opt4_neon_c1_batch4(key: *const u8, xs: *const u8, addrs: *const u64, out: *mut u8, groups4: usize);
        pub fn opt4_neon_c1_chain4(key: *const u8, xs: *mut u8, addrs: *const u64, groups4: usize, steps: usize);
        pub fn opt4_neon_c1_chain4_x2(key: *const u8, xs: *mut u8, addrs: *const u64, pairs8: usize, steps: usize);
        pub fn opt4_neon_c2_batch4(key: *const u8, ls: *const u8, rs: *const u8, addrs: *const u64, out: *mut u8, groups4: usize);
    }
}

/// Optimal SIMD wave width for Verify (16 on AVX-512, 8 on AVX2, 16 on Apple M4/M6 4-wide NEON, 4 on Linux NEON).
#[inline]
pub fn verify_wave_width() -> usize {
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        return match x86::level() {
            3 => 16,
            2 => 8,
            _ => 1,
        };
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        // Pure 4-wide NEON on Apple Silicon: batching 16 ops lets M4/M6's 600-entry ROB overlap 4x4 groups!
        return 16;
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        return 4;
    }
    #[allow(unreachable_code)]
    1
}

/// Optimal SIMD wave width for the active CPU (16 on AVX-512/SME2, 8 on AVX2, 4 on AArch64 NEON).
#[allow(dead_code)]
#[inline]
pub fn simd_width() -> usize {
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        return match x86::level() {
            3 => 16,
            2 => 8,
            _ => 1,
        };
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        return if sme2::available() { 16 } else { 4 };
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        return 4;
    }
    #[allow(unreachable_code)]
    1
}

/// Batch 8 B PRF (0x4/0x8): outputs 32 B split into out_lo[i] (bytes 0..16) and out_hi[i] (bytes 16..32).
pub fn prf8_batch(key: &[u8; 32], addrs: &[u64], out_lo: &mut [[u8; 16]], out_hi: &mut [[u8; 16]]) {
    let n = addrs.len();
    debug_assert_eq!(out_lo.len(), n);
    debug_assert_eq!(out_hi.len(), n);
    let mut done = 0usize;

    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let lvl = x86::level();
        if lvl == 3 {
            let g16 = n / 16;
            if g16 > 0 {
                unsafe {
                    x86::opt4_avx512_prf8_16(key.as_ptr(), addrs.as_ptr(), out_lo.as_mut_ptr() as *mut u8, out_hi.as_mut_ptr() as *mut u8, g16);
                }
                done = g16 * 16;
            }
            let rem = n - done;
            if rem >= 9 {
                let mut pa = [0u64; 16];
                let mut plo = [[0u8; 16]; 16];
                let mut phi = [[0u8; 16]; 16];
                pa[..rem].copy_from_slice(&addrs[done..]);
                unsafe {
                    x86::opt4_avx512_prf8_16(key.as_ptr(), pa.as_ptr(), plo.as_mut_ptr() as *mut u8, phi.as_mut_ptr() as *mut u8, 1);
                }
                out_lo[done..].copy_from_slice(&plo[..rem]);
                out_hi[done..].copy_from_slice(&phi[..rem]);
                return;
            }
        }
        if lvl >= 2 && n - done >= 8 {
            let g8 = (n - done) / 8;
            unsafe {
                x86::opt4_avx2_prf8_8(key.as_ptr(), addrs[done..].as_ptr(), out_lo[done..].as_mut_ptr() as *mut u8, out_hi[done..].as_mut_ptr() as *mut u8, g8);
            }
            done += g8 * 8;
        }
        let rem = n - done;
        if lvl >= 2 && rem >= 3 {
            let mut pa = [0u64; 8];
            let mut plo = [[0u8; 16]; 8];
            let mut phi = [[0u8; 16]; 8];
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                x86::opt4_avx2_prf8_8(key.as_ptr(), pa.as_ptr(), plo.as_mut_ptr() as *mut u8, phi.as_mut_ptr() as *mut u8, 1);
            }
            out_lo[done..].copy_from_slice(&plo[..rem]);
            out_hi[done..].copy_from_slice(&phi[..rem]);
            return;
        }
    }

    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if sme2::available() {
        let g16 = n / 16;
        if g16 > 0 {
            if unsafe {
                sme2::opt4_sme2_prf8_16(key.as_ptr(), addrs.as_ptr(), out_lo.as_mut_ptr() as *mut u8, out_hi.as_mut_ptr() as *mut u8, g16)
            } != 0
            {
                done = g16 * 16;
            }
        }
        let rem = n - done;
        if rem >= 4 {
            let mut pa = [0u64; 16];
            let mut plo = [[0u8; 16]; 16];
            let mut phi = [[0u8; 16]; 16];
            pa[..rem].copy_from_slice(&addrs[done..]);
            if unsafe {
                sme2::opt4_sme2_prf8_16(key.as_ptr(), pa.as_ptr(), plo.as_mut_ptr() as *mut u8, phi.as_mut_ptr() as *mut u8, 1)
            } != 0
            {
                out_lo[done..].copy_from_slice(&plo[..rem]);
                out_hi[done..].copy_from_slice(&phi[..rem]);
                return;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        let g4 = (n - done) / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_prf8_4(key.as_ptr(), addrs[done..].as_ptr(), out_lo[done..].as_mut_ptr() as *mut u8, out_hi[done..].as_mut_ptr() as *mut u8, g4);
            }
            done += g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut pa = [0u64; 4];
            let mut plo = [[0u8; 16]; 4];
            let mut phi = [[0u8; 16]; 4];
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                neon_asm::opt4_neon_prf8_4(key.as_ptr(), pa.as_ptr(), plo.as_mut_ptr() as *mut u8, phi.as_mut_ptr() as *mut u8, 1);
            }
            out_lo[done..].copy_from_slice(&plo[..rem]);
            out_hi[done..].copy_from_slice(&phi[..rem]);
            return;
        }
    }

    for i in done..n {
        let (lo, hi) = prf8_scalar(key, addrs[i]);
        out_lo[i] = lo;
        out_hi[i] = hi;
    }
}

/// Batch 24 B C_1 (0x5 / single-step 0x9).
pub fn c1_batch(key: &[u8; 32], xs: &[[u8; 16]], addrs: &[u64], out: &mut [[u8; 16]]) {
    let n = xs.len();
    debug_assert_eq!(addrs.len(), n);
    debug_assert_eq!(out.len(), n);
    let mut done = 0usize;

    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let lvl = x86::level();
        if lvl == 3 {
            let g16 = n / 16;
            if g16 > 0 {
                unsafe {
                    x86::opt4_avx512_c1_batch16(key.as_ptr(), xs.as_ptr() as *const u8, addrs.as_ptr(), out.as_mut_ptr() as *mut u8, g16);
                }
                done = g16 * 16;
            }
            let rem = n - done;
            if rem >= 9 {
                let mut px = [[0u8; 16]; 16];
                let mut pa = [0u64; 16];
                let mut po = [[0u8; 16]; 16];
                px[..rem].copy_from_slice(&xs[done..]);
                pa[..rem].copy_from_slice(&addrs[done..]);
                unsafe {
                    x86::opt4_avx512_c1_batch16(key.as_ptr(), px.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
                }
                out[done..].copy_from_slice(&po[..rem]);
                return;
            }
        }
        if lvl >= 2 && n - done >= 8 {
            let g8 = (n - done) / 8;
            unsafe {
                x86::opt4_avx2_c1_batch8(key.as_ptr(), xs[done..].as_ptr() as *const u8, addrs[done..].as_ptr(), out[done..].as_mut_ptr() as *mut u8, g8);
            }
            done += g8 * 8;
        }
        let rem = n - done;
        if lvl >= 2 && rem >= 3 {
            let mut px = [[0u8; 16]; 8];
            let mut pa = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                x86::opt4_avx2_c1_batch8(key.as_ptr(), px.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            }
            out[done..].copy_from_slice(&po[..rem]);
            return;
        }
    }

    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if sme2::available() {
        let g16 = n / 16;
        if g16 > 0 {
            if unsafe {
                sme2::opt4_sme2_c1_batch16(key.as_ptr(), xs.as_ptr() as *const u8, addrs.as_ptr(), out.as_mut_ptr() as *mut u8, g16)
            } != 0
            {
                done = g16 * 16;
            }
        }
        let rem = n - done;
        if rem >= 4 {
            let mut px = [[0u8; 16]; 16];
            let mut pa = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            if unsafe {
                sme2::opt4_sme2_c1_batch16(key.as_ptr(), px.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1)
            } != 0
            {
                out[done..].copy_from_slice(&po[..rem]);
                return;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        let g4 = (n - done) / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_c1_batch4(key.as_ptr(), xs[done..].as_ptr() as *const u8, addrs[done..].as_ptr(), out[done..].as_mut_ptr() as *mut u8, g4);
            }
            done += g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pa = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                neon_asm::opt4_neon_c1_batch4(key.as_ptr(), px.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            }
            out[done..].copy_from_slice(&po[..rem]);
            return;
        }
    }

    for i in done..n {
        out[i] = c1_scalar(key, &xs[i], addrs[i]);
    }
}

/// In-register 24 B C_1 WOTS+ chain loop (addr_lo increments by +1 each step).
pub fn c1_chain(key: &[u8; 32], xs: &mut [[u8; 16]], addr_bases: &[u64], steps: usize) {
    if steps == 0 {
        return;
    }
    let n = xs.len();
    debug_assert_eq!(addr_bases.len(), n);
    let mut done = 0usize;

    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let lvl = x86::level();
        if lvl == 3 {
            let p32 = n / 32;
            if p32 > 0 {
                unsafe {
                    x86::opt4_avx512_c1_chain16_x2(key.as_ptr(), xs.as_mut_ptr() as *mut u8, addr_bases.as_ptr(), p32, steps);
                }
                done = p32 * 32;
            }
            let g16 = (n - done) / 16;
            if g16 > 0 {
                unsafe {
                    x86::opt4_avx512_c1_chain16(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), g16, steps);
                }
                done += g16 * 16;
            }
            let rem = n - done;
            if rem >= 9 {
                let mut px = [[0u8; 16]; 16];
                let mut pa = [0u64; 16];
                px[..rem].copy_from_slice(&xs[done..]);
                pa[..rem].copy_from_slice(&addr_bases[done..]);
                unsafe {
                    x86::opt4_avx512_c1_chain16(key.as_ptr(), px.as_mut_ptr() as *mut u8, pa.as_ptr(), 1, steps);
                }
                xs[done..].copy_from_slice(&px[..rem]);
                return;
            }
        }
        if lvl >= 2 && n - done >= 16 {
            let p16 = (n - done) / 16;
            unsafe {
                x86::opt4_avx2_c1_chain8_x2(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), p16, steps);
            }
            done += p16 * 16;
        }
        if lvl >= 2 && n - done >= 8 {
            let g8 = (n - done) / 8;
            unsafe {
                x86::opt4_avx2_c1_chain8(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), g8, steps);
            }
            done += g8 * 8;
        }
        let rem = n - done;
        if lvl >= 2 && rem >= 3 {
            let mut px = [[0u8; 16]; 8];
            let mut pa = [0u64; 8];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addr_bases[done..]);
            unsafe {
                x86::opt4_avx2_c1_chain8(key.as_ptr(), px.as_mut_ptr() as *mut u8, pa.as_ptr(), 1, steps);
            }
            xs[done..].copy_from_slice(&px[..rem]);
            return;
        }
    }

    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if sme2::available() {
        let g16 = n / 16;
        if g16 > 0 {
            if unsafe {
                sme2::opt4_sme2_c1_chain16(key.as_ptr(), xs.as_mut_ptr() as *mut u8, addr_bases.as_ptr(), g16, steps)
            } != 0
            {
                done = g16 * 16;
            }
        }
        let rem = n - done;
        if rem >= 9 {
            let mut px = [[0u8; 16]; 16];
            let mut pa = [0u64; 16];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addr_bases[done..]);
            if unsafe {
                sme2::opt4_sme2_c1_chain16(key.as_ptr(), px.as_mut_ptr() as *mut u8, pa.as_ptr(), 1, steps)
            } != 0
            {
                xs[done..].copy_from_slice(&px[..rem]);
                return;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        let p8 = (n - done) / 8;
        if p8 > 0 {
            unsafe {
                neon_asm::opt4_neon_c1_chain4_x2(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), p8, steps);
            }
            done += p8 * 8;
        }
        let g4 = (n - done) / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_c1_chain4(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), g4, steps);
            }
            done += g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pa = [0u64; 4];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addr_bases[done..]);
            unsafe {
                neon_asm::opt4_neon_c1_chain4(key.as_ptr(), px.as_mut_ptr() as *mut u8, pa.as_ptr(), 1, steps);
            }
            xs[done..].copy_from_slice(&px[..rem]);
            return;
        }
    }

    for i in done..n {
        xs[i] = c1_chain_scalar(key, &xs[i], addr_bases[i], steps);
    }
}

/// Batch 40 B C_2 (0x6 / 0xB / 0xA / 0x7).
pub fn c2_batch(key: &[u8; 32], ls: &[[u8; 16]], rs: &[[u8; 16]], addrs: &[u64], out: &mut [[u8; 16]]) {
    let n = ls.len();
    debug_assert_eq!(rs.len(), n);
    debug_assert_eq!(addrs.len(), n);
    debug_assert_eq!(out.len(), n);
    let mut done = 0usize;

    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let lvl = x86::level();
        if lvl == 3 {
            let g16 = n / 16;
            if g16 > 0 {
                unsafe {
                    x86::opt4_avx512_c2_batch16(key.as_ptr(), ls.as_ptr() as *const u8, rs.as_ptr() as *const u8, addrs.as_ptr(), out.as_mut_ptr() as *mut u8, g16);
                }
                done = g16 * 16;
            }
            let rem = n - done;
            if rem >= 9 {
                let mut pl = [[0u8; 16]; 16];
                let mut pr = [[0u8; 16]; 16];
                let mut pa = [0u64; 16];
                let mut po = [[0u8; 16]; 16];
                pl[..rem].copy_from_slice(&ls[done..]);
                pr[..rem].copy_from_slice(&rs[done..]);
                pa[..rem].copy_from_slice(&addrs[done..]);
                unsafe {
                    x86::opt4_avx512_c2_batch16(key.as_ptr(), pl.as_ptr() as *const u8, pr.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
                }
                out[done..].copy_from_slice(&po[..rem]);
                return;
            }
        }
        if lvl >= 2 && n - done >= 8 {
            let g8 = (n - done) / 8;
            unsafe {
                x86::opt4_avx2_c2_batch8(key.as_ptr(), ls[done..].as_ptr() as *const u8, rs[done..].as_ptr() as *const u8, addrs[done..].as_ptr(), out[done..].as_mut_ptr() as *mut u8, g8);
            }
            done += g8 * 8;
        }
        let rem = n - done;
        if lvl >= 2 && rem >= 3 {
            let mut pl = [[0u8; 16]; 8];
            let mut pr = [[0u8; 16]; 8];
            let mut pa = [0u64; 8];
            let mut po = [[0u8; 16]; 8];
            pl[..rem].copy_from_slice(&ls[done..]);
            pr[..rem].copy_from_slice(&rs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                x86::opt4_avx2_c2_batch8(key.as_ptr(), pl.as_ptr() as *const u8, pr.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            }
            out[done..].copy_from_slice(&po[..rem]);
            return;
        }
    }

    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if sme2::available() {
        let g16 = n / 16;
        if g16 > 0 {
            if unsafe {
                sme2::opt4_sme2_c2_batch16(key.as_ptr(), ls.as_ptr() as *const u8, rs.as_ptr() as *const u8, addrs.as_ptr(), out.as_mut_ptr() as *mut u8, g16)
            } != 0
            {
                done = g16 * 16;
            }
        }
        let rem = n - done;
        if rem >= 4 {
            let mut pl = [[0u8; 16]; 16];
            let mut pr = [[0u8; 16]; 16];
            let mut pa = [0u64; 16];
            let mut po = [[0u8; 16]; 16];
            pl[..rem].copy_from_slice(&ls[done..]);
            pr[..rem].copy_from_slice(&rs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            if unsafe {
                sme2::opt4_sme2_c2_batch16(key.as_ptr(), pl.as_ptr() as *const u8, pr.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1)
            } != 0
            {
                out[done..].copy_from_slice(&po[..rem]);
                return;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        let g4 = (n - done) / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_c2_batch4(key.as_ptr(), ls[done..].as_ptr() as *const u8, rs[done..].as_ptr() as *const u8, addrs[done..].as_ptr(), out[done..].as_mut_ptr() as *mut u8, g4);
            }
            done += g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut pr = [[0u8; 16]; 4];
            let mut pa = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&ls[done..]);
            pr[..rem].copy_from_slice(&rs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                neon_asm::opt4_neon_c2_batch4(key.as_ptr(), pl.as_ptr() as *const u8, pr.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            }
            out[done..].copy_from_slice(&po[..rem]);
            return;
        }
    }

    for i in done..n {
        out[i] = c2_scalar(key, &ls[i], &rs[i], addrs[i]);
    }
}

/// Verify-optimized C_1 chain: uses pure 4-wide NEON on Apple M4/M6 (ZERO smstart/smstop, IPC 7.5+!),
/// and delegates directly to `c1_chain` on all other platforms.
#[inline]
pub fn c1_chain_verify(key: &[u8; 32], xs: &mut [[u8; 16]], addr_bases: &[u64], steps: usize) {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        if steps == 0 {
            return;
        }
        let n = xs.len();
        let mut done = 0usize;
        let p8 = n / 8;
        if p8 > 0 {
            unsafe {
                neon_asm::opt4_neon_c1_chain4_x2(key.as_ptr(), xs.as_mut_ptr() as *mut u8, addr_bases.as_ptr(), p8, steps);
            }
            done = p8 * 8;
        }
        let g4 = (n - done) / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_c1_chain4(key.as_ptr(), xs[done..].as_mut_ptr() as *mut u8, addr_bases[done..].as_ptr(), g4, steps);
            }
            done += g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut px = [[0u8; 16]; 4];
            let mut pa = [0u64; 4];
            px[..rem].copy_from_slice(&xs[done..]);
            pa[..rem].copy_from_slice(&addr_bases[done..]);
            unsafe {
                neon_asm::opt4_neon_c1_chain4(key.as_ptr(), px.as_mut_ptr() as *mut u8, pa.as_ptr(), 1, steps);
            }
            xs[done..].copy_from_slice(&px[..rem]);
            return;
        }
        for i in done..n {
            xs[i] = c1_chain_scalar(key, &xs[i], addr_bases[i], steps);
        }
        return;
    }
    #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
    c1_chain(key, xs, addr_bases, steps);
}

/// Verify-optimized C_2 batch: uses pure 4-wide NEON on Apple M4/M6 (ZERO smstart/smstop, IPC 7.5+!),
/// and delegates directly to `c2_batch` on all other platforms.
#[inline]
pub fn c2_batch_verify(key: &[u8; 32], ls: &[[u8; 16]], rs: &[[u8; 16]], addrs: &[u64], out: &mut [[u8; 16]]) {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        let n = ls.len();
        let mut done = 0usize;
        let g4 = n / 4;
        if g4 > 0 {
            unsafe {
                neon_asm::opt4_neon_c2_batch4(key.as_ptr(), ls.as_ptr() as *const u8, rs.as_ptr() as *const u8, addrs.as_ptr(), out.as_mut_ptr() as *mut u8, g4);
            }
            done = g4 * 4;
        }
        let rem = n - done;
        if rem >= 2 {
            let mut pl = [[0u8; 16]; 4];
            let mut pr = [[0u8; 16]; 4];
            let mut pa = [0u64; 4];
            let mut po = [[0u8; 16]; 4];
            pl[..rem].copy_from_slice(&ls[done..]);
            pr[..rem].copy_from_slice(&rs[done..]);
            pa[..rem].copy_from_slice(&addrs[done..]);
            unsafe {
                neon_asm::opt4_neon_c2_batch4(key.as_ptr(), pl.as_ptr() as *const u8, pr.as_ptr() as *const u8, pa.as_ptr(), po.as_mut_ptr() as *mut u8, 1);
            }
            out[done..].copy_from_slice(&po[..rem]);
            return;
        }
        for i in done..n {
            out[i] = c2_scalar(key, &ls[i], &rs[i], addrs[i]);
        }
        return;
    }
    #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
    c2_batch(key, ls, rs, addrs, out);
}

/// Self-test EVERY SIMD kernel bit-for-bit against literal unmodified blake3_servil_core!
pub fn self_test_kernels() {
    blake3_servil_core::initialize();
    let mut key = [0u8; 32];
    for i in 0..32 {
        key[i] = (i as u8).wrapping_mul(37).wrapping_add(11);
    }
    for &n in &[1usize, 3, 4, 7, 8, 9, 15, 16, 17, 23, 32, 33, 48, 65] {
        let mut addrs = vec![0u64; n];
        let mut xs = vec![[0u8; 16]; n];
        let mut rs = vec![[0u8; 16]; n];
        for i in 0..n {
            // Keep low 3 bits < 1 so adding steps <= 7 never wraps bit 32!
            addrs[i] = ((0x0967_0000u64 + i as u64) << 32) | ((i as u64) << 3);
            for b in 0..16 {
                xs[i][b] = ((i * 19 + b * 7 + 3) & 0xFF) as u8;
                rs[i][b] = ((i * 23 + b * 11 + 5) & 0xFF) as u8;
            }
        }
        // 1. PRF 8 B vs blake3_servil_core
        let mut plo = vec![[0u8; 16]; n];
        let mut phi = vec![[0u8; 16]; n];
        prf8_batch(&key, &addrs, &mut plo, &mut phi);
        for i in 0..n {
            let exp = *blake3_servil_core::convenience::hash_with(
                blake3_servil_core::Mode::Keyed(&key),
                &addrs[i].to_le_bytes(),
            )
            .as_bytes();
            assert_eq!(&plo[i][..], &exp[0..16], "prf8 lo mismatch n={n} i={i}");
            assert_eq!(&phi[i][..], &exp[16..32], "prf8 hi mismatch n={n} i={i}");
        }
        // 2. C_1 24 B vs blake3_servil_core
        let mut c1o = vec![[0u8; 16]; n];
        c1_batch(&key, &xs, &addrs, &mut c1o);
        for i in 0..n {
            let mut msg = [0u8; 24];
            msg[0..16].copy_from_slice(&xs[i]);
            msg[16..24].copy_from_slice(&addrs[i].to_le_bytes());
            let exp = *blake3_servil_core::convenience::hash_with(
                blake3_servil_core::Mode::Keyed(&key),
                &msg,
            )
            .as_bytes();
            assert_eq!(&c1o[i][..], &exp[0..16], "c1 mismatch n={n} i={i}");
        }
        // 3. C_1 chain (steps = 1, 3, 7) vs blake3_servil_core
        for &steps in &[1usize, 3, 7] {
            let mut ch = xs.clone();
            c1_chain(&key, &mut ch, &addrs, steps);
            for i in 0..n {
                let mut cur = xs[i];
                for s in 0..steps {
                    let mut msg = [0u8; 24];
                    msg[0..16].copy_from_slice(&cur);
                    msg[16..24].copy_from_slice(&addrs[i].wrapping_add(s as u64).to_le_bytes());
                    let exp = *blake3_servil_core::convenience::hash_with(
                        blake3_servil_core::Mode::Keyed(&key),
                        &msg,
                    )
                    .as_bytes();
                    cur.copy_from_slice(&exp[0..16]);
                }
                assert_eq!(ch[i], cur, "c1_chain mismatch n={n} steps={steps} i={i}");
            }
        }
        // 4. C_2 40 B vs blake3_servil_core
        let mut c2o = vec![[0u8; 16]; n];
        c2_batch(&key, &xs, &rs, &addrs, &mut c2o);
        for i in 0..n {
            let mut msg = [0u8; 40];
            msg[0..16].copy_from_slice(&xs[i]);
            msg[16..32].copy_from_slice(&rs[i]);
            msg[32..40].copy_from_slice(&addrs[i].to_le_bytes());
            let exp = *blake3_servil_core::convenience::hash_with(
                blake3_servil_core::Mode::Keyed(&key),
                &msg,
            )
            .as_bytes();
            assert_eq!(&c2o[i][..], &exp[0..16], "c2 mismatch n={n} i={i}");
        }
        // 3b. C_1 chain_verify & C_2 batch_verify (exercises macOS NEON Verify path!)
        for &steps in &[1usize, 3] {
            let mut ch = xs.clone();
            c1_chain_verify(&key, &mut ch, &addrs, steps);
            for i in 0..n {
                assert_eq!(ch[i], c1_chain_scalar(&key, &xs[i], addrs[i], steps), "c1_chain_verify mismatch n={n}");
            }
        }
        let mut c2v = vec![[0u8; 16]; n];
        c2_batch_verify(&key, &xs, &rs, &addrs, &mut c2v);
        for i in 0..n {
            assert_eq!(c2v[i], c2o[i], "c2_batch_verify mismatch n={n} i={i}");
        }
        // 5. b3_keyed_two streaming check across <=64B and >64B
        let prefix = [0xA5u8; 32];
        for &mlen in &[0usize, 17, 32, 33, 64, 1024] {
            let m: Vec<u8> = (0..mlen).map(|k| ((k * 37 + 11) & 0xFF) as u8).collect();
            let got = b3_keyed_two(&key, &prefix, &m);
            let mut concat = Vec::with_capacity(32 + mlen);
            concat.extend_from_slice(&prefix);
            concat.extend_from_slice(&m);
            let exp = *blake3_servil_core::convenience::hash_with(
                blake3_servil_core::Mode::Keyed(&key),
                &concat,
            )
            .as_bytes();
            assert_eq!(got, exp, "b3_keyed_two mismatch mlen={mlen}");
        }
    }
}
