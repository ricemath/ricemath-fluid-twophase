//! Route O, X and P checks for Chisholm's B-coefficient method.
use ricemath_fluid_twophase::chisholm::{
    chisholm_b_coefficient, chisholm_b_gradient, chisholm_b_multiplier,
};

#[test]
fn liquid_limit() {
    assert_eq!(chisholm_b_multiplier(0.0_f64, 100.0, 400.0, 500.0), Ok(1.0));
    assert_eq!(chisholm_b_gradient(0.0_f64, 100.0, 400.0, 500.0), Ok(100.0));
    assert!(chisholm_b_coefficient(2.0_f64, 500.0).is_ok());
}
