pub mod hc8;
pub mod scheme_0x5f;
pub mod scheme_0x60_h15;
pub mod scheme_4ary;
pub mod scheme_chunk;
pub mod scheme_opt2;
pub mod scheme_split;
pub mod scheme_turbo;

#[inline(always)]
pub fn has_avx512() -> bool {
    #[cfg(target_arch = "x86_64")]
    { std::is_x86_feature_detected!("avx512f") }
    #[cfg(not(target_arch = "x86_64"))]
    { false }
}
