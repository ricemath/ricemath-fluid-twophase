//! Route O/X/P tests for accelerational pressure changes.

use ricemath_fluid_twophase::basic::{homogeneous_density, homogeneous_void_fraction};
use ricemath_fluid_twophase::separated::{
    acceleration_pressure_change, homogeneous_acceleration_pressure_change,
};
use ricemath_fluid_twophase::{Error, Phases};

fn phases() -> Phases<f64> {
    Phases::new(1000.0, 1.0, 1e-3, 1e-5).unwrap()
}

#[test]
fn separated_idempotence_and_reversal() {
    let p = phases();
    let value = acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.7, 0.8, p).unwrap();
    let reverse = acceleration_pressure_change(100.0, 0.7, 0.8, p, 0.2, 0.4, p).unwrap();
    assert_eq!(
        acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.2, 0.4, p).unwrap(),
        0.0
    );
    assert_eq!(value.to_bits(), (-reverse).to_bits());
}

#[test]
fn homogeneous_identity() {
    let p = phases();
    for (x_in, x_out) in [(0.1, 0.6), (0.4, 0.9)] {
        let alpha_in = homogeneous_void_fraction(x_in, p).unwrap();
        let alpha_out = homogeneous_void_fraction(x_out, p).unwrap();
        let separated =
            acceleration_pressure_change(300.0, x_in, alpha_in, p, x_out, alpha_out, p).unwrap();
        let homogeneous =
            homogeneous_acceleration_pressure_change(300.0, x_in, p, x_out, p).unwrap();
        assert!((separated - homogeneous).abs() <= 1e-9 * homogeneous.abs().max(1.0));
        assert!(homogeneous_density(x_out, p).unwrap() < homogeneous_density(x_in, p).unwrap());
    }
}

#[test]
fn ordered_errors() {
    let p = phases();
    assert!(matches!(
        acceleration_pressure_change(0.0, 0.2, 0.5, p, 0.3, 0.5, p),
        Err(Error::InvalidInput {
            name: "mass_flux",
            ..
        })
    ));
    assert!(matches!(
        acceleration_pressure_change(1.0, 0.2, 0.0, p, 0.3, 0.5, p),
        Err(Error::InvalidInput {
            name: "alpha_in",
            ..
        })
    ));
}
