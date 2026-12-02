//! Chisholm B-coefficient routes O, X and P.
use ricemath_fluid_twophase::chisholm::{
    chisholm_b_coefficient, chisholm_b_gradient, chisholm_b_multiplier,
};

#[test]
fn single_phase_limits() {
    assert_eq!(chisholm_b_coefficient(2.0_f64, 100.0), Ok(4.8));
    assert_eq!(chisholm_b_multiplier(0.0_f64, 1.0, 4.0, 100.0), Ok(1.0));
    assert_eq!(chisholm_b_gradient(1.0_f64, 1.0, 4.0, 100.0), Ok(4.0));
}
