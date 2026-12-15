//! Runtime dispatch. Without std, all batch calls use scalar kernels.
use crate::Float;

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

#[cfg(all(test, feature = "std", target_arch = "x86_64"))]
std::thread_local! { static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std", target_arch = "x86_64"))]
    if FORCE_SCALAR.get() {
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

#[cfg(all(test, feature = "std", target_arch = "x86_64"))]
#[path = "../../tests/batch.rs"]
mod replay;

#[cfg(all(test, feature = "std", target_arch = "x86_64"))]
#[test]
fn forced_scalar_replays_batch_cases() {
    FORCE_SCALAR.set(true);
    assert_eq!(crate::batch_kernel(), "scalar");
    replay::fixture_rows_f64();
    replay::fixture_rows_f32();
    replay::lane_counts();
    replay::one_bad_lane();
    replay::length_errors_write_nothing();
    FORCE_SCALAR.set(false);
}
