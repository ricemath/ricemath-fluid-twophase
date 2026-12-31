//! Replay and property tests for the separated-flow quantities.
mod common;

use ricemath_fluid_twophase::basic;
use ricemath_fluid_twophase::separated::{
    gas_velocity, hydrostatic_gradient, liquid_velocity, momentum_density, void_weighted_density,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

const COUNTS: [(usize, usize); 5] = [(49, 21), (144, 24), (168, 28), (147, 27), (147, 27)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    [
        counts(common::replay::<T, _>("void_weighted_density", |a| {
            void_weighted_density(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("momentum_density", |a| {
            momentum_density(a[0], a[1], common::phases(a, 2)?)
        })),
        counts(common::replay::<T, _>("hydrostatic_gradient", |a| {
            hydrostatic_gradient(a[0], common::phases(a, 1)?, a[5], a[6])
        })),
        counts(common::replay::<T, _>("gas_velocity", |a| {
            gas_velocity(a[0], a[1], common::phases(a, 2)?, a[6])
        })),
        counts(common::replay::<T, _>("liquid_velocity", |a| {
            liquid_velocity(a[0], a[1], common::phases(a, 2)?, a[6])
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

fn phases() -> Phases<f64> {
    Phases::new(1260.0, 20.2, 2.4e-4, 1.1e-5).unwrap()
}

/// Route P: homogeneous void fraction gives homogeneous density and equal velocities.
#[test]
fn homogeneous_relations() {
    // Route P: homogeneous void fraction gives homogeneous density and equal velocities.
    let p = phases();
    for x in [0.01, 0.3, 0.8] {
        let alpha = basic::homogeneous_void_fraction(x, p).unwrap();
        let rho = basic::homogeneous_density(x, p).unwrap();
        let momentum = momentum_density(x, alpha, p).unwrap();
        assert!((momentum - rho).abs() <= 64.0 * f64::EPSILON * rho, "x={x}");
        let gas = gas_velocity(x, alpha, p, 300.0).unwrap();
        let liquid = liquid_velocity(x, alpha, p, 300.0).unwrap();
        assert!((gas - liquid).abs() <= 64.0 * f64::EPSILON * gas, "x={x}");
    }
}

/// Route P: pure-phase limits are exact; the hydrostatic gradient changes sign with angle.
#[test]
fn density_limits_and_hydrostatic_symmetry() {
    // Route P: pure-phase limits are exact; the hydrostatic gradient changes sign with angle.
    let p = phases();
    assert_eq!(
        void_weighted_density(0.0, p).unwrap().to_bits(),
        p.rho_liquid().to_bits()
    );
    assert_eq!(
        void_weighted_density(1.0, p).unwrap().to_bits(),
        p.rho_gas().to_bits()
    );
    for alpha in [0.0, 0.5, 1.0] {
        assert_eq!(
            hydrostatic_gradient(alpha, p, 9.8, 0.0).unwrap().to_bits(),
            0
        );
        let upward = hydrostatic_gradient(alpha, p, 9.8, 1.0).unwrap();
        let downward = hydrostatic_gradient(alpha, p, 9.8, -1.0).unwrap();
        assert_eq!(downward.to_bits(), (-upward).to_bits());
    }
}

/// Route P: invalid area fractions and angles name the failing input.
#[test]
fn invalid_inputs() {
    // Route P: invalid area fractions and angles name the failing input.
    let p = phases();
    assert!(matches!(
        momentum_density(0.3, 0.0, p),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert!(matches!(
        hydrostatic_gradient(0.5, p, 9.8, 1.5),
        Err(Error::InvalidInput {
            name: "sin_angle",
            ..
        })
    ));
}
