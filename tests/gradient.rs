//! Replay and route P tests of the single-phase friction gradient and the
//! Muller-Steinhagen-Heck gradient.

mod common;

use ricemath_fluid_twophase::gradient::{friction_gradient, muller_steinhagen_heck_gradient};
use ricemath_fluid_twophase::{Error, Float};

/// Rows and error rows, the same in `values.tsv` and `values_f32.tsv`:
/// `friction_gradient`, then `muller_steinhagen_heck_gradient`.
const COUNTS: [(usize, usize); 2] = [(45, 15), (104, 9)];

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let friction = common::replay::<T, _>("friction_gradient", |a| {
        friction_gradient(a[0], a[1], a[2], a[3])
    });
    let msh = common::replay::<T, _>("muller_steinhagen_heck_gradient", |a| {
        muller_steinhagen_heck_gradient(a[0], a[1], a[2])
    });
    [
        (friction.rows, friction.error_rows),
        (msh.rows, msh.error_rows),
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

/// Route P: the gradient is the liquid-only value at `x = 0` and the gas-only value at `x = 1`.
#[test]
fn msh_single_phase_ends() {
    // Route P: the gradient is the liquid-only value at `x = 0` and the gas-only value at `x = 1`.
    for (a, b) in [(100.0, 2000.0), (0.0, 1.0)] {
        assert_eq!(muller_steinhagen_heck_gradient(0.0, a, b), Ok(a));
        assert_eq!(muller_steinhagen_heck_gradient(1.0, a, b), Ok(b));
    }
}

/// Route P: equal single-phase gradients give `a * ((1 - x).cbrt() + x^3)`.
#[test]
fn msh_equal_single_phase_gradients() {
    // Route P: equal single-phase gradients give `a * ((1 - x).cbrt() + x^3)`.
    let a = 250.0_f64;
    for x in [0.2_f64, 0.45, 0.7] {
        let got = muller_steinhagen_heck_gradient(x, a, a).unwrap();
        let expect = a * ((1.0 - x).cbrt() + x * x * x);
        assert!(
            common::close(got, expect, 8.0),
            "x={x} got={got:e} expect={expect:e}"
        );
    }
}

/// Route P: `f G^2 / (2 D rho)`, and a mass flux of 0 gives 0.
#[test]
fn friction_darcy_form_and_zero_flux() {
    // Route P: `f G^2 / (2 D rho)`, and a mass flux of 0 gives 0.
    let got = friction_gradient(0.02, 300.0, 0.05, 958.35).unwrap();
    let expect = 0.02 * 300.0 * 300.0 / (2.0 * 0.05 * 958.35);
    assert!(
        common::close(got, expect, 4.0),
        "got={got:e} expect={expect:e}"
    );
    assert_eq!(friction_gradient(0.02, 0.0, 0.05, 958.35), Ok(0.0));
}

/// Route P: a large mass flux stays finite in `f32` (the square of `G` is not formed first).
#[test]
fn friction_f32_large_mass_flux_is_finite() {
    // Route P: a large mass flux stays finite in `f32` (the square of `G` is not formed first).
    let y = friction_gradient(0.02_f32, 1e18, 0.01, 1000.0).unwrap();
    assert!(y.is_finite());
}

/// Route P: a quality above 1 names `x`; a Darcy factor of 0 names `darcy_f`.
#[test]
fn rejected_inputs_name_the_argument() {
    // Route P: a quality above 1 names `x`; a Darcy factor of 0 names `darcy_f`.
    assert!(matches!(
        muller_steinhagen_heck_gradient(1.5, 1.0, 1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        friction_gradient(0.0, 300.0, 0.05, 958.35),
        Err(Error::InvalidInput {
            name: "darcy_f",
            ..
        })
    ));
}
