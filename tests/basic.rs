//! Tests of the homogeneous model, the Lockhart-Martinelli parameter and the void fraction
//! from a slip ratio (seed): the replay of every fixture row with the routes O, X and P, and
//! properties.

mod common;

use ricemath_fluid_twophase::basic::{
    homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt, mcadams_viscosity,
    slip_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

/// The rows and the error rows of each function, the same in `values.tsv` and
/// `values_f32.tsv`.
const COUNTS: [(usize, usize); 5] = [(81, 21), (81, 21), (81, 21), (81, 25), (205, 25)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    [
        counts(common::replay::<T, _>("homogeneous_void_fraction", |a| {
            homogeneous_void_fraction(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("homogeneous_density", |a| {
            homogeneous_density(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("mcadams_viscosity", |a| {
            mcadams_viscosity(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("lockhart_martinelli_xtt", |a| {
            lockhart_martinelli_xtt(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("slip_void_fraction", |a| {
            slip_void_fraction(a[0], common::phases(a, 1)?, a[5])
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

/// Route P: the homogeneous density is the void-weighted density at the homogeneous void
/// fraction, and a larger slip ratio gives a smaller void fraction.
#[test]
fn homogeneous_relations() {
    // Route P: the homogeneous density is the void-weighted density at the homogeneous void fraction,
    // and a larger slip ratio gives a smaller void fraction.
    let p = water_steam();
    for x in [1e-6, 0.01, 0.3, 0.9, 0.999] {
        let a = homogeneous_void_fraction(x, p).unwrap();
        let rho = homogeneous_density(x, p).unwrap();
        let weighted = a * p.rho_gas() + (1.0 - a) * p.rho_liquid();
        // 1 - alpha cancels near alpha = 1: the bound is relative to rho_l.
        assert!(
            g_abs::<f64>(weighted - rho) <= 64.0 * f64::EPSILON * p.rho_liquid(),
            "x={x}"
        );
        let s1 = slip_void_fraction(x, p, 1.5).unwrap();
        let s2 = slip_void_fraction(x, p, 3.0).unwrap();
        assert!(s2 < s1 && s1 < a, "x={x}");
    }
}

/// Route P: the `McAdams` viscosity is between the two viscosities, and `Xtt` falls with `x`.
#[test]
fn viscosity_bounds_and_xtt() {
    // Route P: the `McAdams` viscosity is between the two viscosities, and `Xtt` falls with `x`.
    let p = water_steam();
    let mut last = f64::MAX;
    for x in [1e-9, 1e-3, 0.1, 0.5, 0.9, 1.0] {
        let mu = mcadams_viscosity(x, p).unwrap();
        assert!(mu >= p.mu_gas() && mu <= p.mu_liquid(), "x={x}");
        let xtt = lockhart_martinelli_xtt(x, p).unwrap();
        assert!(xtt < last, "x={x}");
        last = xtt;
    }
    assert!(matches!(
        lockhart_martinelli_xtt(0.0, p),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        homogeneous_density(1.5, p),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    // Route P: the f32 functions agree with the f64 functions at f32 inputs.
    let p32 = Phases::new(1260.0_f32, 20.2, 2.4e-4, 1.1e-5).unwrap();
    let p64 = Phases::new(
        f64::from(p32.rho_liquid()),
        f64::from(p32.rho_gas()),
        f64::from(p32.mu_liquid()),
        f64::from(p32.mu_gas()),
    )
    .unwrap();
    for x in [1e-6_f32, 0.05, 0.5, 0.95] {
        let a = lockhart_martinelli_xtt(x, p32).unwrap();
        let b = lockhart_martinelli_xtt(f64::from(x), p64).unwrap();
        assert!(g_abs::<f64>(f64::from(a) - b) <= 64.0 * f64::from(f32::EPSILON) * b);
    }
}

fn g_abs<T: Float>(a: T) -> T {
    a.abs()
}
