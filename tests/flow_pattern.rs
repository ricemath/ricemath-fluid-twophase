//! Flow-pattern maps: Taitel-Dukler regimes and Baker coordinates.
//!
//! No published worked example was readable in the offline run that wrote these tests. The
//! regime inputs below are air and water in a 0.05 m horizontal pipe, chosen far from the
//! transition curves; the expected regime follows from the criteria of the model (the source
//! named in `flow_pattern`, `read: none`). They are NOT published reference points.

use ricemath_fluid_twophase::flow_pattern::{
    FlowPattern, TaitelDuklerInput, baker_coordinates, taitel_dukler_flow_pattern,
};
use ricemath_fluid_twophase::{Error, Phases};

fn input(u_liquid: f64, u_gas: f64) -> TaitelDuklerInput<f64> {
    TaitelDuklerInput {
        phases: Phases::new(1000.0, 1.2, 1e-3, 1.8e-5).unwrap(),
        u_liquid,
        u_gas,
        diameter: 0.05,
        gravity: 9.81,
    }
}

#[test]
fn taitel_dukler_regimes_from_the_model_criteria() {
    let cases = [
        (0.001, 0.5, FlowPattern::StratifiedSmooth),
        (0.005, 8.0, FlowPattern::StratifiedWavy),
        (0.01, 30.0, FlowPattern::Annular),
        (1.0, 1.0, FlowPattern::Intermittent),
        (10.0, 0.5, FlowPattern::DispersedBubble),
    ];
    for (u_liquid, u_gas, expected) in cases {
        let got = taitel_dukler_flow_pattern(input(u_liquid, u_gas));
        assert_eq!(got, Ok(expected), "u_liquid {u_liquid}, u_gas {u_gas}");
    }
}

#[test]
fn taitel_dukler_refuses_invalid_inputs() {
    let good = input(1.0, 1.0);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let cases = [
            (
                "u_liquid",
                TaitelDuklerInput {
                    u_liquid: bad,
                    ..good
                },
            ),
            ("u_gas", TaitelDuklerInput { u_gas: bad, ..good }),
            (
                "diameter",
                TaitelDuklerInput {
                    diameter: bad,
                    ..good
                },
            ),
            (
                "gravity",
                TaitelDuklerInput {
                    gravity: bad,
                    ..good
                },
            ),
        ];
        for (name, case) in cases {
            assert!(matches!(
                taitel_dukler_flow_pattern(case),
                Err(Error::InvalidInput { name: n, .. }) if n == name
            ));
        }
    }
    // A liquid level outside what the type can resolve is an error, not a panic.
    assert!(taitel_dukler_flow_pattern(input(1e300, 1e-300)).is_err());
}

#[test]
fn baker_coordinates_at_the_reference_fluids() {
    // Air and water at the reference state: lambda = 1 and psi = 1 by definition.
    let phases = Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap();
    let point = baker_coordinates(2.0, 500.0, phases, 0.073).unwrap();
    assert!((point.lambda - 1.0).abs() < 1e-14);
    assert!((point.psi - 1.0).abs() < 1e-14);
    assert!((point.abscissa - 250.0).abs() < 1e-10);
    assert!((point.ordinate - 2.0).abs() < 1e-14);
}

#[test]
fn baker_refuses_invalid_inputs() {
    let phases = Phases::new(1000.0_f32, 1.2, 1e-3, 1.8e-5).unwrap();
    for bad in [0.0_f32, -1.0, f32::NAN] {
        assert!(baker_coordinates(bad, 1.0, phases, 0.07).is_err());
        assert!(baker_coordinates(1.0, bad, phases, 0.07).is_err());
        assert!(baker_coordinates(1.0, 1.0, phases, bad).is_err());
    }
}
