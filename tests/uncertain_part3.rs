//! Uncertain forms of `friedel` (Froude, Weber), `gradient`, `separated` and `void_drift` (part 3).
//! Given/When/Then: each test names its criterion in its first comment line.
//! This file replays the part-3 rows of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits).

use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::friedel::*;
use ricemath_fluid_twophase::gradient::*;
use ricemath_fluid_twophase::separated::*;
use ricemath_fluid_twophase::uncertain::*;
use ricemath_fluid_twophase::void_drift::*;

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300) || (a == 0.0 && b == 0.0)
}

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, v * 0.01).unwrap()
}

fn ph() -> MeasuredPhases<f64> {
    Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap()
}

fn phases_of(x: &[f64]) -> Phases<f64> {
    Phases::new(x[0], x[1], x[2], x[3]).unwrap()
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
        "two_phase_froude_number" => go!(two_phase_froude_number_propagate, 4),
        "two_phase_weber_number" => go!(two_phase_weber_number_propagate, 4),
        "friction_gradient" => go!(friction_gradient_propagate, 4),
        "muller_steinhagen_heck_gradient" => go!(muller_steinhagen_heck_gradient_propagate, 3),
        "gronnerud_multiplier" => go!(gronnerud_multiplier_propagate, 8),
        "gronnerud_gradient" => go!(gronnerud_gradient_propagate, 9),
        "void_weighted_density" => go!(void_weighted_density_propagate, 5),
        "momentum_density" => go!(momentum_density_propagate, 6),
        "acceleration_pressure_change" => go!(acceleration_pressure_change_propagate, 13),
        "homogeneous_acceleration_pressure_change" => {
            go!(homogeneous_acceleration_pressure_change_propagate, 11)
        }
        "hydrostatic_gradient" => go!(hydrostatic_gradient_propagate, 7),
        "gas_velocity" => go!(gas_velocity_propagate, 7),
        "liquid_velocity" => go!(liquid_velocity_propagate, 7),
        "drift_flux_void_fraction" => go!(drift_flux_void_fraction_propagate, 8),
        _ => None,
    }
}

#[test]
fn reference_replay_matches_mpmath() {
    // Given each part-3 row of uncertain_reference.tsv, when replayed, then value, gradient and
    // std_dev agree with mpmath at relative 1e-9.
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
        let s: Vec<f64> = x.iter().map(|v| v.abs() * 0.01).collect();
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
    assert!(rows >= 28, "rows {rows}");
}

#[test]
fn value_has_the_bits_of_the_plain_result() {
    // Given a test point, when the _u function runs, then the value has the bits of the plain result.
    let r = two_phase_froude_number_u(m(4.0), m(2.0), m(1.0), m(2.0)).unwrap();
    let plain: f64 = two_phase_froude_number(4.0, 2.0, 1.0, 2.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let r = gronnerud_multiplier_u(m(0.3), ph(), m(300.0), m(0.05), m(9.81)).unwrap();
    let p = phases_of(&[1000.0, 1.0, 1e-3, 1.8e-5]);
    let plain = gronnerud_multiplier(0.3, p, 300.0, 0.05, 9.81).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let r = drift_flux_void_fraction_u(m(0.3), ph(), m(300.0), m(1.2), m(0.2)).unwrap();
    let plain = drift_flux_void_fraction(0.3, p, 300.0, 1.2, 0.2).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    // f32 forms calculate in f64 and round once; the value is the plain f32 result
    let mf = |v: f32| Measured::new(v, v * 0.01).unwrap();
    let r = two_phase_weber_number_u(mf(4.0), mf(2.0), mf(1.0), mf(2.0)).unwrap();
    let plain = two_phase_weber_number(4.0_f32, 2.0, 1.0, 2.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
}

#[test]
fn exact_inputs_give_std_dev_zero_and_the_full_gradient() {
    // Given all inputs exact, when the _u function runs, then std_dev is 0; _propagate still gives
    // the gradient of every input.
    let e = Measured::exact;
    let r = friction_gradient_u(e(0.02), e(300.0), e(0.05), e(50.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 1.2, 0.2];
    let p = drift_flux_void_fraction_propagate(&v, &[0.0; 8], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.gradient.iter().take(3).all(|g| *g != 0.0));
}

#[test]
fn near_limit_names_the_input_and_the_nominal_outside_is_an_error() {
    // Given a nominal value within 2 standard deviations of a range limit, then the result has the
    // near_limit warning that names the input; outside the range it is the plain error.
    let w = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = muller_steinhagen_heck_gradient_u(w(0.99, 0.01), m(100.0), m(200.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
    let r = drift_flux_void_fraction_u(m(0.3), ph(), m(300.0), w(1.01, 0.02), m(0.2)).unwrap();
    assert_eq!(r.warning.unwrap().input, "c0");
    let r = hydrostatic_gradient_u(m(0.4), ph(), m(9.81), w(0.99, 0.02)).unwrap();
    assert_eq!(r.warning.unwrap().input, "sin_angle");
    let r = momentum_density_u(w(0.3, 0.01), w(0.98, 0.02), ph()).unwrap();
    assert_eq!(r.warning.unwrap().input, "alpha");
    assert!(matches!(
        muller_steinhagen_heck_gradient_u(m(1.5), m(100.0), m(200.0)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn no_slope_at_x_one_is_unavailable_with_the_input() {
    // Given x = 1 in the Muller-Steinhagen and Heck gradient, when x has a std_dev, then the output is
    // unavailable and names x; with exact x the plain value has a std_dev from the other inputs.
    let w = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let e = muller_steinhagen_heck_gradient_u(w(1.0, 0.01), m(100.0), m(200.0)).unwrap_err();
    assert!(e.to_string().contains("input x"), "{e}");
    let ex = Measured::exact;
    let r = muller_steinhagen_heck_gradient_u(ex(1.0), m(100.0), m(200.0)).unwrap();
    assert!(r.std_dev > 0.0);
    let all = muller_steinhagen_heck_gradient_u(ex(1.0), ex(100.0), ex(200.0)).unwrap();
    assert_eq!(all.std_dev, 0.0);
    let p = muller_steinhagen_heck_gradient_propagate(&[1.0, 100.0, 200.0], &[0.0; 3], None);
    assert!(matches!(p, Err(UncertainError::Unavailable(_))));
    // the slope is 0 at x = 1 when the coefficient a + 2 (b - a) is 0: finite, so a normal result
    let p =
        muller_steinhagen_heck_gradient_propagate(&[1.0, 200.0, 100.0], &[0.01, 1.0, 1.0], None)
            .unwrap();
    assert!(p.output.std_dev.is_finite());
}

#[test]
fn bad_std_dev_and_matrix_are_errors() {
    // Given a negative std_dev or a bad matrix, then the call is an error that names std_dev or the matrix.
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let v = [0.4, 1000.0, 1.0, 1e-3, 1.8e-5, 9.81, 0.5];
    let mut bad_s = v.map(|x| x * 0.01);
    bad_s[2] = f64::NAN;
    assert!(matches!(
        hydrostatic_gradient_propagate(&v, &bad_s, None),
        Err(UncertainError::BadStdDev { input: "rho_gas" })
    ));
    let mut r = [[0.0; 7]; 7];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][1] = 0.5;
    assert!(matches!(
        hydrostatic_gradient_propagate(&v, &v.map(|x| x * 0.01), Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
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

/// Standard deviation of `f` over 40 000 draws of the inputs `v` with `s`, the pair (0, 1) linked by `rho`.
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

#[test]
fn std_dev_agrees_with_a_fixed_seed_monte_carlo_run() {
    // Given five functions, one with linked inputs, then std_dev is within 3 % of a Monte Carlo run.
    let rel = |v: &[f64]| -> Vec<f64> { v.iter().map(|a| a * 0.01).collect() };

    // linked inputs: darcy_f and mass_flux with correlation 0.8
    let v = [0.02, 300.0, 0.05, 50.0];
    let s: [f64; 4] = [2e-4, 3.0, 5e-4, 0.5];
    let mut corr = [[0.0; 4]; 4];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[0][1] = 0.8;
    corr[1][0] = 0.8;
    let sd = friction_gradient_propagate(&v, &s, Some(&corr))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.8, &|x| {
        friction_gradient(x[0], x[1], x[2], x[3]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "friction linked {sd} {mc}");

    let v = [0.3, 100.0, 200.0];
    let s = rel(&v);
    let sd = muller_steinhagen_heck_gradient_propagate(&v, &[s[0], s[1], s[2]], None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        muller_steinhagen_heck_gradient(x[0], x[1], x[2]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "msh {sd} {mc}");

    let v = [0.3, 0.9, 1000.0, 1.0, 1e-3, 1.8e-5];
    let s = rel(&v);
    let mut sa = [0.0; 6];
    sa.copy_from_slice(&s);
    let sd = momentum_density_propagate(&v, &sa, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        momentum_density(x[0], x[1], phases_of(&x[2..6])).unwrap()
    });
    assert!(close(sd, mc, 0.03), "momentum {sd} {mc}");

    let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 1.2, 0.2];
    let s = rel(&v);
    let mut sa = [0.0; 8];
    sa.copy_from_slice(&s);
    let sd = drift_flux_void_fraction_propagate(&v, &sa, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        drift_flux_void_fraction(x[0], phases_of(&x[1..5]), x[5], x[6], x[7]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "drift {sd} {mc}");

    let v = [0.4, 1000.0, 1.0, 1e-3, 1.8e-5, 9.81, 0.5];
    let s = rel(&v);
    let mut sa = [0.0; 7];
    sa.copy_from_slice(&s);
    let sd = hydrostatic_gradient_propagate(&v, &sa, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&v, &s, 0.0, &|x| {
        hydrostatic_gradient(x[0], phases_of(&x[1..5]), x[5], x[6]).unwrap()
    });
    assert!(close(sd, mc, 0.03), "hydrostatic {sd} {mc}");
}

#[test]
fn gronnerud_corner_at_froude_one_is_not_below_the_monte_carlo_std_dev() {
    // Given a nominal point within 2 standard deviations of Froude = 1, when the _u function runs, then it
    // returns the result with the near_limit warning and std_dev at least 0.99 times that of Monte Carlo.
    for mass_flux in [690.0, 700.0, 710.0] {
        let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, mass_flux, 0.05, 9.81];
        let s: Vec<f64> = v.iter().map(|a| a * 0.01).collect();
        let mut sa = [0.0; 8];
        sa.copy_from_slice(&s);
        let p = gronnerud_multiplier_propagate(&v, &sa, None).unwrap();
        let w = p.output.warning.expect("near_limit");
        assert_eq!(w.input, "mass_flux");
        let mc = monte_carlo(&v, &s, 0.0, &|x| {
            gronnerud_multiplier(x[0], phases_of(&x[1..5]), x[5], x[6], x[7]).unwrap()
        });
        assert!(
            p.output.std_dev >= 0.99 * mc,
            "G {mass_flux}: {} {mc}",
            p.output.std_dev
        );
        // the _u form agrees with _propagate
        let u = gronnerud_multiplier_u(m(0.3), ph(), m(mass_flux), m(0.05), m(9.81)).unwrap();
        assert!(close(u.std_dev, p.output.std_dev, 1e-12));
        // the gradient form is the multiplier times dp_liquid_only
        let vg = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 100.0, mass_flux, 0.05, 9.81];
        let sg = vg.map(|a| a * 0.01);
        let pg = gronnerud_gradient_propagate(&vg, &sg, None).unwrap();
        assert!(pg.output.warning.is_some());
        let mcg = monte_carlo(&vg, &sg, 0.0, &|x| {
            gronnerud_gradient(x[0], phases_of(&x[1..5]), x[5], x[6], x[7], x[8]).unwrap()
        });
        assert!(
            pg.output.std_dev >= 0.99 * mcg,
            "gradient {} {mcg}",
            pg.output.std_dev
        );
    }
    // far from the seam there is no warning
    let r = gronnerud_multiplier_u(m(0.3), ph(), m(300.0), m(0.05), m(9.81)).unwrap();
    assert!(r.warning.is_none());
    let r = gronnerud_multiplier_u(m(0.3), ph(), m(3000.0), m(0.05), m(9.81)).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn gronnerud_corner_with_linked_inputs_is_not_below_the_monte_carlo_std_dev() {
    // Given mass_flux and rho_liquid linked (the Froude number depends on their ratio), when the
    // nominal point is at the corner, then std_dev is at least 0.99 times that of Monte Carlo.
    let vm = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 700.0, 0.05, 9.81];
    let sm = vm.map(|a| a * 0.01);
    let r = 0.9;
    let mut corr = [[0.0; 8]; 8];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[1][5] = r;
    corr[5][1] = r;
    let p = gronnerud_multiplier_propagate(&vm, &sm, Some(&corr)).unwrap();
    assert!(p.output.warning.is_some());
    // Monte Carlo order: rho_liquid and mass_flux first (they are linked)
    let w = [1000.0, 700.0, 0.3, 1.0, 1e-3, 1.8e-5, 0.05, 9.81];
    let s: Vec<f64> = w.iter().map(|a| a * 0.01).collect();
    let mc = monte_carlo(&w, &s, r, &|x| {
        gronnerud_multiplier(x[2], phases_of(&[x[0], x[3], x[4], x[5]]), x[1], x[6], x[7]).unwrap()
    });
    assert!(p.output.std_dev >= 0.99 * mc, "{} {mc}", p.output.std_dev);
}
