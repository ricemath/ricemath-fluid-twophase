//! The uncertain forms of the Chisholm B method: bits, seams, jumps and a Monte Carlo check.
use ricemath_fluid_twophase::chisholm::{
    chisholm_b_coefficient, chisholm_b_coefficient_propagate, chisholm_b_coefficient_u,
    chisholm_b_gradient, chisholm_b_gradient_propagate, chisholm_b_gradient_u,
    chisholm_b_multiplier, chisholm_b_multiplier_propagate, chisholm_b_multiplier_u,
};
use ricemath_fluid_twophase::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Fixed-seed uniform generator in (0, 1).
fn next(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (f64::from(u32::try_from(*state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
}

fn normal(state: &mut u64) -> f64 {
    let (a, b) = (next(state), next(state));
    (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    for (g, mf) in [
        (5.0, 300.0),
        (5.0, 1000.0),
        (5.0, 3000.0),
        (15.0, 300.0),
        (15.0, 1000.0),
        (40.0, 700.0),
    ] {
        let plain = chisholm_b_coefficient(g, mf).unwrap();
        let r = chisholm_b_coefficient_u(m(g, 0.0), m(mf, 0.0)).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        assert_eq!(r.std_dev, 0.0);
        let dpg = 100.0 * g * g;
        let plain = chisholm_b_multiplier(0.4, 100.0, dpg, mf).unwrap();
        let r =
            chisholm_b_multiplier_u(m(0.4, 0.0), m(100.0, 0.0), m(dpg, 0.0), m(mf, 0.0)).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
}

#[test]
fn gradient_matches_finite_difference_inside_a_region() {
    let v = [0.4, 100.0, 4000.0, 1000.0];
    let p = chisholm_b_multiplier_propagate(&v, &[0.0; 4], None).unwrap();
    let f = |w: [f64; 4]| chisholm_b_multiplier(w[0], w[1], w[2], w[3]).unwrap();
    for i in 0..4 {
        let h = 1e-6 * v[i];
        let (mut a, mut b) = (v, v);
        a[i] += h;
        b[i] -= h;
        let fd = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (fd - p.gradient[i]).abs() <= 1e-6 * fd.abs().max(1e-3),
            "input {i}"
        );
    }
    let q = chisholm_b_gradient_propagate(&v, &[0.0; 4], None).unwrap();
    let f = |w: [f64; 4]| chisholm_b_gradient(w[0], w[1], w[2], w[3]).unwrap();
    let h = 1e-6 * v[1];
    let fd = (f([v[0], v[1] + h, v[2], v[3]]) - f([v[0], v[1] - h, v[2], v[3]])) / (2.0 * h);
    assert!((fd - q.gradient[1]).abs() <= 1e-6 * fd.abs());
}

#[test]
fn corner_gives_warning_and_std_dev_not_below_monte_carlo() {
    let r = chisholm_b_coefficient_u(m(5.0, 0.0), m(500.0, 10.0)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    let mut st = 12345_u64;
    let n = 20000_u32;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let b = chisholm_b_coefficient(5.0, 500.0 + 10.0 * normal(&mut st)).unwrap();
        s1 += b;
        s2 += b * b;
    }
    let nf = f64::from(n);
    let mc = (s2 / nf - (s1 / nf).powi(2)).sqrt();
    assert!(r.std_dev >= 0.99 * mc, "{} vs {mc}", r.std_dev);
}

#[test]
fn jump_gives_unavailable() {
    for (g, ug, mf, um) in [
        (5.0, 0.0, 1900.0, 10.0),
        (9.5, 0.1, 1000.0, 0.0),
        (28.0, 0.2, 300.0, 0.0),
        (15.0, 0.0, 600.0, 5.0),
    ] {
        let e = chisholm_b_coefficient_u(m(g, ug), m(mf, um)).unwrap_err();
        assert!(matches!(e, UncertainError::Unavailable(_)), "{g} {mf}");
    }
    let e = chisholm_b_multiplier_u(m(0.4, 0.0), m(100.0, 0.0), m(9025.0, 0.0), m(300.0, 0.0));
    assert!(e.is_ok(), "exact inputs have no seam");
    let e = chisholm_b_multiplier_u(m(0.4, 0.0), m(100.0, 0.0), m(9025.0, 90.0), m(300.0, 0.0));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    let e = chisholm_b_gradient_u(m(0.4, 0.0), m(100.0, 0.0), m(9025.0, 90.0), m(300.0, 0.0));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
}

#[test]
fn linked_inputs_and_bad_input() {
    let corr = [[1.0, 0.5], [0.5, 1.0]];
    let p = chisholm_b_coefficient_propagate(&[5.0, 500.0], &[0.0, 10.0], Some(&corr)).unwrap();
    assert!(p.output.std_dev > 0.0);
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        chisholm_b_coefficient_propagate(&[5.0, 500.0], &[0.1, 10.0], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        chisholm_b_coefficient_propagate(&[5.0, 500.0], &[-1.0, 10.0], None),
        Err(UncertainError::BadStdDev { input: "gamma" })
    ));
    assert!(chisholm_b_coefficient_u(m(-1.0, 0.1), m(500.0, 1.0)).is_err());
}
