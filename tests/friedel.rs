//! Friedel replay checks and independent limiting and dimensional relations.
mod common;

use ricemath_fluid_twophase::friedel::{
    friedel_multiplier, two_phase_froude_number, two_phase_weber_number,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let multiplier = common::replay::<T, _>("friedel_multiplier", |a| {
        friedel_multiplier(
            a[0],
            common::phases(a, 1)?,
            a[5],
            a[6],
            a[7],
            a[8],
            a[9],
            a[10],
        )
    });
    let froude = common::replay::<T, _>("two_phase_froude_number", |a| {
        two_phase_froude_number(a[0], a[1], a[2], a[3])
    });
    let weber = common::replay::<T, _>("two_phase_weber_number", |a| {
        two_phase_weber_number(a[0], a[1], a[2], a[3])
    });
    [
        (multiplier.rows, multiplier.error_rows),
        (froude.rows, froude.error_rows),
        (weber.rows, weber.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(585, 45), (51, 15), (51, 15)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(585, 45), (51, 17), (51, 17)]);
}

fn water_steam() -> Phases<f64> {
    Phases::new(958.35, 0.5975, 2.82e-4, 1.227e-5).unwrap()
}

fn multiplier(x: f64, phases: Phases<f64>) -> f64 {
    friedel_multiplier(x, phases, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665).unwrap()
}

fn relative(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 8.0 * f64::EPSILON * expected.abs());
}

#[test]
fn single_phase_limits() {
    // Route P: Friedel reduces to the pure liquid and pure gas terms at the ends.
    let phases = water_steam();
    assert_eq!(multiplier(0.0, phases).to_bits(), 1.0_f64.to_bits());
    relative(
        multiplier(1.0, phases),
        (phases.rho_liquid() / phases.rho_gas()) * (0.025 / 0.02),
    );
}

#[test]
fn equal_viscosities_remove_interaction() {
    // Route P: equal viscosities remove the interaction term, leaving E.
    let phases = Phases::new(958.35, 0.5975, 2.82e-4, 2.82e-4).unwrap();
    for x in [0.1, 0.5] {
        let expected = (1.0 - x) * (1.0 - x)
            + x * x * (phases.rho_liquid() / phases.rho_gas()) * (0.025 / 0.02);
        relative(multiplier(x, phases), expected);
    }
}

#[test]
fn dimensionless_number_definitions() {
    // Route P: Froude and Weber equal their defining dimensionless ratios.
    let mass_flux = 500.0_f64;
    let density = 50.0;
    let diameter = 0.05;
    let g = 9.80665;
    let sigma = 0.0589;
    relative(
        two_phase_froude_number(mass_flux, density, diameter, g).unwrap(),
        mass_flux * mass_flux / (g * diameter * density * density),
    );
    relative(
        two_phase_weber_number(mass_flux, density, diameter, sigma).unwrap(),
        mass_flux * mass_flux * diameter / (sigma * density),
    );
    assert_eq!(two_phase_froude_number(0.0, density, diameter, g), Ok(0.0));
    assert_eq!(
        two_phase_weber_number(0.0, density, diameter, sigma),
        Ok(0.0)
    );
}

#[test]
fn multiplier_rises_to_half_quality() {
    // Route P: Friedel rises with quality on this interval.
    let phases = water_steam();
    let mut last = multiplier(0.0, phases);
    for x in [0.001, 0.01, 0.1, 0.3, 0.5] {
        let next = multiplier(x, phases);
        assert!(next > last, "x={x}");
        last = next;
    }
}

#[test]
fn invalid_geometry_and_flux() {
    // Route P: invalid geometry and flux identify their arguments.
    for (mass_flux, diameter, name) in [(500.0, 0.0, "diameter"), (-1.0, 0.05, "mass_flux")] {
        let results = [
            friedel_multiplier(
                0.5,
                water_steam(),
                0.0589,
                mass_flux,
                diameter,
                0.02,
                0.025,
                9.80665,
            ),
            two_phase_froude_number(mass_flux, 50.0, diameter, 9.80665),
            two_phase_weber_number(mass_flux, 50.0, diameter, 0.0589),
        ];
        for result in results {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name)
            );
        }
    }
}
