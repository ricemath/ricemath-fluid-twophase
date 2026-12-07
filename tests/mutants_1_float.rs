//! Regression tests for observable mutations of the public float operations.

use ricemath_fluid_twophase::Float;

#[test]
fn f32_min_selects_smaller_value_and_second_signed_zero() {
    // Given ordered values, when taking the minimum, then select the smaller one.
    assert_eq!(g_min::<f32>(1.0_f32, 2.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(g_min::<f32>(2.0_f32, 1.0).to_bits(), 1.0_f32.to_bits());
    // Given equal signed zeros, when taking the minimum, then preserve the second bits.
    assert_eq!(g_min::<f32>(-0.0_f32, 0.0).to_bits(), 0.0_f32.to_bits());
    assert_eq!(g_min::<f32>(0.0_f32, -0.0).to_bits(), (-0.0_f32).to_bits());
}

#[test]
fn f32_max_selects_larger_value_and_second_signed_zero() {
    // Given ordered values, when taking the maximum, then select the larger one.
    assert_eq!(g_max::<f32>(2.0_f32, 1.0).to_bits(), 2.0_f32.to_bits());
    assert_eq!(g_max::<f32>(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
    // Given equal signed zeros, when taking the maximum, then preserve the second bits.
    assert_eq!(g_max::<f32>(-0.0_f32, 0.0).to_bits(), 0.0_f32.to_bits());
    assert_eq!(g_max::<f32>(0.0_f32, -0.0).to_bits(), (-0.0_f32).to_bits());
}

#[test]
fn f64_min_selects_second_signed_zero() {
    // Given zeros with opposite signs, when taking the minimum, then return the second bits.
    assert_eq!(g_min::<f64>(-0.0_f64, 0.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(g_min::<f64>(0.0_f64, -0.0).to_bits(), (-0.0_f64).to_bits());
    assert_eq!(g_min::<f64>(1.0_f64, 1.0).to_bits(), 1.0_f64.to_bits());
}

#[test]
fn f64_max_selects_second_signed_zero() {
    // Given zeros with opposite signs, when taking the maximum, then return the second bits.
    assert_eq!(g_max::<f64>(-0.0_f64, 0.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(g_max::<f64>(0.0_f64, -0.0).to_bits(), (-0.0_f64).to_bits());
    assert_eq!(g_max::<f64>(1.0_f64, 1.0).to_bits(), 1.0_f64.to_bits());
}

#[test]
fn f64_abs_preserves_exact_nonzero_magnitude() {
    // Given exact magnitudes, when taking absolute values, then preserve magnitude bits.
    for (input, expected) in [
        (-2.5_f64, 2.5_f64),
        (2.5, 2.5),
        (-f64::MIN_POSITIVE, f64::MIN_POSITIVE),
        (-f64::MAX, f64::MAX),
        (f64::NEG_INFINITY, f64::INFINITY),
        (-0.0, 0.0),
    ] {
        assert_eq!(g_abs::<f64>(input).to_bits(), expected.to_bits());
    }
}

#[test]
fn f64_is_nan_distinguishes_numbers_and_infinities() {
    // Given non-NaN boundary values, when classifying them, then report false.
    for input in [
        0.0_f64,
        -0.0,
        1.0,
        -1.0,
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(!g_is_nan::<f64>(input), "input: {input}");
    }
    assert!(g_is_nan::<f64>(f64::NAN));
}

// Generic helpers: the operations come from the trait bound, not from the inherent methods.
fn g_min<T: Float>(a: T, b: T) -> T {
    a.min(b)
}
fn g_max<T: Float>(a: T, b: T) -> T {
    a.max(b)
}
fn g_abs<T: Float>(a: T) -> T {
    a.abs()
}
fn g_is_nan<T: Float>(a: T) -> bool {
    a.is_nan()
}
