//! Replay and route P tests of the void fractions of Zivi, Chisholm, Smith, Armand and
//! Lockhart-Martinelli.

mod common;

use ricemath_fluid_twophase::basic::{homogeneous_void_fraction, slip_void_fraction};
use ricemath_fluid_twophase::void_slip::{
    SMITH_K, armand_void_fraction, chisholm_void_fraction, lockhart_martinelli_void_fraction,
    smith_void_fraction, zivi_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float, Phases};

/// Rows and error rows of each function, the same in `values.tsv` and `values_f32.tsv`.
const COUNTS: (usize, usize) = (81, 21);

/// Qualities for the route P checks (water and steam at the seed properties).
const QUALITIES: [f64; 6] = [0.0, 1e-9, 0.01, 0.3, 0.9, 1.0];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    [
        counts(common::replay::<T, _>("zivi_void_fraction", |a| {
            zivi_void_fraction(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("chisholm_void_fraction", |a| {
            chisholm_void_fraction(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("smith_void_fraction", |a| {
            smith_void_fraction(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>("armand_void_fraction", |a| {
            armand_void_fraction(a[0], common::phases(a, 1)?)
        })),
        counts(common::replay::<T, _>(
            "lockhart_martinelli_void_fraction",
            |a| lockhart_martinelli_void_fraction(a[0], common::phases(a, 1)?),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [COUNTS; 5]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [COUNTS; 5]);
}

fn steam() -> Phases<f64> {
    Phases::new(958.35, 0.5975, 2.82e-4, 1.227e-5).unwrap()
}

fn five(x: f64, phases: Phases<f64>) -> [f64; 5] {
    [
        zivi_void_fraction(x, phases).unwrap(),
        chisholm_void_fraction(x, phases).unwrap(),
        smith_void_fraction(x, phases).unwrap(),
        armand_void_fraction(x, phases).unwrap(),
        lockhart_martinelli_void_fraction(x, phases).unwrap(),
    ]
}

/// Route P: each void fraction is in `[0, 1]`. Zivi, Chisholm, Smith and Armand are at most
/// the homogeneous void fraction. All five are 0 at `x = 0`. Zivi, Chisholm, Smith and
/// Lockhart-Martinelli are 1 at `x = 1`. Armand stays `0.833` times the homogeneous value,
/// so it is `0.833` at `x = 1`.
#[test]
fn route_p_range_ends_and_homogeneous_bound() {
    // Route P: each void fraction is in `[0, 1]`. Zivi, Chisholm, Smith and Armand are at most the
    // homogeneous void fraction. All five are 0 at `x = 0`. Zivi, Chisholm, Smith and Lockhart-
    // Martinelli are 1 at `x = 1`. Armand stays `0.833` times the homogeneous value, so it is `0.833`
    // at `x = 1`.
    let phases = steam();
    for x in QUALITIES {
        let homogeneous = homogeneous_void_fraction(x, phases).unwrap();
        let alpha = five(x, phases);
        for value in alpha {
            assert!((0.0..=1.0).contains(&value), "x={x} alpha={value}");
        }
        for value in &alpha[..4] {
            assert!(
                *value <= homogeneous + 4.0 * f64::EPSILON,
                "x={x} alpha={value} homogeneous={homogeneous}"
            );
        }
    }
    for value in five(0.0, phases) {
        assert_eq!(value, 0.0);
    }
    let at_one = five(1.0, phases);
    assert_eq!(at_one[0], 1.0);
    assert_eq!(at_one[1], 1.0);
    assert_eq!(at_one[2], 1.0);
    assert_eq!(at_one[4], 1.0);
    assert_eq!(at_one[3], 0.833);
}

/// Route P: Armand is `0.833` times the homogeneous void fraction.
#[test]
fn route_p_armand_factor() {
    // Route P: Armand is `0.833` times the homogeneous void fraction.
    let phases = steam();
    for x in QUALITIES {
        let homogeneous = homogeneous_void_fraction(x, phases).unwrap();
        let alpha = armand_void_fraction(x, phases).unwrap();
        let expect = 0.833 * homogeneous;
        assert!(
            (alpha - expect).abs() <= 4.0 * f64::EPSILON * expect.abs(),
            "x={x} alpha={alpha} expect={expect}"
        );
    }
}

/// Route P: Smith's stable form is finite for a tiny quality and 0 at `x = 0`.
#[test]
fn route_p_smith_stable_at_zero() {
    // Route P: Smith's stable form is finite for a tiny quality and 0 at `x = 0`.
    let phases = steam();
    assert_eq!(SMITH_K.to_bits(), 0.4_f64.to_bits());
    assert_eq!(smith_void_fraction(0.0, phases), Ok(0.0));
    let tiny = smith_void_fraction(1e-300, phases).unwrap();
    assert!(tiny.is_finite() && tiny > 0.0, "tiny={tiny}");
}

/// Route P: Zivi is the slip void fraction with `S = (rho_liquid / rho_gas).cbrt()`
/// (`Float::cbrt`), bit for bit.
#[test]
fn route_p_zivi_matches_slip() {
    // Route P: Zivi is the slip void fraction with `S = (rho_liquid / rho_gas).cbrt()`
    // (`Float::cbrt`), bit for bit.
    let phases = steam();
    let slip = g_cbrt::<f64>(phases.rho_liquid() / phases.rho_gas());
    for x in QUALITIES {
        assert_eq!(
            zivi_void_fraction(x, phases).unwrap().to_bits(),
            slip_void_fraction(x, phases, slip).unwrap().to_bits(),
            "x={x}"
        );
    }
}

/// Route P: a quality outside `[0, 1]` is `InvalidInput` `"x"`.
#[test]
fn route_p_rejects_quality_above_one() {
    // Route P: a quality outside `[0, 1]` is `InvalidInput` `"x"`.
    let phases = steam();
    assert!(matches!(
        zivi_void_fraction(1.5, phases),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

fn g_cbrt<T: Float>(a: T) -> T {
    a.cbrt()
}
