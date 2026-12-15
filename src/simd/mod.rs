//! Batch dispatch. ARM64 uses NEON; x86-64 checks AVX2 support with std.
use crate::Float;

#[cfg(target_arch = "aarch64")]
mod aarch64;

#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn available() -> bool {
    // Build-time test hook: rerun the batch suite through the scalar kernels.
    let enabled = option_env!("RICEMATH_FORCE_SCALAR").is_none();
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        enabled && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        enabled
    }
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    {
        let _ = enabled;
        false
    }
}

pub(crate) fn compute<T: Float>(
    x: &[T],
    slip: &[T],
    heavy: T,
    light: T,
    out: &mut [T],
    kind: u8,
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::compute(x, slip, heavy, light, out, kind);
    }
    #[cfg(target_arch = "aarch64")]
    if available() {
        return aarch64::compute(x, slip, heavy, light, out, kind);
    }
    let _ = (x, slip, heavy, light, out, kind);
    0
}
