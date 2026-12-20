//! Thom and boiling correlations: fixture replay (route O), error rows, method names.
use ricemath_fluid_twophase::boiling_condensation::{
    chen_enhancement_factor, chen_suppression_factor, cooper_pool_boiling_htc,
    thom_boiling_superheat, thom_void_fraction,
};
use ricemath_fluid_twophase::{Error, Float};

fn call<T: Float>(name: &str, a: &[T]) -> Option<Result<T, Error>> {
    Some(match name {
        "thom_void_fraction" => thom_void_fraction(a[0], a[1]),
        "thom_boiling_superheat" => thom_boiling_superheat(a[0], a[1]),
        "cooper_pool_boiling_htc" => cooper_pool_boiling_htc(a[0], a[1], a[2], a[3]),
        "chen_enhancement_factor" => chen_enhancement_factor(a[0]),
        "chen_suppression_factor" => chen_suppression_factor(a[0]),
        _ => return None,
    })
}

fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut ok, mut bad) = (0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = c[1]
            .split(' ')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let Some(got) = call::<T>(c[0], &a) else {
            continue;
        };
        if let Some(want) = c[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            bad += 1;
            continue;
        }
        let number = |i: usize| c[i].parse::<f64>().unwrap();
        let y = got.unwrap().to_f64();
        let bound = number(6) * T::EPSILON.to_f64() * number(5);
        assert!((y - number(3)).abs() <= bound, "{line}: {y}");
        ok += 1;
    }
    (ok, bad)
}

#[test]
fn thom_matches_reference_cases() {
    let text = include_str!("fixtures/boiling_condensation.tsv");
    let (ok, bad) = replay::<f64>(text);
    assert!(ok >= 51 && bad >= 7);
    let (ok32, bad32) = replay::<f32>(include_str!("fixtures/boiling_condensation_f32.tsv"));
    assert_eq!((ok, bad), (ok32, bad32));
}

#[test]
fn boiling_functions_match_counts() {
    // 29 Cooper, 12 Chen F, 10 Chen S, 28 Thom void, 23 Thom superheat rows in the fixture.
    let text = include_str!("fixtures/boiling_condensation.tsv");
    let n = |f: &str| text.lines().filter(|l| l.starts_with(f)).count();
    assert_eq!(n("cooper"), 29);
    assert_eq!(n("chen"), 22);
    assert_eq!(n("thom"), 51);
}

#[test]
fn out_of_range_returns_error_without_panic() {
    assert!(thom_void_fraction(1.5_f64, 2.0).is_err());
    assert!(thom_boiling_superheat(-1.0_f64, 1.0e6).is_err());
    assert!(cooper_pool_boiling_htc(1.0_f64, 1.0, 18.0, 1.0e4).is_err());
    assert!(chen_enhancement_factor(0.0_f64).is_err());
    assert!(chen_suppression_factor(f64::NAN).is_err());
}

#[test]
fn single_methods_carry_their_names() {
    // Only one published method per quantity is built; names carry the author.
    let h = cooper_pool_boiling_htc(0.1_f64, 1.0, 18.015, 5.0e4).unwrap();
    assert!(h.is_finite() && h > 0.0);
}
