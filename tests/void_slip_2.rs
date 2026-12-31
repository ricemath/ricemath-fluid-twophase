//! Replay and route P tests of the void fractions of Fauske, Huq-Loth and Baroczy, from
//! `tests/data/void_slip_2.tsv` and its `_f32` twin (own reader; columns as `values.tsv`).

use ricemath_fluid_twophase::basic::slip_void_fraction;
use ricemath_fluid_twophase::void_slip::{
    baroczy_void_fraction, fauske_void_fraction, huq_loth_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

type Func<T> = fn(T, Phases<T>) -> Result<T, Error>;

/// Value rows and error rows of each function in each file.
const COUNTS: (usize, usize) = (32, 3);

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// `err <= bound`, false for NaN.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// Replays one function over its rows; returns (value rows, error rows, route X rows).
fn replay<T: Float>(text: &str, name: &str, f: Func<T>) -> (usize, usize, usize) {
    let eps = T::EPSILON.to_f64();
    let mut counts = (0, 0, 0);
    let mut fails = Vec::new();
    let mut last: Option<(String, f64, f64)> = None;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "bad row {line:?}");
        if c[0] != name {
            continue;
        }
        let a: Vec<T> = c[1].split(' ').map(|v| T::from_f64(num(v))).collect();
        let got = Phases::new(a[1], a[2], a[3], a[4]).and_then(|p| f(a[0], p));
        if c[2] != "-" {
            counts.1 += 1;
            let want = c[2].strip_prefix("InvalidInput:").unwrap_or("");
            if !matches!(&got, Err(Error::InvalidInput { name: n, .. }) if *n == want) {
                fails.push(format!("{line}: got {got:?}"));
            }
            continue;
        }
        counts.0 += 1;
        let y = got.map_or(f64::NAN, Float::to_f64);
        let (o, scale, k) = (num(c[3]), num(c[5]), num(c[6]));
        let bound = k * eps * scale;
        if !within((y - o).abs(), bound) {
            fails.push(format!("route O {line}: got {y:e}"));
        }
        if c[7] != "-" {
            counts.2 += 1;
            let x = num(c[7]);
            if !within((y - x).abs(), bound + (x - o).abs()) {
                fails.push(format!("route X {line}: got {y:e}"));
            }
        }
        if c[8] == "up" {
            let key = c[1].split_once(' ').map_or("", |(_, r)| r).to_string();
            if let Some((pk, py, pb)) = &last {
                if *pk == key && !within(py - y, 2.0 * bound.max(*pb)) {
                    fails.push(format!("route P {line}: {py:e} then {y:e}"));
                }
            }
            last = Some((key, y, bound));
        }
    }
    assert!(
        fails.is_empty(),
        "{name}: {} failed rows:\n{}",
        fails.len(),
        fails.join("\n")
    );
    counts
}

fn replay_all<T: Float>(file: &str) -> [(usize, usize); 3] {
    let funcs: [(&str, Func<T>); 3] = [
        ("fauske_void_fraction", fauske_void_fraction),
        ("huq_loth_void_fraction", huq_loth_void_fraction),
        ("baroczy_void_fraction", baroczy_void_fraction),
    ];
    funcs.map(|(name, f)| {
        let (rows, errors, x_rows) = replay::<T>(file, name, f);
        assert!(x_rows > 0, "{name}: no route X rows");
        (rows, errors)
    })
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(include_str!("data/void_slip_2.tsv")),
        [COUNTS; 3]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(include_str!("data/void_slip_2_f32.tsv")),
        [COUNTS; 3]
    );
}

fn steam() -> Phases<f64> {
    Phases::new(958.35, 0.5975, 2.82e-4, 1.227e-5).unwrap()
}

const QUALITIES: [f64; 9] = [0.0, 1e-30, 1e-9, 0.01, 0.3, 0.5, 0.9, 0.999, 1.0];

/// Route P: alpha(0) = 0, alpha(1) = 1 and the result is in [0, 1], in f64 and f32.
#[test]
fn route_p_ends_and_range() {
    // Route P: alpha(0) = 0, alpha(1) = 1 and the result is in [0, 1], in f64 and f32.
    let funcs: [Func<f64>; 3] = [
        fauske_void_fraction,
        huq_loth_void_fraction,
        baroczy_void_fraction,
    ];
    let funcs32: [Func<f32>; 3] = [
        fauske_void_fraction,
        huq_loth_void_fraction,
        baroczy_void_fraction,
    ];
    let p32 = Phases::new(958.35_f32, 0.5975, 2.82e-4, 1.227e-5).unwrap();
    for (f, g) in funcs.iter().zip(funcs32) {
        assert_eq!(f(0.0, steam()), Ok(0.0));
        assert_eq!(f(1.0, steam()), Ok(1.0));
        assert_eq!(g(0.0, p32), Ok(0.0));
        assert_eq!(g(1.0, p32), Ok(1.0));
        for x in QUALITIES {
            let v = f(x, steam()).unwrap();
            assert!((0.0..=1.0).contains(&v), "x={x} alpha={v}");
        }
    }
}

/// Route P: Fauske and Baroczy rise with x.
#[test]
fn route_p_monotone_in_x() {
    // Route P: Fauske and Baroczy rise with x.
    for f in [fauske_void_fraction::<f64>, baroczy_void_fraction::<f64>] {
        let mut prev = 0.0;
        for x in QUALITIES {
            let v = f(x, steam()).unwrap();
            assert!(v >= prev, "x={x} alpha={v} prev={prev}");
            prev = v;
        }
    }
}

/// Route P: Fauske is the slip void fraction with `S = (rho_liquid / rho_gas).sqrt()`, bit for bit.
#[test]
fn route_p_fauske_matches_slip() {
    // Route P: Fauske is the slip void fraction with `S = (rho_liquid / rho_gas).sqrt()`, bit for
    // bit.
    let p = steam();
    let slip = g_sqrt::<f64>(p.rho_liquid() / p.rho_gas());
    for x in QUALITIES {
        assert_eq!(
            fauske_void_fraction(x, p).unwrap().to_bits(),
            slip_void_fraction(x, p, slip).unwrap().to_bits(),
            "x={x}"
        );
    }
}

/// An invalid quality is `InvalidInput` `"x"`.
#[test]
fn rejects_bad_quality() {
    // Route P: invalid quality identifies x.
    for x in [-0.1, 1.1, f64::NAN] {
        for f in [
            fauske_void_fraction::<f64>,
            huq_loth_void_fraction,
            baroczy_void_fraction,
        ] {
            assert!(matches!(
                f(x, steam()),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }
}

fn g_sqrt<T: Float>(a: T) -> T {
    a.sqrt()
}
