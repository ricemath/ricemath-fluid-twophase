//! Regression checks for the three reported arithmetic and boundary mutations.

use ricemath_fluid_twophase::chisholm::chisholm_b_multiplier;
use ricemath_fluid_twophase::flow::drift_flux_quality;
use ricemath_fluid_twophase::gradient::gronnerud_multiplier;
use ricemath_fluid_twophase::{Error, Float, Phases};

fn liquid_limit<T: Float>() {
    // Given zero quality and gradients whose ratio squared overflows,
    // when the B multiplier is requested, then the liquid limit is exactly one.
    assert_eq!(
        chisholm_b_multiplier(T::ZERO, T::MIN_POSITIVE, T::MAX, T::ONE)
            .unwrap()
            .to_f64()
            .to_bits(),
        1.0_f64.to_bits()
    );
    // Given equal gradients, the multiplier is one at every quality.
    for quality in [T::ZERO, T::HALF, T::ONE] {
        assert_eq!(
            chisholm_b_multiplier(quality, T::MAX, T::MAX, T::ONE)
                .unwrap()
                .to_f64()
                .to_bits(),
            1.0_f64.to_bits()
        );
    }
}

#[test]
fn chisholm_liquid_limit_f64() {
    liquid_limit::<f64>();
}

#[test]
fn chisholm_liquid_limit_f32() {
    liquid_limit::<f32>();
}

fn gas_limit<T: Float>() {
    let phases = Phases::new(T::TWO, T::ONE, T::ONE, T::ONE).unwrap();
    // Given c0 = 2 and no drift, pure gas has alpha = 1/2 exactly.
    // When that void fraction is inverted, then quality one is accepted.
    assert_eq!(
        drift_flux_quality(T::HALF, phases, T::ONE, T::TWO, T::ZERO)
            .unwrap()
            .to_f64()
            .to_bits(),
        1.0_f64.to_bits()
    );
    // Given a larger void fraction, then no quality in [0, 1] can produce it.
    assert!(matches!(
        drift_flux_quality(T::from_f64(0.75), phases, T::ONE, T::TWO, T::ZERO),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn drift_flux_gas_limit_f64() {
    gas_limit::<f64>();
}

#[test]
fn drift_flux_gas_limit_f32() {
    gas_limit::<f32>();
}

#[test]
fn gronnerud_reciprocal_overflow_f64() {
    let phases = Phases::new(1.0_f64, 0.5, 1.0, 1.0).unwrap();
    // Given velocity 2^-513, Fr = 2^-1026 is positive and subnormal.
    // When its reciprocal overflows, then the nonfinite result is NoValue.
    let mass_flux = 2.0_f64.powi(-513);
    assert!(matches!(
        gronnerud_multiplier(0.5, phases, mass_flux, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn gronnerud_reciprocal_overflow_f32() {
    let phases = Phases::new(1.0_f32, 0.5, 1.0, 1.0).unwrap();
    // Given velocity 2^-65, Fr = 2^-130 has an overflowing reciprocal.
    // When evaluated in f32, then the nonfinite result is NoValue.
    let mass_flux = 2.0_f32.powi(-65);
    assert!(matches!(
        gronnerud_multiplier(0.5, phases, mass_flux, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
