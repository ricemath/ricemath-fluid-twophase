//! Replay and route P tests for the drift-flux and Rouhani-Axelsson void fractions.

mod common;

use ricemath_fluid_twophase::basic::homogeneous_void_fraction;
use ricemath_fluid_twophase::void_drift::{
    drift_flux_void_fraction, rouhani_axelsson_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("drift_flux_void_fraction", |a| {
        drift_flux_void_fraction(a[0], common::phases(a, 1)?, a[5], a[6], a[7])
    });
    assert_eq!((r.rows, r.error_rows), (211, 31));
    let r = common::replay::<T, _>("rouhani_axelsson_void_fraction", |a| {
        rouhani_axelsson_void_fraction(a[0], common::phases(a, 1)?, a[5], a[6], a[7])
    });
    assert_eq!((r.rows, r.error_rows), (213, 33));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn homogeneous_limit() {
    // Route P: zero drift and c0 = 1 give the homogeneous void fraction.
    let p = Phases::new(1260.0_f64, 20.2, 2.4e-4, 1.1e-5).unwrap();
    for x in [1e-6, 0.1, 0.5, 0.99] {
        let alpha = drift_flux_void_fraction(x, p, 300.0, 1.0, 0.0).unwrap();
        let homogeneous = homogeneous_void_fraction(x, p).unwrap();
        assert!(common::close(alpha, homogeneous, 8.0), "x={x}");
    }
}

#[test]
fn larger_drift_velocity_reduces_void_fraction() {
    // Route P: increasing drift reduces the gas area fraction.
    let p = Phases::new(1260.0_f64, 20.2, 2.4e-4, 1.1e-5).unwrap();
    let mut previous = drift_flux_void_fraction(0.3, p, 300.0, 1.0, 0.0).unwrap();
    for drift_velocity in [0.1, 0.5, 2.0] {
        let alpha = drift_flux_void_fraction(0.3, p, 300.0, 1.0, drift_velocity).unwrap();
        assert!(alpha < previous, "drift_velocity={drift_velocity}");
        previous = alpha;
    }
}

#[test]
fn rouhani_axelsson_limits_and_mass_flux() {
    // Route P: pure phases give 0 and 1; void fraction rises with mass flux.
    let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
    let liquid = rouhani_axelsson_void_fraction(0.0, p, 0.0589, 300.0, 9.80665).unwrap();
    assert_eq!(liquid.to_bits(), 0.0_f64.to_bits());
    let gas = rouhani_axelsson_void_fraction(1.0, p, 0.0589, 300.0, 9.80665).unwrap();
    assert!(common::close(gas, 1.0, 4.0));
    let mut previous = 0.0;
    for mass_flux in [50.0, 300.0, 2000.0] {
        let alpha = rouhani_axelsson_void_fraction(0.2, p, 0.0589, mass_flux, 9.80665).unwrap();
        assert!(alpha > previous && alpha < 1.0, "mass_flux={mass_flux}");
        previous = alpha;
    }
}

#[test]
fn invalid_inputs_and_check_order() {
    // Route P: invalid inputs identify the first bad argument.
    let p = Phases::new(1260.0_f64, 20.2, 2.4e-4, 1.1e-5).unwrap();
    for (x, mass_flux, c0, drift_velocity, name) in [
        (0.3, 300.0, 0.9, 0.0, "c0"),
        (0.3, 0.0, 1.0, 0.0, "mass_flux"),
        (f64::NAN, 0.0, 0.9, -1.0, "x"),
        (0.3, 0.0, 0.9, -1.0, "mass_flux"),
        (0.3, 300.0, 0.9, -1.0, "c0"),
        (0.3, 300.0, 1.0, -1.0, "drift_velocity"),
    ] {
        assert!(matches!(
            drift_flux_void_fraction(x, p, mass_flux, c0, drift_velocity),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
    for (x, sigma, mass_flux, g, name) in [
        (f64::NAN, 0.0, 0.0, 0.0, "x"),
        (0.3, 0.0, 0.0, 0.0, "sigma"),
        (0.3, 0.0589, 0.0, 0.0, "mass_flux"),
        (0.3, 0.0589, 300.0, 0.0, "g"),
    ] {
        assert!(matches!(
            rouhani_axelsson_void_fraction(x, p, sigma, mass_flux, g),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
}

#[test]
fn f32_agrees_with_f64() {
    // Route P: cross-precision comparison at identical rounded inputs, not an oracle.
    let p32 = Phases::new(1260.0_f32, 20.2, 2.4e-4, 1.1e-5).unwrap();
    let p64 = Phases::new(
        f64::from(p32.rho_liquid()),
        f64::from(p32.rho_gas()),
        f64::from(p32.mu_liquid()),
        f64::from(p32.mu_gas()),
    )
    .unwrap();
    for x in [1e-6_f32, 0.1, 0.5, 0.99] {
        let drift32 = drift_flux_void_fraction(x, p32, 300.0, 1.2, 0.5).unwrap();
        let drift64 =
            drift_flux_void_fraction(f64::from(x), p64, 300.0, f64::from(1.2_f32), 0.5).unwrap();
        let rouhani32 = rouhani_axelsson_void_fraction(x, p32, 0.0589, 300.0, 9.80665).unwrap();
        let rouhani64 = rouhani_axelsson_void_fraction(
            f64::from(x),
            p64,
            f64::from(0.0589_f32),
            300.0,
            f64::from(9.80665_f32),
        )
        .unwrap();
        for (single, double) in [(drift32, drift64), (rouhani32, rouhani64)] {
            assert!((f64::from(single) - double).abs() <= 8.0 * f64::from(f32::EPSILON) * double);
        }
    }
}
