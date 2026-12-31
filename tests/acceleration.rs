//! Route O/X/P tests for accelerational pressure changes.
//!
//! The replay rows are in `tests/data/acceleration.tsv` (f64) and
//! `tests/data/acceleration_f32.tsv` (f32), made by `tools/oracle/gen_acceleration.py`.

use ricemath_fluid_twophase::basic::{homogeneous_density, homogeneous_void_fraction};
use ricemath_fluid_twophase::separated::{
    acceleration_pressure_change, homogeneous_acceleration_pressure_change,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

const F64_ROWS: &str = include_str!("data/acceleration.tsv");
const F32_ROWS: &str = include_str!("data/acceleration_f32.tsv");

type Call<T> = fn(&[T]) -> Result<T, Error>;

fn pack<T: Float>(a: &[T]) -> Result<Phases<T>, Error> {
    Phases::new(a[0], a[1], a[2], a[3])
}

fn separated<T: Float>(a: &[T]) -> Result<T, Error> {
    acceleration_pressure_change(a[0], a[1], a[2], pack(&a[3..])?, a[7], a[8], pack(&a[9..])?)
}

fn homogeneous<T: Float>(a: &[T]) -> Result<T, Error> {
    homogeneous_acceleration_pressure_change(a[0], a[1], pack(&a[2..])?, a[6], pack(&a[7..])?)
}

fn number(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// Replays the rows of `name`; returns the numbers of rows and of error rows.
fn replay<T: Float>(text: &str, name: &str, f: Call<T>) -> (usize, usize) {
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut errors) = (0, 0);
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
        let Ok(y) = got.map(Float::to_f64) else {
            failures.push(format!("{c:?}: expected a value"));
            continue;
        };
        let (o, scale, k) = (number(c[3]), number(c[5]), number(c[6]));
        let bound = k * eps * scale;
        if (y - o).abs() > bound {
            failures.push(format!("{c:?}: route O: got {y:e}, bound {bound:e}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    (rows, errors)
}

fn replay_all<T: Float>(text: &str) {
    let rows: [(&str, Call<T>, usize); 2] = [
        ("acceleration_pressure_change", separated::<T>, 15),
        (
            "homogeneous_acceleration_pressure_change",
            homogeneous::<T>,
            9,
        ),
    ];
    for (name, f, error_rows) in rows {
        let (n, e) = replay::<T>(text, name, f);
        assert_eq!((n - e, e), (24, error_rows), "{name}");
    }
}

#[test]
fn replay_f64() {
    replay_all::<f64>(F64_ROWS);
}

#[test]
fn replay_f32() {
    replay_all::<f32>(F32_ROWS);
}

fn phases() -> Phases<f64> {
    Phases::new(1000.0, 1.0, 1e-3, 1e-5).unwrap()
}

#[test]
fn separated_idempotence_and_reversal() {
    // Route P: equal states give zero; swapping states reverses pressure change.
    let p = phases();
    let value = acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.7, 0.8, p).unwrap();
    let reverse = acceleration_pressure_change(100.0, 0.7, 0.8, p, 0.2, 0.4, p).unwrap();
    assert_eq!(
        acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.2, 0.4, p).unwrap(),
        0.0
    );
    assert_eq!(value.to_bits(), (-reverse).to_bits());
}

#[test]
fn homogeneous_identity() {
    // Route P: homogeneous alpha makes separated and homogeneous momentum models agree.
    let p = phases();
    for (x_in, x_out) in [(0.1, 0.6), (0.4, 0.9)] {
        let alpha_in = homogeneous_void_fraction(x_in, p).unwrap();
        let alpha_out = homogeneous_void_fraction(x_out, p).unwrap();
        let separated =
            acceleration_pressure_change(300.0, x_in, alpha_in, p, x_out, alpha_out, p).unwrap();
        let homogeneous =
            homogeneous_acceleration_pressure_change(300.0, x_in, p, x_out, p).unwrap();
        assert!((separated - homogeneous).abs() <= 1e-9 * homogeneous.abs().max(1.0));
        assert!(homogeneous_density(x_out, p).unwrap() < homogeneous_density(x_in, p).unwrap());
    }
}

#[test]
fn ordered_errors() {
    // Route P: invalid inputs identify the first bad argument.
    let p = phases();
    assert!(matches!(
        acceleration_pressure_change(0.0, 0.2, 0.5, p, 0.3, 0.5, p),
        Err(Error::InvalidInput {
            name: "mass_flux",
            ..
        })
    ));
    assert!(matches!(
        acceleration_pressure_change(1.0, 0.2, 0.0, p, 0.3, 0.5, p),
        Err(Error::InvalidInput {
            name: "alpha_in",
            ..
        })
    ));
}
