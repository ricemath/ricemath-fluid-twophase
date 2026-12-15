//! Runtime dispatch. Without std, all batch calls use scalar kernels.
use crate::Float;

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

pub(crate) fn available() -> bool {
    // Build-time test hook: rerun the batch suite through the scalar kernels.
    if option_env!("RICEMATH_FORCE_SCALAR").is_some() {
        return false;
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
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
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if available() {
        return x86_64::compute(x, slip, heavy, light, out, kind);
    }
    let _ = (x, slip, heavy, light, out, kind);
    0
}
