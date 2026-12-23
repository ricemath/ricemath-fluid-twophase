//! Uncertain forms of `critical_fittings`, `flow` and `friedel` (part 2).
//! Given/When/Then: each test names its criterion in its first comment line.
//! This file replays the rows of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits) of these modules.

use ricemath_fluid_twophase::critical_fittings::*;
use ricemath_fluid_twophase::flow::*;
use ricemath_fluid_twophase::friedel::*;
use ricemath_fluid_twophase::uncertain::*;
use ricemath_fluid_twophase::{Float, Phases};

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300) || (a == 0.0 && b == 0.0)
}

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, v * 0.01).unwrap()
}

fn ph() -> MeasuredPhases<f64> {
    Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap()
}

/// Run `_propagate` of the named function; `None` for a function of another test file.
fn propagate(name: &str, v: &[f64], s: &[f64]) -> Option<(f64, f64, Vec<f64>)> {
    macro_rules! go {
        ($f:ident, $n:literal) => {{
            let v: [f64; $n] = v.try_into().unwrap();
            let s: [f64; $n] = s.try_into().unwrap();
            let p = $f(&v, &s, None).unwrap();
            Some((p.output.value, p.output.std_dev, p.gradient.to_vec()))
        }};
    }
    match name {
        "critical_pressure_ratio_leung" => go!(critical_pressure_ratio_leung_propagate, 1),
        "critical_mass_flux_leung" => go!(critical_mass_flux_leung_propagate, 3),
        "critical_slip_ratio_fauske" => go!(critical_slip_ratio_fauske_propagate, 2),
        "critical_slip_ratio_moody" => go!(critical_slip_ratio_moody_propagate, 2),
        "fitting_multiplier_homogeneous" => go!(fitting_multiplier_homogeneous_propagate, 3),
        "fitting_multiplier_chisholm" => go!(fitting_multiplier_chisholm_propagate, 4),
        "drift_flux_quality" => go!(drift_flux_quality_propagate, 8),
        "total_superficial_velocity" => go!(total_superficial_velocity_propagate, 6),
        "superficial_gas_velocity" => go!(superficial_gas_velocity_propagate, 6),
        "superficial_liquid_velocity" => go!(superficial_liquid_velocity_propagate, 6),
        "equilibrium_quality" => go!(equilibrium_quality_propagate, 3),
        "slip_quality" => go!(slip_quality_propagate, 6),
        "slip_ratio" => go!(slip_ratio_propagate, 6),
        "friedel_multiplier" => go!(friedel_multiplier_propagate, 11),
        _ => None,
    }
}

#[test]
fn reference_replay_matches_mpmath() {
    // Given each row of uncertain_reference.tsv of this part, when replayed, then value,
    // gradient and std_dev agree with mpmath at relative 1e-9.
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        let x: Vec<f64> = f[2..2 + n].iter().map(|s| s.parse().unwrap()).collect();
        let value: f64 = f[2 + n].parse().unwrap();
        let grad: Vec<f64> = f[3 + n..3 + 2 * n]
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        let s: Vec<f64> = x.iter().map(|v| v * 0.01).collect();
        let Some((v, sd, g)) = propagate(f[0], &x, &s) else {
            continue;
        };
        assert!(close(v, value, 1e-9), "{} value {v} {value}", f[0]);
        for i in 0..n {
            assert!(
                close(g[i], grad[i], 1e-9),
                "{} d{i}: {} {}",
                f[0],
                g[i],
                grad[i]
            );
        }
        let want = (0..n).map(|i| (grad[i] * s[i]).powi(2)).sum::<f64>().sqrt();
        assert!(close(sd, want, 1e-9), "{} std_dev {sd} {want}", f[0]);
        rows += 1;
    }
    assert!(rows >= 29, "rows {rows}");
}

#[test]
fn value_has_the_bits_of_the_plain_result() {
    // Given a test point, when the _u function runs, then value bits equal the plain bits.
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
    let r = slip_ratio_u(m(0.2), m(0.7), ph()).unwrap();
    assert_eq!(
        r.value.to_bits(),
        slip_ratio(0.2, 0.7, phases).unwrap().to_bits()
    );
    let r = critical_pressure_ratio_leung_u(m(1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        critical_pressure_ratio_leung(1.0_f64).unwrap().to_bits()
    );
    let r = friedel_multiplier_u(
        m(0.3),
        ph(),
        m(0.07),
        m(300.0),
        m(0.05),
        m(0.02),
        m(0.02),
        m(9.81),
    )
    .unwrap();
    let plain = friedel_multiplier(0.3, phases, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
    // f32: calculated in f64, rounded once
    let f = |v: f32| Measured::new(v, v * 0.01).unwrap();
    let p32 = Phases::new_u(f(1000.0), f(1.0), f(1e-3), f(1.8e-5)).unwrap();
    let r = superficial_gas_velocity_u(f(0.3), p32, f(300.0)).unwrap();
    let plain = superficial_gas_velocity(0.3_f32, p32.phases(), 300.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let r = critical_mass_flux_leung_u(f(1.0), f(1.0e6), f(800.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        critical_mass_flux_leung(1.0_f32, 1.0e6, 800.0)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn exact_inputs_give_std_dev_zero() {
    // Given all inputs exact, when the _u function runs, then std_dev is 0 and there is no warning.
    let e = |v: f64| Measured::exact(v);
    let p = Phases::new_u(e(1000.0), e(1.0), e(1e-3), e(1.8e-5)).unwrap();
    let r = drift_flux_quality_u(e(0.5), p, e(300.0), e(1.2), e(0.2)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    let r = equilibrium_quality_u(e(2.0e5), e(1.0e5), e(2.7e6)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = critical_slip_ratio_moody_u(e(1000.0), e(1.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn near_limit_names_the_input() {
    // Given a nominal value within 2 std_dev of the limit of its range, then the full result
    // carries the near_limit warning that names the input.
    let r = fitting_multiplier_homogeneous_u(Measured::new(0.99, 0.01).unwrap(), m(1000.0), m(1.0))
        .unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
    assert!(r.std_dev > 0.0);
    let r = equilibrium_quality_u(
        Measured::new(2.0e5, 1.0).unwrap(),
        Measured::new(1.0e5, 1.0).unwrap(),
        Measured::new(1.0e5 + 1.0, 1.0).unwrap(),
    );
    // h_gas - h_liquid is tiny but valid: the result is a full result with a warning
    assert_eq!(r.unwrap().warning.unwrap().input, "h_liquid");
    let r = critical_slip_ratio_fauske_u(m(1000.0), Measured::new(990.0, 10.0).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "rho_liquid");
    let r = slip_ratio_u(Measured::new(0.01, 0.01).unwrap(), m(0.5), ph()).unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
    let r = friedel_multiplier_u(
        Measured::new(0.01, 0.01).unwrap(),
        ph(),
        m(0.07),
        m(300.0),
        m(0.05),
        m(0.02),
        m(0.02),
        m(9.81),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
}

#[test]
fn nominal_outside_range_is_the_plain_error() {
    // Given a nominal value outside its range, then the error is the plain error.
    let e = slip_quality_u(m(1.5), ph(), m(2.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    let e = drift_flux_quality_u(m(0.99), ph(), m(300.0), m(1.2), m(0.2));
    // the denominator or the quality may fail: the error is the plain error, not a std_dev
    if let Err(e) = e {
        assert!(matches!(e, UncertainError::Plain(_)));
    }
}

#[test]
fn no_slope_at_the_edge_is_unavailable_with_the_input() {
    // Given x at 0 with std_dev > 0, when friedel runs, then the output is unavailable and names x;
    // given exact inputs, `_u` gives the plain value with std_dev 0 and `_propagate` is unavailable.
    let args = |x: Measured<f64>| {
        friedel_multiplier_u(
            x,
            ph(),
            m(0.07),
            m(300.0),
            m(0.05),
            m(0.02),
            m(0.02),
            m(9.81),
        )
    };
    match args(Measured::new(0.0, 0.001).unwrap()).unwrap_err() {
        UncertainError::Unavailable(u) => assert!(u.reason.contains('x')),
        e => panic!("{e}"),
    }
    let ok = args(Measured::exact(0.0)).unwrap();
    assert_eq!(ok.std_dev, 0.0);
    let v = [
        0.0, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81,
    ];
    let e = friedel_multiplier_propagate(&v, &[0.0; 11], None).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // mu_gas = mu_liquid: the viscosity slope is infinite
    let mut v2 = v;
    v2[0] = 0.3;
    v2[4] = v2[3];
    let mut s = [0.0; 11];
    s[4] = 1e-6;
    let e = friedel_multiplier_propagate(&v2, &s, None).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // the gradient of x is 0 where the term is 0 and exact inputs only
    s[4] = 0.0;
    assert!(friedel_multiplier_propagate(&v2, &s, None).is_err());
}

#[test]
fn bad_std_dev_and_matrix_are_errors() {
    // Given a negative std_dev or a bad correlation matrix, then the error names it.
    assert!(Measured::new(1.0, -1.0).is_err());
    let v = [1000.0, 10.0];
    let e = critical_slip_ratio_fauske_propagate(&v, &[-1.0, 1.0], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "rho_liquid"
        }
    );
    let s = [1.0, 0.1];
    for r in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        let e = critical_slip_ratio_fauske_propagate(&v, &s, Some(&r)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    }
}

#[test]
fn correlation_changes_the_std_dev_as_the_formula_says() {
    // Given two linked inputs, then var = g1^2 u1^2 + g2^2 u2^2 + 2 g1 g2 u1 u2 r.
    let v = [1000.0, 10.0];
    let s = [10.0, 0.1];
    let p0 = critical_slip_ratio_fauske_propagate(&v, &s, None).unwrap();
    let g = p0.gradient;
    for r in [0.0, 0.8, -0.8, 1.0] {
        let p = critical_slip_ratio_fauske_propagate(&v, &s, Some(&[[1.0, r], [r, 1.0]])).unwrap();
        let var =
            (g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2) + 2.0 * g[0] * g[1] * s[0] * s[1] * r;
        assert!(close(p.output.std_dev, var.sqrt(), 1e-12), "r {r}");
    }
}

#[test]
fn gradient_holds_exact_inputs() {
    // Given an exact input (std_dev 0), then the gradient still holds its full partial derivative.
    let v = [0.3, 1000.0, 1.0];
    let p = fitting_multiplier_homogeneous_propagate(&v, &[0.0, 1.0, 0.0], None).unwrap();
    assert!(close(p.gradient[0], 999.0, 1e-12));
    assert!(close(p.gradient[2], -0.3 * 1000.0, 1e-12));
}

/// A fixed-seed generator and a normal variate (Box-Muller).
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

/// Standard deviation of `f` over `n` draws of the inputs `v` with `s`, the pair (0, 1) linked by `rho`.
fn monte_carlo(v: &[f64], s: &[f64], rho: f64, f: &dyn Fn(&[f64]) -> f64) -> f64 {
    let mut rng = Rng(12345);
    let n = 40_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let mut x: Vec<f64> = v.iter().zip(s).map(|(a, b)| a + b * rng.normal()).collect();
        if rho != 0.0 {
            let z = rng.normal();
            let first = (x[0] - v[0]) / s[0];
            x[1] = v[1] + s[1] * (rho * first + (1.0 - rho * rho).sqrt() * z);
        }
        let y = f(&x);
        sum += y;
        sum2 += y * y;
    }
    let mean = sum / f64::from(n);
    (sum2 / f64::from(n) - mean * mean).sqrt()
}

fn phases_of(x: &[f64]) -> Phases<f64> {
    Phases::new(x[0], x[1], x[2], x[3]).unwrap()
}

#[test]
fn std_dev_agrees_with_a_fixed_seed_monte_carlo_run() {
    // Given five functions, one with linked inputs, then std_dev is within 3 % of a Monte Carlo run
    // through the plain function (fixed seed; 1 % input uncertainty).
    let rel = |v: &[f64]| -> Vec<f64> { v.iter().map(|a| a * 0.01).collect() };

    let v = [1.0, 1.0e6, 800.0];
    let s = rel(&v);
    let sd = critical_mass_flux_leung_propagate(&v, &[s[0], s[1], s[2]], None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        critical_mass_flux_leung(x[0], x[1], x[2]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "leung {sd} {mc}");

    let v = [0.5, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 1.2, 0.2];
    let s = rel(&v);
    let sd =
        drift_flux_quality_propagate(&v, &[s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]], None)
            .unwrap()
            .output
            .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        drift_flux_quality(x[0], phases_of(&x[1..5]), x[5], x[6], x[7]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "drift {sd} {mc}");

    let v = [0.2, 0.7, 1000.0, 1.0, 1e-3, 1.8e-5];
    let s = rel(&v);
    let sd = slip_ratio_propagate(&v, &[s[0], s[1], s[2], s[3], s[4], s[5]], None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        slip_ratio(x[0], x[1], phases_of(&x[2..6])).unwrap()
    });
    assert!(close(sd, mc, 0.03), "slip_ratio {sd} {mc}");

    let v = [
        0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81,
    ];
    let s = rel(&v);
    let mut sa = [0.0; 11];
    sa.copy_from_slice(&s);
    let sd = friedel_multiplier_propagate(&v, &sa, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        friedel_multiplier(
            x[0],
            phases_of(&x[1..5]),
            x[5],
            x[6],
            x[7],
            x[8],
            x[9],
            x[10],
        )
        .unwrap()
    });
    assert!(close(sd, mc, 0.03), "friedel {sd} {mc}");

    // linked inputs: the two densities with correlation 0.8, x and b independent
    let v = [0.3, 1000.0, 20.0, 5.0];
    let s = [0.003, 10.0, 0.2, 0.05];
    let r = 0.8;
    let mut corr = [[0.0; 4]; 4];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[1][2] = r;
    corr[2][1] = r;
    let sd = fitting_multiplier_chisholm_propagate(&v, &s, Some(&corr))
        .unwrap()
        .output
        .std_dev;
    // the generator links entries 0 and 1; reorder so that the densities are those two
    let w = [1000.0, 20.0, 0.3, 5.0];
    let t = [10.0, 0.2, 0.003, 0.05];
    let mc = monte_carlo(&w, &t, r, &|x| {
        fitting_multiplier_chisholm(x[2], x[0], x[1], x[3]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "chisholm linked {sd} {mc}");
}

#[test]
fn generic_float_bound_is_kept() {
    // Given f32 and f64, then the uncertain result type follows the input type.
    fn value_type<T: Float>(v: T) -> T {
        v
    }
    let r = critical_slip_ratio_moody_u(
        Measured::new(1000.0_f32, 1.0).unwrap(),
        Measured::new(1.0_f32, 0.01).unwrap(),
    )
    .unwrap();
    assert!(value_type(r.std_dev) > 0.0);
}
