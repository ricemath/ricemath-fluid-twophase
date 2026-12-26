//! The shared measured-value type of `ricemath-core` works with the `_u` functions.

use num_core::measured::Measured;
use ricemath_fluid_twophase::boiling_condensation::chen_suppression_factor_u;
use ricemath_fluid_twophase::uncertain::{Fraction, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    // Given a shared Measured value, when it goes into a `_u` function, then no conversion is needed.
    let re = Measured::new(5.0e4_f64, 1.0e3).unwrap();
    let r = chen_suppression_factor_u(re).unwrap();
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    // Given an exact fraction, when made into a Measured, then the standard deviation is 0.
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.std_dev().to_bits(), 0.0_f64.to_bits());
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert!(chen_suppression_factor_u(Measured::exact(5.0e4_f64)).is_ok());
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    // Given `Measured::new(1.0, -1.0)`, when `?` changes the error, then the text is the same.
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    assert_eq!(
        make().unwrap_err().to_string(),
        "std_dev is negative, infinite or NaN"
    );
}
