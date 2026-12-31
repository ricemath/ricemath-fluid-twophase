//! Replay and property tests for the five flow quantities.

mod common;

use ricemath_fluid_twophase::basic::slip_void_fraction;
use ricemath_fluid_twophase::flow::{
    equilibrium_quality, slip_quality, slip_ratio, superficial_gas_velocity,
    superficial_liquid_velocity,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

const COUNTS: [(usize, usize); 5] = [(144, 24), (144, 24), (34, 10), (81, 25), (64, 24)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    [
        counts(common::replay::<T, _>("superficial_gas_velocity", |a| {
            superficial_gas_velocity(a[0], common::phases(a, 1)?, a[5])
        })),
        counts(common::replay::<T, _>("superficial_liquid_velocity", |a| {
            superficial_liquid_velocity(a[0], common::phases(a, 1)?, a[5])
        })),
        counts(common::replay::<T, _>("equilibrium_quality", |a| {
            equilibrium_quality(a[0], a[1], a[2])
        })),
        counts(common::replay::<T, _>("slip_quality", |a| {
            slip_quality(a[0], common::phases(a, 1)?, a[5])
        })),
        counts(common::replay::<T, _>("slip_ratio", |a| {
            slip_ratio(a[0], a[1], common::phases(a, 2)?)
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

fn water_steam() -> Phases<f64> {
    Phases::new(958.35, 0.5975, 2.82e-4, 1.227e-5).unwrap()
}

/// Given water and steam, inverse slip relations recover quality and slip (route P).
#[test]
fn slip_round_trip() {
    // Route P: slip quality and slip ratio invert slip void fraction.
    // Rounded high-pressure water/steam properties keep alpha away from one,
    // where rounding of the forward relation is amplified by the inverse.
    let p = Phases::new(700.0, 35.0, 8e-5, 2e-5).unwrap();
    for x in [1e-6_f64, 0.1, 0.5, 0.9] {
        for slip in [1.0, 2.5] {
            let alpha = slip_void_fraction(x, p, slip).unwrap();
            let quality = slip_quality(alpha, p, slip).unwrap();
            assert!(
                (quality - x).abs() <= 64.0 * f64::EPSILON * x,
                "x={x}, slip={slip}, quality={quality}"
            );
            if x < 0.9 {
                let recovered = slip_ratio(x, alpha, p).unwrap();
                assert!(
                    (recovered - slip).abs() <= 64.0 * f64::EPSILON * slip,
                    "x={x}, slip={slip}, recovered={recovered}"
                );
            }
        }
    }
}

/// Given near-unit void fractions, inverse error includes forward rounding sensitivity.
#[test]
fn atmospheric_slip_round_trip() {
    // Route P: slip inverses recover the original input with the stated sensitivity bound.
    let p = water_steam();
    for x in [1e-6, 0.1, 0.5, 0.9] {
        for slip in [1.0, 2.5] {
            let alpha = slip_void_fraction(x, p, slip).unwrap();
            // For q(alpha), relative sensitivity is (1 - q) / (1 - alpha);
            // for S(alpha), it is 1 / (1 - alpha). Allow forward rounding
            // as well as the arithmetic of each inverse, without changing
            // the fixture bounds or the well-conditioned 64-epsilon test.
            let quality_bound = 64.0 * f64::EPSILON * x * (1.0 - x) / (1.0 - alpha);
            let quality = slip_quality(alpha, p, slip).unwrap();
            assert!(
                (quality - x).abs() <= quality_bound,
                "x={x}, slip={slip}, alpha={alpha}, quality={quality}"
            );
            if x < 0.9 {
                let slip_bound = 64.0 * f64::EPSILON * slip / (1.0 - alpha);
                let recovered = slip_ratio(x, alpha, p).unwrap();
                assert!(
                    (recovered - slip).abs() <= slip_bound,
                    "x={x}, slip={slip}, alpha={alpha}, recovered={recovered}"
                );
            }
        }
    }
}

/// Given both superficial velocities, their density-weighted sum recovers mass flux.
#[test]
fn mass_flux_balance() {
    // Route P: density-weighted superficial velocities recover the input mass flux.
    let p = water_steam();
    for x in [0.0, 1e-6, 0.1, 0.5, 0.9, 1.0] {
        for mass_flux in [0.0, 1e-20, 1.0, 1000.0, 1e20] {
            let gas = superficial_gas_velocity(x, p, mass_flux).unwrap();
            let liquid = superficial_liquid_velocity(x, p, mass_flux).unwrap();
            let recovered = p.rho_gas() * gas + p.rho_liquid() * liquid;
            assert!((recovered - mass_flux).abs() <= 4.0 * f64::EPSILON * mass_flux);
        }
    }
}

/// Given saturation enthalpies, quality has exact endpoints and is not clamped.
#[test]
fn equilibrium_limits() {
    // Route P: saturation enthalpies give 0 and 1; extrapolated quality is not clamped.
    let h_liquid = 400.0;
    let h_gas = 2600.0;
    assert_eq!(equilibrium_quality(h_liquid, h_liquid, h_gas), Ok(0.0));
    assert_eq!(equilibrium_quality(h_gas, h_liquid, h_gas), Ok(1.0));
    assert!(equilibrium_quality(100.0, h_liquid, h_gas).unwrap() < 0.0);
    assert!(equilibrium_quality(3000.0, h_liquid, h_gas).unwrap() > 1.0);
}

/// Given invalid inputs, checks report the first invalid argument in signature order.
#[test]
fn input_errors() {
    // Route P: invalid inputs identify the first bad argument.
    let p = water_steam();
    assert!(matches!(
        equilibrium_quality(1.0, 2.0, 2.0),
        Err(Error::InvalidInput { name: "h_gas", .. })
    ));
    assert!(matches!(
        equilibrium_quality(f64::NAN, f64::NAN, f64::NAN),
        Err(Error::InvalidInput {
            name: "enthalpy",
            ..
        })
    ));
    assert!(matches!(
        equilibrium_quality(1.0, f64::NAN, f64::NAN),
        Err(Error::InvalidInput {
            name: "h_liquid",
            ..
        })
    ));
    for x in [0.0, 1.0] {
        assert!(matches!(
            slip_ratio(x, 0.5, p),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            slip_ratio(0.5, x, p),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    assert!(matches!(
        superficial_gas_velocity(-1.0, p, -1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        superficial_liquid_velocity(-1.0, p, -1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        slip_quality(-1.0, p, -1.0),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
}
