//! HC8 (w=8, L=48, Sigma=108) encoder from BLINCS-128-0x5F plus 4-way interleaved `encode_wots_x4`.
use std::sync::OnceLock;

pub const WOTS_W: usize = 8;
pub const WOTS_STEPS: u8 = 7;
pub const WOTS_LEN: usize = 48;
pub const WOTS_SIGMA: usize = 108;
const S_LEN: usize = WOTS_SIGMA + 1;
const MAX_STEP: usize = WOTS_STEPS as usize;
const U32_MIN_M: usize = 1;
const U32_MAX_M: usize = 10;
const U64_MIN_M: usize = 11;
const U64_MAX_M: usize = 21;
const U128_MIN_M: usize = 22;
const U128_MAX_M: usize = WOTS_LEN - 2;
const ROW47_MAX_D: usize = 5;

#[derive(Clone, Copy)]
struct Band {
    off: u16,
    s_lo: u16,
}

#[inline]
const fn u128_row_storage(m: usize) -> (usize, usize, usize) {
    let c = (WOTS_LEN - 1) - m;
    let s_lo_reach = WOTS_SIGMA.saturating_sub(MAX_STEP * c - (MAX_STEP - ROW47_MAX_D));
    let store_lo = s_lo_reach.saturating_sub(WOTS_W);
    let pad = WOTS_W.saturating_sub(s_lo_reach);
    let max_sum = MAX_STEP * m;
    let s_hi = if max_sum < WOTS_SIGMA { max_sum } else { WOTS_SIGMA };
    (store_lo, s_hi, pad)
}

struct Hc8Table {
    row47_prev: [u128; ROW47_MAX_D + 1],
    psum_u128: Box<[u128]>,
    bands_u128: [Band; U128_MAX_M - U128_MIN_M + 1],
    psum_u64: Box<[u64]>,
    bands_u64: [Band; U64_MAX_M - U64_MIN_M + 1],
    psum_u32: Box<[u32]>,
    bands_u32: [Band; U32_MAX_M - U32_MIN_M + 1],
}

impl Hc8Table {
    fn build() -> Self {
        let mut psum_u128 = Vec::with_capacity(2_115);
        let mut bands_u128 = [Band { off: 0, s_lo: 0 }; U128_MAX_M - U128_MIN_M + 1];
        let mut psum_u64 = Vec::with_capacity(1_202);
        let mut bands_u64 = [Band { off: 0, s_lo: 0 }; U64_MAX_M - U64_MIN_M + 1];
        let mut psum_u32 = Vec::with_capacity(475);
        let mut bands_u32 = [Band { off: 0, s_lo: 0 }; U32_MAX_M - U32_MIN_M + 1];
        let mut row47_prev = [0u128; ROW47_MAX_D + 1];

        let mut rows: Vec<Vec<u128>> = Vec::with_capacity(WOTS_LEN);
        let mut row0 = vec![0u128; S_LEN];
        row0[0] = 1;
        rows.push(row0);
        for m in 1..WOTS_LEN {
            let prev = &rows[m - 1];
            let mut cur = vec![0u128; S_LEN];
            let mut running = 0u128;
            for s in 0..S_LEN {
                running = running.checked_add(prev[s]).unwrap();
                if s >= WOTS_W {
                    running = running.checked_sub(prev[s - WOTS_W]).unwrap();
                }
                cur[s] = running;
            }
            rows.push(cur);
        }

        let row47 = &rows[WOTS_LEN - 1];
        let mut acc47 = 0u128;
        for (d, slot) in row47_prev.iter_mut().enumerate() {
            *slot = acc47;
            if d < ROW47_MAX_D {
                acc47 = acc47.checked_add(row47[WOTS_SIGMA - d]).unwrap();
            }
        }
        assert!(acc47.overflowing_add(row47[WOTS_SIGMA - ROW47_MAX_D]).1);

        for (off, band_slot) in bands_u128.iter_mut().enumerate() {
            let m = U128_MAX_M - off;
            let cur = &rows[m];
            let (store_lo, s_hi, pad) = u128_row_storage(m);
            psum_u128.resize(psum_u128.len() + pad, 0u128);
            *band_slot = Band { off: u16::try_from(psum_u128.len()).unwrap(), s_lo: u16::try_from(store_lo).unwrap() };
            let mut acc = 0u128;
            for &val in &cur[store_lo..=s_hi] {
                acc = acc.checked_add(val).unwrap();
                psum_u128.push(acc);
            }
        }
        for (off, band_slot) in bands_u64.iter_mut().enumerate() {
            let m = U64_MAX_M - off;
            let cur = &rows[m];
            let s_hi = (MAX_STEP * m).min(WOTS_SIGMA);
            psum_u64.extend_from_slice(&[0u64; WOTS_W]);
            *band_slot = Band { off: u16::try_from(psum_u64.len()).unwrap(), s_lo: 0 };
            let mut acc = 0u64;
            for &val in &cur[..=s_hi] {
                acc = acc.checked_add(u64::try_from(val).unwrap()).unwrap();
                psum_u64.push(acc);
            }
        }
        for (off, band_slot) in bands_u32.iter_mut().enumerate() {
            let m = U32_MAX_M - off;
            let cur = &rows[m];
            let s_hi = (MAX_STEP * m).min(WOTS_SIGMA);
            psum_u32.extend_from_slice(&[0u32; WOTS_W]);
            *band_slot = Band { off: u16::try_from(psum_u32.len()).unwrap(), s_lo: 0 };
            let mut acc = 0u32;
            for &val in &cur[..=s_hi] {
                acc = acc.checked_add(u32::try_from(val).unwrap()).unwrap();
                psum_u32.push(acc);
            }
        }
        Self {
            row47_prev,
            psum_u128: psum_u128.into_boxed_slice(),
            bands_u128,
            psum_u64: psum_u64.into_boxed_slice(),
            bands_u64,
            psum_u32: psum_u32.into_boxed_slice(),
            bands_u32,
        }
    }
}

static HC8_TABLE: OnceLock<Hc8Table> = OnceLock::new();

#[inline]
fn table() -> &'static Hc8Table {
    HC8_TABLE.get_or_init(Hc8Table::build)
}

pub fn ensure_init() {
    let _ = table();
}

pub fn encode_wots(y: &[u8; 16]) -> [u8; WOTS_LEN] {
    const DIGITS: [u8; WOTS_W] = [0, 1, 2, 3, 4, 5, 6, 7];
    let t = table();
    let mut v = [0u8; WOTS_LEN];
    let mut r128 = u128::from_le_bytes(*y);
    let d0 = usize::from(t.row47_prev[1] <= r128)
        + usize::from(t.row47_prev[2] <= r128)
        + usize::from(t.row47_prev[3] <= r128)
        + usize::from(t.row47_prev[4] <= r128)
        + usize::from(t.row47_prev[5] <= r128);
    r128 -= t.row47_prev[d0];
    v[0] = DIGITS[d0];
    let mut s_rem = WOTS_SIGMA - d0;

    for (off, dst) in v[1..26].iter_mut().enumerate() {
        if s_rem == 0 { return v; }
        let band = t.bands_u128[off];
        let hi_idx = usize::from(band.off) + (s_rem - usize::from(band.s_lo));
        let win = &t.psum_u128[hi_idx - WOTS_W..=hi_idx];
        let target = win[WOTS_W] - r128;
        let base = usize::from(win[4] < target) * 4;
        let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
        let j = pos + 1;
        let d = WOTS_W - j;
        r128 = win[j] - target;
        *dst = DIGITS[d];
        s_rem -= d;
    }
    let mut r64 = u64::try_from(r128).unwrap();
    for (off, dst) in v[26..37].iter_mut().enumerate() {
        if s_rem == 0 { return v; }
        let m = U64_MAX_M - off;
        let band = t.bands_u64[off];
        let d_min = s_rem.saturating_sub(MAX_STEP * m);
        let hi_idx = usize::from(band.off) + (s_rem - d_min);
        let win = &t.psum_u64[hi_idx - WOTS_W..=hi_idx];
        let target = win[WOTS_W] - r64;
        let base = usize::from(win[4] < target) * 4;
        let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
        let j = pos + 1;
        let d = d_min + (WOTS_W - j);
        r64 = win[j] - target;
        *dst = DIGITS[d];
        s_rem -= d;
    }
    let mut r32 = u32::try_from(r64).unwrap();
    for (off, dst) in v[37..47].iter_mut().enumerate() {
        if s_rem == 0 { return v; }
        let m = U32_MAX_M - off;
        let band = t.bands_u32[off];
        let d_min = s_rem.saturating_sub(MAX_STEP * m);
        let hi_idx = usize::from(band.off) + (s_rem - d_min);
        let win = &t.psum_u32[hi_idx - WOTS_W..=hi_idx];
        let target = win[WOTS_W] - r32;
        let base = usize::from(win[4] < target) * 4;
        let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
        let j = pos + 1;
        let d = d_min + (WOTS_W - j);
        r32 = win[j] - target;
        *dst = DIGITS[d];
        s_rem -= d;
    }
    v[WOTS_LEN - 1] = DIGITS[s_rem];
    v
}

/// 4-way interleaved HC8 unranking: executes all 4 hypertree layers' independent dependency chains
/// simultaneously to hide L1/L2 latency and `u128` compare/sub chains on out-of-order CPUs.
pub fn encode_wots_x4(ys: &[[u8; 16]; 4]) -> [[u8; WOTS_LEN]; 4] {
    const DIGITS: [u8; WOTS_W] = [0, 1, 2, 3, 4, 5, 6, 7];
    let t = table();
    let mut v = [[0u8; WOTS_LEN]; 4];
    let mut r128 = [
        u128::from_le_bytes(ys[0]),
        u128::from_le_bytes(ys[1]),
        u128::from_le_bytes(ys[2]),
        u128::from_le_bytes(ys[3]),
    ];
    let mut s_rem = [WOTS_SIGMA; 4];

    for k in 0..4 {
        let r = r128[k];
        let d0 = usize::from(t.row47_prev[1] <= r)
            + usize::from(t.row47_prev[2] <= r)
            + usize::from(t.row47_prev[3] <= r)
            + usize::from(t.row47_prev[4] <= r)
            + usize::from(t.row47_prev[5] <= r);
        r128[k] = r - t.row47_prev[d0];
        v[k][0] = DIGITS[d0];
        s_rem[k] -= d0;
    }

    for off in 0..25 {
        let band = t.bands_u128[off];
        let boff = usize::from(band.off);
        let slo = usize::from(band.s_lo);
        for k in 0..4 {
            let sr = s_rem[k];
            if sr == 0 { continue; }
            let hi_idx = boff + (sr - slo);
            let win = &t.psum_u128[hi_idx - WOTS_W..=hi_idx];
            let target = win[WOTS_W] - r128[k];
            let base = usize::from(win[4] < target) * 4;
            let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
            let j = pos + 1;
            let d = WOTS_W - j;
            r128[k] = win[j] - target;
            v[k][1 + off] = DIGITS[d];
            s_rem[k] = sr - d;
        }
    }

    let mut r64 = [r128[0] as u64, r128[1] as u64, r128[2] as u64, r128[3] as u64];
    for off in 0..11 {
        let m = U64_MAX_M - off;
        let max_rem = MAX_STEP * m;
        let boff = usize::from(t.bands_u64[off].off);
        for k in 0..4 {
            let sr = s_rem[k];
            if sr == 0 { continue; }
            let d_min = sr.saturating_sub(max_rem);
            let hi_idx = boff + (sr - d_min);
            let win = &t.psum_u64[hi_idx - WOTS_W..=hi_idx];
            let target = win[WOTS_W] - r64[k];
            let base = usize::from(win[4] < target) * 4;
            let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
            let j = pos + 1;
            let d = d_min + (WOTS_W - j);
            r64[k] = win[j] - target;
            v[k][26 + off] = DIGITS[d];
            s_rem[k] = sr - d;
        }
    }

    let mut r32 = [r64[0] as u32, r64[1] as u32, r64[2] as u32, r64[3] as u32];
    for off in 0..10 {
        let m = U32_MAX_M - off;
        let max_rem = MAX_STEP * m;
        let boff = usize::from(t.bands_u32[off].off);
        for k in 0..4 {
            let sr = s_rem[k];
            if sr == 0 { continue; }
            let d_min = sr.saturating_sub(max_rem);
            let hi_idx = boff + (sr - d_min);
            let win = &t.psum_u32[hi_idx - WOTS_W..=hi_idx];
            let target = win[WOTS_W] - r32[k];
            let base = usize::from(win[4] < target) * 4;
            let pos = base + usize::from(win[base + 1] < target) + usize::from(win[base + 2] < target) + usize::from(win[base + 3] < target);
            let j = pos + 1;
            let d = d_min + (WOTS_W - j);
            r32[k] = win[j] - target;
            v[k][37 + off] = DIGITS[d];
            s_rem[k] = sr - d;
        }
    }
    for k in 0..4 {
        v[k][WOTS_LEN - 1] = DIGITS[s_rem[k]];
    }
    v
}
