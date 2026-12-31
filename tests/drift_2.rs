//! Replay (routes O and X) and route P tests for the drift-flux void fractions of
//! Gregory-Scott, Nicklin-Wilkes-Davidson, Dix and Rouhani-Axelsson II.
//!
//! The rows are in `tests/data/drift_2.tsv` (f64) and `tests/data/drift_2_f32.tsv` (f32),
//! made by `tools/oracle/gen_drift_2.py`.

use ricemath_fluid_twophase::basic::homogeneous_void_fraction;
use ricemath_fluid_twophase::void_drift::{
    dix_void_fraction, drift_flux_void_fraction, gregory_scott_void_fraction,
    nicklin_wilkes_davidson_void_fraction, rouhani_axelsson_2_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

const F64_ROWS: &str = include_str!("data/drift_2.tsv");
const F32_ROWS: &str = include_str!("data/drift_2_f32.tsv");

type Call<T> = fn(&[T]) -> Result<T, Error>;

fn phases<T: Float>(a: &[T]) -> Result<Phases<T>, Error> {
    Phases::new(a[1], a[2], a[3], a[4])
}

fn gregory_scott<T: Float>(a: &[T]) -> Result<T, Error> {
    gregory_scott_void_fraction(a[0], phases(a)?)
}

fn nwd<T: Float>(a: &[T]) -> Result<T, Error> {
    nicklin_wilkes_davidson_void_fraction(a[0], phases(a)?, a[5], a[6], a[7])
}

fn dix<T: Float>(a: &[T]) -> Result<T, Error> {
    dix_void_fraction(a[0], phases(a)?, a[5], a[6], a[7])
}

fn rouhani_2<T: Float>(a: &[T]) -> Result<T, Error> {
    rouhani_axelsson_2_void_fraction(a[0], phases(a)?, a[5], a[6], a[7], a[8])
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
        if c[7] != "-" && (y - number(c[7])).abs() > bound + (number(c[7]) - o).abs() {
            failures.push(format!("{c:?}: route X: got {y:e}"));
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
    let rows: [(&str, Call<T>, usize); 4] = [
        ("gregory_scott_void_fraction", gregory_scott::<T>, 21),
        ("nicklin_wilkes_davidson_void_fraction", nwd::<T>, 33),
        ("dix_void_fraction", dix::<T>, 33),
        ("rouhani_axelsson_2_void_fraction", rouhani_2::<T>, 37),
    ];
    for (name, f, error_rows) in rows {
        let (n, e) = replay::<T>(text, name, f);
        assert_eq!((n - e, e), (26, error_rows), "{name}");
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

fn p_checks<T: Float>() {
    let sets = [
        (958.35, 0.5975, 2.82e-4, 1.227e-5, 0.0589),
        (1260.0, 20.2, 2.4e-4, 1.1e-5, 0.0087),
    ];
    for (rl, rg, ml, mg, sigma) in sets {
        let [rl, rg, ml, mg, sigma] = [rl, rg, ml, mg, sigma].map(T::from_f64);
        let p = Phases::new(rl, rg, ml, mg).unwrap();
        let (g, d, gm) = (T::from_f64(9.80665), T::from_f64(0.05), T::from_f64(300.0));
        for x in [0.0, 1e-6, 0.01, 0.1, 0.3, 0.5, 0.9, 0.99, 1.0].map(T::from_f64) {
            let hom = homogeneous_void_fraction(x, p).unwrap();
            let gs = gregory_scott_void_fraction(x, p).unwrap();
            let flux = drift_flux_void_fraction(x, p, gm, T::from_f64(1.19), T::ZERO).unwrap();
            assert_eq!(gs.to_f64(), flux.to_f64(), "gs = drift flux, x={x:?}");
            let others = [
                nicklin_wilkes_davidson_void_fraction(x, p, gm, d, g).unwrap(),
                rouhani_axelsson_2_void_fraction(x, p, sigma, gm, d, g).unwrap(),
            ];
            for alpha in [gs, others[0], others[1]] {
                let a = alpha.to_f64();
                assert!((0.0..=hom.to_f64() * (1.0 + 4.0 * T::EPSILON.to_f64())).contains(&a));
            }
            let dix = dix_void_fraction(x, p, sigma, gm, g).unwrap().to_f64();
            assert!((0.0..=1.0 + 4.0 * T::EPSILON.to_f64()).contains(&dix));
        }
        let zero = T::ZERO;
        assert_eq!(gregory_scott_void_fraction(zero, p).unwrap().to_f64(), 0.0);
        assert_eq!(
            nicklin_wilkes_davidson_void_fraction(zero, p, gm, d, g)
                .unwrap()
                .to_f64(),
            0.0
        );
        assert_eq!(
            dix_void_fraction(zero, p, sigma, gm, g).unwrap().to_f64(),
            0.0
        );
        assert_eq!(
            rouhani_axelsson_2_void_fraction(zero, p, sigma, gm, d, g)
                .unwrap()
                .to_f64(),
            0.0
        );
    }
}

#[test]
fn route_p_f64() {
    // Route P: the named property helper checks limits and relations, independently of replay.
    p_checks::<f64>();
}

#[test]
fn route_p_f32() {
    // Route P: the named property helper checks limits and relations, independently of replay.
    p_checks::<f32>();
}
