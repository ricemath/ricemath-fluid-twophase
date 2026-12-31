//! Fixture replay and algebraic properties of the Chisholm multipliers and gradient.

mod common;

use ricemath_fluid_twophase::chisholm::{
    CHISHOLM_C_TT, CHISHOLM_C_TV, CHISHOLM_C_VT, CHISHOLM_C_VV, chisholm_gas_multiplier,
    chisholm_liquid_multiplier, lockhart_martinelli_gradient, martinelli_parameter,
};
use ricemath_fluid_twophase::{Error, Float};

fn counts(report: common::Report) -> (usize, usize) {
    (report.rows, report.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    [
        counts(common::replay::<T, _>("martinelli_parameter", |a| {
            martinelli_parameter(a[0], a[1])
        })),
        counts(common::replay::<T, _>("chisholm_liquid_multiplier", |a| {
            chisholm_liquid_multiplier(a[0], a[1])
        })),
        counts(common::replay::<T, _>("chisholm_gas_multiplier", |a| {
            chisholm_gas_multiplier(a[0], a[1])
        })),
        counts(common::replay::<T, _>(
            "lockhart_martinelli_gradient",
            |a| lockhart_martinelli_gradient(a[0], a[1], a[2]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(35, 7), (72, 7), (76, 6), (79, 9)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(35, 7), (72, 12), (76, 11), (79, 9)]);
}

#[test]
fn gas_multiplier_equals_scaled_liquid_multiplier() {
    // Route P: gas multiplier equals X squared times the liquid multiplier.
    for martinelli in [1e-3_f64, 0.1, 1.0, 7.0, 1e3] {
        for c in [0.0, 5.0, 20.0] {
            let gas = chisholm_gas_multiplier(martinelli, c).unwrap();
            let scaled =
                martinelli * martinelli * chisholm_liquid_multiplier(martinelli, c).unwrap();
            assert!((gas - scaled).abs() <= 8.0 * f64::EPSILON * gas.abs());
        }
    }
}

#[test]
fn gradient_equals_each_phase_multiplier() {
    // Route P: gradient equals each phase gradient times its multiplier.
    for (dp_liquid, dp_gas) in [(100.0_f64, 400.0), (1e-3, 1e4), (5.0, 5.0)] {
        let martinelli = martinelli_parameter(dp_liquid, dp_gas).unwrap();
        let gradient = lockhart_martinelli_gradient(dp_liquid, dp_gas, 20.0).unwrap();
        let liquid = dp_liquid * chisholm_liquid_multiplier(martinelli, 20.0).unwrap();
        let gas = dp_gas * chisholm_gas_multiplier(martinelli, 20.0).unwrap();
        for expected in [liquid, gas] {
            assert!((gradient - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
        }
    }
}

#[test]
fn gradient_avoids_product_overflow_f32() {
    // Route P: equal gradients give (2 + C) times either gradient.
    let gradient = lockhart_martinelli_gradient(1e30_f32, 1e30, 20.0).unwrap();
    let expected = 2.2e31_f32;
    assert!(gradient.is_finite());
    assert!((gradient - expected).abs() <= 4.0 * f32::EPSILON * expected);
}

#[test]
fn constants_follow_liquid_then_gas_regimes() {
    // Route P: regime constants equal the coefficients stated in spec/chisholm.yaml.
    for (actual, expected) in [
        (CHISHOLM_C_TT, 20.0_f64),
        (CHISHOLM_C_VT, 12.0),
        (CHISHOLM_C_TV, 10.0),
        (CHISHOLM_C_VV, 5.0),
    ] {
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn invalid_inputs_name_the_argument() {
    // Route P: invalid inputs identify their argument.
    assert!(matches!(
        chisholm_liquid_multiplier(0.0_f64, 20.0),
        Err(Error::InvalidInput {
            name: "martinelli",
            ..
        })
    ));
    assert!(matches!(
        martinelli_parameter(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "dp_gas", .. })
    ));
}
