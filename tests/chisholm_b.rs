//! Replay routes O and X and check route P for Chisholm's B method.
mod common;

use ricemath_fluid_twophase::Float;
use ricemath_fluid_twophase::chisholm::{
    chisholm_b_coefficient, chisholm_b_gradient, chisholm_b_multiplier,
};

const F64_ROWS: &str = include_str!("data/chisholm_b.tsv");
const F32_ROWS: &str = include_str!("data/chisholm_b_f32.tsv");

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    let mut errors = [0; 3];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 9);
        let a: Vec<_> = c[1]
            .split(' ')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let (index, got) = match c[0] {
            "chisholm_b_coefficient" => (0, chisholm_b_coefficient(a[0], a[1])),
            "chisholm_b_multiplier" => (1, chisholm_b_multiplier(a[0], a[1], a[2], a[3])),
            "chisholm_b_gradient" => (2, chisholm_b_gradient(a[0], a[1], a[2], a[3])),
            other => panic!("unknown function {other}"),
        };
        if c[2] != "-" {
            errors[index] += 1;
            assert!(common::is_error(c[2], &got), "{line}: {got:?}");
            continue;
        }
        counts[index] += 1;
        let y = got.unwrap().to_f64();
        let bound =
            c[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * c[5].parse::<f64>().unwrap();
        let oracle = c[3].parse::<f64>().unwrap();
        assert!((y - oracle).abs() <= bound, "route O: {line}: {y}");
        let external = c[7].parse::<f64>().unwrap();
        assert!((external - oracle).abs() <= 1e-9 * c[5].parse::<f64>().unwrap());
        assert!(
            (y - external).abs() <= bound + (external - oracle).abs(),
            "route X: {line}"
        );
        if index == 2 && a[0] == T::ONE {
            assert!((y - a[2].to_f64()).abs() <= bound, "gas limit: {line}");
        }
    }
    assert_eq!(counts, [15; 3]);
    assert_eq!(errors, [8, 16, 16]);
}

fn properties<T: Float>() {
    for gamma in [2.0, 9.5, 10.0, 28.0, 60.0].map(T::from_f64) {
        let mut previous = T::MAX;
        for flux in [100.0, 500.0, 501.0, 600.0, 601.0, 1899.0, 1900.0, 5000.0].map(T::from_f64) {
            let b = chisholm_b_coefficient(gamma, flux).unwrap();
            assert!(b <= previous);
            previous = b;
            let gas = gamma * gamma;
            assert_eq!(
                chisholm_b_multiplier(T::ZERO, T::ONE, gas, flux),
                Ok(T::ONE)
            );
            let qualities = [0.0, 0.3, 1.0].map(T::from_f64);
            assert_eq!(
                qualities.map(|x| chisholm_b_multiplier(x, gas, gas, flux)),
                [Ok(T::ONE); 3]
            );
            assert_eq!(
                qualities.map(|x| chisholm_b_gradient(x, gas, gas, flux)),
                [Ok(gas); 3]
            );
        }
    }
    assert!(common::is_error(
        "InvalidInput:x",
        &chisholm_b_gradient(T::NAN, T::ZERO, T::ZERO, T::ZERO)
    ));
    assert!(common::is_error(
        "InvalidInput:dp_liquid_only",
        &chisholm_b_multiplier(T::ZERO, T::ZERO, T::ZERO, T::ZERO)
    ));
    for liquid in [T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON] {
        assert!(common::is_error(
            "NoValue",
            &chisholm_b_multiplier(T::ONE, liquid, T::MAX, T::ONE)
        ));
    }
}

#[test]
fn routes_o_x_p_precisions() {
    // Route P: B falls with flux; equal gradients give unit multiplier and phase gradient.
    replay::<f64>(F64_ROWS);
    replay::<f32>(F32_ROWS);
    properties::<f64>();
    properties::<f32>();
}
