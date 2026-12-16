//! Beggs-Brill holdup and gradient, and the Payne variant.
//!
//! No published worked example was readable in the offline run that wrote these tests. The
//! reference values are computed here by a second arrangement (sums of logarithms) of the
//! commonly quoted correlation (Beggs and Brill 1973, `read: none`). They check the code
//! against that form, NOT against a published example.

use ricemath_fluid_twophase::beggs_brill::{
    BeggsBrillInput, BeggsBrillRegime, beggs_brill_gradient, beggs_brill_holdup,
    beggs_brill_payne_gradient, beggs_brill_payne_holdup,
};
use ricemath_fluid_twophase::{Error, Phases};

fn input(u_liquid: f64, u_gas: f64, inclination: f64) -> BeggsBrillInput<f64> {
    BeggsBrillInput {
        phases: Phases::new(1000.0, 1.2, 1e-3, 1.8e-5).unwrap(),
        sigma: 0.072,
        u_liquid,
        u_gas,
        diameter: 0.05,
        inclination,
        gravity: 9.81,
    }
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-12 * want.abs(), "{got} {want}");
}

/// `(ln lambda, ln Fr)` of an input.
fn logs(i: BeggsBrillInput<f64>) -> (f64, f64) {
    let u = i.u_liquid + i.u_gas;
    (
        i.u_liquid.ln() - u.ln(),
        2.0 * u.ln() - (i.gravity * i.diameter).ln(),
    )
}

#[test]
fn horizontal_holdup_of_each_regime() {
    let cases = [
        (
            0.02,
            0.5,
            BeggsBrillRegime::Segregated,
            0.98_f64,
            0.4846,
            0.0868,
        ),
        (
            0.5,
            1.5,
            BeggsBrillRegime::Intermittent,
            0.845,
            0.5351,
            0.0173,
        ),
        (
            5.0,
            1.0,
            BeggsBrillRegime::Distributed,
            1.065,
            0.5824,
            0.0609,
        ),
    ];
    for (u_liquid, u_gas, regime, a, b, c) in cases {
        let i = input(u_liquid, u_gas, 0.0);
        let (ln_lambda, ln_froude) = logs(i);
        let got = beggs_brill_holdup(i).unwrap();
        assert_eq!(got.regime, regime);
        let want = (a.ln() + b * ln_lambda - c * ln_froude).exp();
        close(got.holdup, want.max(ln_lambda.exp()));
        assert_eq!(beggs_brill_payne_holdup(i).unwrap(), got);
    }
    let got = beggs_brill_holdup(input(0.05, 1.0, 0.0)).unwrap();
    assert_eq!(got.regime, BeggsBrillRegime::Transition);
}

#[test]
fn uphill_intermittent_holdup_and_gradient() {
    let i = input(0.5, 1.5, 0.3);
    let (ln_lambda, ln_froude) = logs(i);
    let lambda = ln_lambda.exp();
    let flat = (0.845_f64.ln() + 0.5351 * ln_lambda - 0.0173 * ln_froude).exp();
    let ln_velocity_number = 0.5_f64.ln() + 0.25 * (1000.0_f64 / (9.81 * 0.072)).ln();
    let coefficient = (1.0 - lambda)
        * (2.96_f64.ln() + 0.305 * ln_lambda - 0.4473 * ln_velocity_number + 0.0978 * ln_froude);
    let s = (1.8_f64 * 0.3).sin();
    let holdup = flat * (1.0 + coefficient.max(0.0) * (s - 0.333 * s * s * s));
    close(beggs_brill_holdup(i).unwrap().holdup, holdup);
    close(beggs_brill_payne_holdup(i).unwrap().holdup, 0.924 * holdup);

    let (darcy_f, pressure) = (0.02, 5e5);
    let got = beggs_brill_gradient(i, darcy_f, pressure).unwrap();
    let rho_no_slip = 1000.0 * lambda + 1.2 * (1.0 - lambda);
    let rho_slip = 1000.0 * holdup + 1.2 * (1.0 - holdup);
    let ln_y = ln_lambda - 2.0 * holdup.ln();
    let y = ln_y.exp();
    let exponent = if y > 1.0 && y < 1.2 {
        (2.2 * y - 1.2).ln()
    } else {
        ln_y / (-0.0523 + 3.182 * ln_y - 0.8725 * ln_y.powi(2) + 0.01853 * ln_y.powi(4))
    };
    let friction = darcy_f * exponent.exp() * rho_no_slip * 4.0 / (2.0 * 0.05);
    let gravity = rho_slip * 9.81 * 0.3_f64.sin();
    close(got.friction, friction);
    close(got.gravity, gravity);
    close(
        got.total,
        (friction + gravity) / (1.0 - 2.0 * 1.5 * rho_slip / pressure),
    );
    let payne = beggs_brill_payne_gradient(i, darcy_f, pressure).unwrap();
    assert!(payne.gravity < got.gravity);
}

#[test]
fn downhill_payne_factor() {
    let i = input(0.5, 1.5, -0.3);
    let plain = beggs_brill_holdup(i).unwrap().holdup;
    close(beggs_brill_payne_holdup(i).unwrap().holdup, 0.685 * plain);
}

#[test]
fn refuses_invalid_inputs() {
    let good = input(0.5, 1.5, 0.0);
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        for case in [
            BeggsBrillInput { sigma: bad, ..good },
            BeggsBrillInput {
                u_liquid: bad,
                ..good
            },
            BeggsBrillInput { u_gas: bad, ..good },
            BeggsBrillInput {
                diameter: bad,
                ..good
            },
            BeggsBrillInput {
                gravity: bad,
                ..good
            },
        ] {
            assert!(beggs_brill_holdup(case).is_err());
            assert!(beggs_brill_payne_holdup(case).is_err());
        }
        assert!(beggs_brill_gradient(good, bad, 5e5).is_err());
        assert!(beggs_brill_payne_gradient(good, 0.02, bad).is_err());
    }
    assert!(matches!(
        beggs_brill_holdup(input(0.5, 1.5, 2.0)),
        Err(Error::InvalidInput {
            name: "inclination",
            ..
        })
    ));
    // The acceleration term reaches 1: no finite gradient.
    assert!(matches!(
        beggs_brill_gradient(good, 0.02, 1.0),
        Err(Error::NoValue { .. })
    ));
}
