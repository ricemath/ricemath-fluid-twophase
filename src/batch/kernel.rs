//! Scalar lane kernels of the batch functions. Each lane does the operations of the scalar
//! function in the same order (no fused multiply-add, no reordered sum). A kernel works on one
//! chunk of at most [`CHUNK`] lanes: a plain arithmetic loop into a stack buffer, then a check
//! loop that writes the result or the error of the scalar function.

use crate::error::{Error, check_fraction, check_positive};
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const CHUNK: usize = 64;

/// The active kernel: `"neon"` on ARM64, `"avx2"` with CPU support, else `"scalar"`.
/// It reports which batch kernel runs on this machine. Use it to log or test the code path.
/// It reports which batch kernel runs on this machine. Use it to log or test the code path.
///
/// # Usage
///
/// Use it to log which kernel a batch call runs.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_fluid_twophase::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction_batch`](crate::homogeneous_void_fraction_batch): a batch function.
/// - Reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) on English Wikipedia.
/// - Reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data), background on the method.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// `a / (a + (1 - x) * rho_gas)` with `a = x * rho_liquid`, per lane (void fraction).
pub(crate) fn void_fraction<T: Float>(
    x: &[T],
    rho_liquid: T,
    rho_gas: T,
    out: &mut [Result<T, Error>],
) {
    let mut v = [T::ZERO; CHUNK];
    let done = prefix(x, &[], rho_liquid, rho_gas, &mut v, 0);
    for (v, &x) in v.iter_mut().zip(x).skip(done) {
        let a = x * rho_liquid;
        *v = a / (a + (T::ONE - x) * rho_gas);
    }
    finish(x, &v, out);
}

/// `rho_gas / (x + (1 - x) * (rho_gas / rho_liquid))` per lane (density and viscosity).
pub(crate) fn mixture<T: Float>(x: &[T], light: T, heavy: T, out: &mut [Result<T, Error>]) {
    let mut v = [T::ZERO; CHUNK];
    let done = prefix(x, &[], heavy, light, &mut v, 1);
    for (v, &x) in v.iter_mut().zip(x).skip(done) {
        *v = light / (x + (T::ONE - x) * (light / heavy));
    }
    finish(x, &v, out);
}

/// `a / (a + slip * (1 - x) * rho_gas)` with `a = x * rho_liquid`, per lane.
pub(crate) fn slip_void_fraction<T: Float>(
    x: &[T],
    slip: &[T],
    rho_liquid: T,
    rho_gas: T,
    out: &mut [Result<T, Error>],
) {
    let mut v = [T::ZERO; CHUNK];
    let done = prefix(x, slip, rho_liquid, rho_gas, &mut v, 2);
    for ((v, &x), &s) in v.iter_mut().zip(x).zip(slip).skip(done) {
        let a = x * rho_liquid;
        *v = a / (a + s * (T::ONE - x) * rho_gas);
    }
    for (((o, &x), &s), &v) in out.iter_mut().zip(x).zip(slip).zip(&v) {
        *o = check_fraction("x", x, false)
            .and_then(|()| check_positive("slip", s))
            .map(|()| v);
    }
}

/// Writes `v` or the error of the check of `x` for each lane.
fn finish<T: Float>(x: &[T], v: &[T; CHUNK], out: &mut [Result<T, Error>]) {
    for ((o, &x), &v) in out.iter_mut().zip(x).zip(v) {
        *o = check_fraction("x", x, false).map(|()| v);
    }
}

/// Computes the vector prefix; the caller handles the scalar tail.
fn prefix<T: Float>(x: &[T], slip: &[T], heavy: T, light: T, out: &mut [T], kind: u8) -> usize {
    #[cfg(feature = "simd")]
    {
        crate::simd::compute(x, slip, heavy, light, out, kind)
    }
    #[cfg(not(feature = "simd"))]
    {
        let _ = (x, slip, heavy, light, out, kind);
        0
    }
}
