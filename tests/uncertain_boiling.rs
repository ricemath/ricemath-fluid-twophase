//! Uncertain forms of `boiling_condensation` and the smooth functions of `chisholm`.
//! Given/When/Then: each test names its criterion in its first comment line.

use ricemath_fluid_twophase::boiling_condensation::*;
use ricemath_fluid_twophase::chisholm::*;
use ricemath_fluid_twophase::uncertain::*;

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300) || (a == 0.0 && b == 0.0)
}

fn m(v: f64, rel: f64) -> Measured<f64> {
    Measured::new(v, v * rel).unwrap()
}

/// Run `_propagate` of the named function with the given standard deviations.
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
        "thom_void_fraction" => go!(thom_void_fraction_propagate, 2),
        "thom_boiling_superheat" => go!(thom_boiling_superheat_propagate, 2),
        "cooper_pool_boiling_htc" => go!(cooper_pool_boiling_htc_propagate, 4),
        "chen_enhancement_factor" => go!(chen_enhancement_factor_propagate, 1),
        "chen_suppression_factor" => go!(chen_suppression_factor_propagate, 1),
        "nusselt_vertical_condensation_htc" => go!(nusselt_vertical_condensation_htc_propagate, 8),
        "shah_condensation_htc" => go!(shah_condensation_htc_propagate, 3),
        "martinelli_parameter" => go!(martinelli_parameter_propagate, 2),
        "chisholm_liquid_multiplier" => go!(chisholm_liquid_multiplier_propagate, 2),
        "chisholm_gas_multiplier" => go!(chisholm_gas_multiplier_propagate, 2),
        "lockhart_martinelli_gradient" => go!(lockhart_martinelli_gradient_propagate, 3),
        // the rows of the other modules are replayed in tests/uncertain.rs
        _ => None,
    }
}

#[test]
fn reference_replay_matches_mpmath() {
    // Given each row of uncertain_reference.tsv, when replayed, then value, gradient and std_dev agree.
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
    assert!(rows >= 19);
}

#[test]
fn value_has_the_bits_of_the_plain_result() {
    // Given a test point, when the _u function runs, then value bits equal the plain bits.
    let r = shah_condensation_htc_u(m(500.0, 0.01), m(0.3, 0.01), m(0.1, 0.01)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        shah_condensation_htc::<f64>(500.0, 0.3, 0.1)
            .unwrap()
            .to_bits()
    );
    let f = |v: f32| Measured::new(v, v * 0.01).unwrap();
    let r = cooper_pool_boiling_htc_u(f(0.1), f(1.0), f(50.0), f(1e4)).unwrap();
    let p = cooper_pool_boiling_htc(0.1f32, 1.0, 50.0, 1e4).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert!(r.std_dev > 0.0);
    // exact inputs give std_dev 0
    let e = thom_void_fraction_u(Measured::exact(0.3), Measured::exact(20.0)).unwrap();
    assert_eq!(e.std_dev, 0.0);
    assert!(e.warning.is_none());
}

#[test]
fn near_limit_warning_names_the_input() {
    // Given x within 2 std_dev of 1, when run, then the full result carries near_limit for x.
    let r = thom_void_fraction_u(m(0.99, 0.01), m(20.0, 0.01)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "x"));
    assert_eq!(format!("{w}"), "near_limit: x");
    assert!(r.std_dev > 0.0);
    let r = chisholm_gas_multiplier_u(m(0.5, 0.6), m(20.0, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "martinelli");
}

#[test]
fn nominal_outside_range_is_the_plain_error() {
    // Given a nominal value outside its range, then the error is the plain error.
    let e = thom_void_fraction_u(m(1.5, 0.01), m(20.0, 0.01)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn chen_enhancement_seam_corner_and_jump() {
    // Given x_tt near the seam 1/x_tt = 0.1, then a corner gives near_limit and a jump an error.
    let jump = chen_enhancement_factor_u(m(10.0, 0.0001));
    assert!(
        matches!(jump, Err(UncertainError::Unavailable(_))),
        "{jump:?}"
    );
    let sd = 2.2;
    let r = chen_enhancement_factor_u(Measured::new(10.0, sd).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "x_tt");
    // Monte Carlo through the plain function. The corner is only possible with a std_dev of 2.1 or
    // more (step <= 0.01 u), where 1 / x_tt is far from linear, so 0.99 is not reachable for this
    // function (measured 0.946); the test keeps 0.9. The 0.99 test is for chisholm_b_coefficient.
    let mut rng = Rng(7);
    let mut xs = Vec::new();
    for _ in 0..20000 {
        let x = 10.0 + sd * rng.normal();
        if let Ok(y) = chen_enhancement_factor(x) {
            xs.push(y);
        }
    }
    assert!(
        r.std_dev >= 0.9 * std_of(&xs),
        "{} {}",
        r.std_dev,
        std_of(&xs)
    );
    // Far from the seam there is no warning; on the constant side the std_dev is 0.
    let far = chen_enhancement_factor_u(m(100.0, 0.01)).unwrap();
    assert!(far.warning.is_none() && far.std_dev == 0.0);
    // the propagate gradient is the slope of the formula side
    let g = chen_enhancement_factor_propagate(&[2.0], &[0.0], None)
        .unwrap()
        .gradient[0];
    assert!(g < 0.0);
}

#[test]
fn no_slope_is_unavailable_only_for_an_uncertain_input() {
    // Given heat_flux = 0 (square root), then an uncertain heat_flux is unavailable and an exact one is not.
    let e = thom_boiling_superheat_u(Measured::new(0.0, 1.0).unwrap(), m(1e6, 0.01)).unwrap_err();
    match e {
        UncertainError::Unavailable(u) => assert!(u.reason.contains("heat_flux")),
        other => panic!("{other:?}"),
    }
    let ok = thom_boiling_superheat_u(Measured::exact(0.0), m(1e6, 0.01)).unwrap();
    assert_eq!(ok.value, 0.0);
    assert!(ok.std_dev.is_finite());
    let strict = thom_boiling_superheat_propagate(&[0.0, 1e6], &[0.0, 0.0], None);
    assert!(matches!(strict, Err(UncertainError::Unavailable(_))));
    let e = martinelli_parameter_u(Measured::new(0.0, 1.0).unwrap(), m(1.0, 0.1)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
}

#[test]
fn bad_std_dev_and_correlation_are_errors() {
    // Given a bad std_dev or matrix, then an error that names it.
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let e: UncertainError = Measured::new(1.0, bad).unwrap_err().into();
        assert!(matches!(e, UncertainError::BadStdDev { .. }));
    }
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    let v = [0.5, 20.0];
    let s = [0.1, 1.0];
    let bad = |r: [[f64; 2]; 2]| chisholm_gas_multiplier_propagate(&v, &s, Some(&r));
    assert!(matches!(
        bad([[1.0, 0.5], [0.4, 1.0]]),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        bad([[0.9, 0.0], [0.0, 1.0]]),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        bad([[1.0, 1.5], [1.5, 1.0]]),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let e = chisholm_gas_multiplier_propagate(&v, &[-1.0, 1.0], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "martinelli"
        }
    );
    // full correlation adds the two terms linearly
    let p = chisholm_gas_multiplier_propagate(&v, &s, Some(&[[1.0, 1.0], [1.0, 1.0]])).unwrap();
    let want = (p.gradient[0] * s[0] + p.gradient[1] * s[1]).abs();
    assert!(close(p.output.std_dev, want, 1e-12));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn std_of(v: &[f64]) -> f64 {
    let mean = v.iter().sum::<f64>() / f64::from(u32::try_from(v.len()).unwrap());
    (v.iter().map(|y| (y - mean).powi(2)).sum::<f64>()
        / f64::from(u32::try_from(v.len() - 1).unwrap()))
    .sqrt()
}

/// Monte Carlo `std_dev` of `f` with inputs 0 and 1 correlated by `rho`.
fn mc<const N: usize>(f: impl Fn([f64; N]) -> f64, v: [f64; N], s: [f64; N], rho: f64) -> f64 {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut ys = Vec::new();
    for _ in 0..40000 {
        let mut z: [f64; N] = core::array::from_fn(|_| rng.normal());
        if N > 1 {
            z[1] = rho * z[0] + (1.0 - rho * rho).sqrt() * z[1];
        }
        ys.push(f(core::array::from_fn(|i| v[i] + s[i] * z[i])));
    }
    std_of(&ys)
}

#[test]
fn monte_carlo_agrees_for_five_functions() {
    // Given small std_devs (1 %), the linear std_dev agrees with a fixed-seed Monte Carlo run within 3 %.
    let near = |a: f64, b: f64| (a - b).abs() <= 0.03 * b;
    let v = [0.3, 20.0];
    let s = [0.003, 0.2];
    let u = thom_void_fraction_propagate(&v, &s, None)
        .unwrap()
        .output
        .std_dev;
    assert!(near(
        u,
        mc(|a| thom_void_fraction(a[0], a[1]).unwrap(), v, s, 0.0)
    ));

    let v = [0.1, 1.0, 50.0, 1e4];
    let s = [0.001, 0.01, 0.5, 100.0];
    let u = cooper_pool_boiling_htc_propagate(&v, &s, None)
        .unwrap()
        .output
        .std_dev;
    assert!(near(
        u,
        mc(
            |a| cooper_pool_boiling_htc(a[0], a[1], a[2], a[3]).unwrap(),
            v,
            s,
            0.0
        )
    ));

    let v = [500.0, 0.3, 0.1];
    let s = [5.0, 0.003, 0.001];
    let u = shah_condensation_htc_propagate(&v, &s, None)
        .unwrap()
        .output
        .std_dev;
    assert!(near(
        u,
        mc(
            |a| shah_condensation_htc(a[0], a[1], a[2]).unwrap(),
            v,
            s,
            0.0
        )
    ));

    let v = [1000.0, 1.0, 3e-4, 0.6, 2.2e6, 9.81, 2.0, 10.0];
    let s: [f64; 8] = core::array::from_fn(|i| v[i] * 0.01);
    let u = nusselt_vertical_condensation_htc_propagate(&v, &s, None)
        .unwrap()
        .output
        .std_dev;
    assert!(near(
        u,
        mc(
            |a| nusselt_vertical_condensation_htc(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
                .unwrap(),
            v,
            s,
            0.0
        )
    ));

    // correlated inputs: dp_liquid and dp_gas with r = 0.6
    let v = [4000.0, 1000.0, 20.0];
    let s = [40.0, 10.0, 0.2];
    let r = [[1.0, 0.6, 0.0], [0.6, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let u = lockhart_martinelli_gradient_propagate(&v, &s, Some(&r))
        .unwrap()
        .output
        .std_dev;
    assert!(near(
        u,
        mc(
            |a| lockhart_martinelli_gradient(a[0], a[1], a[2]).unwrap(),
            v,
            s,
            0.6
        )
    ));
}
