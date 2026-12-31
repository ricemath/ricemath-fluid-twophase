//! Replay and property checks for drift-flux quality and total superficial velocity.

use ricemath_fluid_twophase::basic::homogeneous_density;
use ricemath_fluid_twophase::flow::{drift_flux_quality, total_superficial_velocity};
use ricemath_fluid_twophase::void_drift::drift_flux_void_fraction;
use ricemath_fluid_twophase::{Error, Float, Phases};

const F64_ROWS: &str = include_str!("data/flow_2.tsv");
const F32_ROWS: &str = include_str!("data/flow_2_f32.tsv");

type Call<T> = fn(&[T]) -> Result<T, Error>;

fn quality<T: Float>(a: &[T]) -> Result<T, Error> {
    drift_flux_quality(a[0], Phases::new(a[1], a[2], a[3], a[4])?, a[5], a[6], a[7])
}

fn velocity<T: Float>(a: &[T]) -> Result<T, Error> {
    total_superficial_velocity(a[0], Phases::new(a[1], a[2], a[3], a[4])?, a[5])
}

fn number(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn replay<T: Float>(text: &str, name: &str, f: Call<T>, expected: (usize, usize)) {
    let mut rows = 0;
    let mut errors = 0;
    let mut failures = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "bad row {line:?}");
        if c[0] != name {
            continue;
        }
        rows += 1;
        let a: Vec<T> = c[1].split(' ').map(|v| T::from_f64(number(v))).collect();
        let got = f(&a);
        if let Some(want) = c[2].strip_prefix("InvalidInput:") {
            errors += 1;
            if !matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want) {
                failures.push(format!("{c:?}: expected InvalidInput {want}, got {got:?}"));
            }
            continue;
        }
        if c[2] == "NoValue" {
            errors += 1;
            if !matches!(got, Err(Error::NoValue { .. })) {
                failures.push(format!("{c:?}: expected NoValue, got {got:?}"));
            }
            continue;
        }
        if name == "drift_flux_quality" && number(c[3]) > 1.0 {
            errors += 1;
            if !matches!(got, Err(Error::NoValue { .. })) {
                failures.push(format!(
                    "{c:?}: expected NoValue for out-of-domain oracle value, got {got:?}"
                ));
            }
            continue;
        }
        let Ok(y) = got.map(Float::to_f64) else {
            failures.push(format!("{c:?}: expected a value"));
            continue;
        };
        let bound = number(c[6]) * T::EPSILON.to_f64() * number(c[5]);
        if (y - number(c[3])).abs() > bound {
            failures.push(format!("{c:?}: route O: got {y:e}, bound {bound:e}"));
        }
        if c[7] != "-" && (y - number(c[7])).abs() > bound + (number(c[7]) - number(c[3])).abs() {
            failures.push(format!("{c:?}: route X: got {y:e}"));
        }
    }
    assert_eq!((rows, errors), expected, "{name}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn replay_all<T: Float>(text: &str) {
    let quality_errors = if T::MANTISSA_DIGITS == 24 { 43 } else { 42 };
    replay::<T>(
        text,
        "drift_flux_quality",
        quality::<T>,
        (134, quality_errors),
    );
    replay::<T>(text, "total_superficial_velocity", velocity::<T>, (26, 6));
}

#[test]
fn replay_f64() {
    replay_all::<f64>(F64_ROWS);
}

#[test]
fn replay_f32() {
    replay_all::<f32>(F32_ROWS);
}

fn properties<T: Float>() {
    let phases = Phases::new(
        T::from_f64(1000.0),
        T::from_f64(2.0),
        T::from_f64(1e-3),
        T::from_f64(1e-5),
    )
    .unwrap();
    let g = T::from_f64(300.0);
    assert_eq!(
        drift_flux_quality(T::ZERO, phases, g, T::ONE, T::ZERO)
            .unwrap()
            .to_f64(),
        0.0
    );
    for x in [0.1, 0.5, 0.9].map(T::from_f64) {
        let alpha = drift_flux_void_fraction(x, phases, g, T::ONE, T::ZERO).unwrap();
        let inv = drift_flux_quality(alpha, phases, g, T::ONE, T::ZERO).unwrap();
        let rel = (inv.to_f64() - x.to_f64()).abs() / x.to_f64();
        assert!(rel <= 256.0 * T::EPSILON.to_f64(), "round trip: {rel:e}");
    }
    let alpha = T::from_f64(0.3);
    let slip = ricemath_fluid_twophase::flow::slip_quality(alpha, phases, T::ONE).unwrap();
    let drift = drift_flux_quality(alpha, phases, g, T::ONE, T::ZERO).unwrap();
    assert!((slip.to_f64() - drift.to_f64()).abs() <= 4.0 * T::EPSILON.to_f64());
    let x = T::from_f64(0.37);
    let j = total_superficial_velocity(x, phases, g).unwrap();
    let rho = homogeneous_density(x, phases).unwrap();
    assert!(
        (j.to_f64() - (g / rho).to_f64()).abs()
            <= 8.0 * T::EPSILON.to_f64() * (g / rho).to_f64().abs()
    );
}

#[test]
fn route_p_f64() {
    // Route P: the named property helper checks limits and relations, independently of replay.
    properties::<f64>();
}

#[test]
fn route_p_f32() {
    // Route P: the named property helper checks limits and relations, independently of replay.
    properties::<f32>();
}
