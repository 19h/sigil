pub mod autocorr;
pub mod histogram;
pub mod pattern_match;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdKind {
    Scalar,
    Avx2,
    Neon,
}

pub fn detect() -> SimdKind {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::is_x86_feature_detected!("avx2") {
            return SimdKind::Avx2;
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        SimdKind::Neon
    }

    #[cfg(all(target_arch = "arm", target_feature = "neon"))]
    {
        SimdKind::Neon
    }

    #[cfg(not(any(
        target_arch = "aarch64",
        all(target_arch = "arm", target_feature = "neon"),
    )))]
    {
        SimdKind::Scalar
    }
}
