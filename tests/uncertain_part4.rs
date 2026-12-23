//! Uncertain forms of `void_slip` and `void_drift` (part 4).
//! Given/When/Then: each test names its criterion in its first comment line.
//! This file replays the part-4 rows of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits).

use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::uncertain::*;
use ricemath_fluid_twophase::void_drift::*;
use ricemath_fluid_twophase::void_slip::*;

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300) || (a == 0.0 && b == 0.0)
}

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, v * 0.01).unwrap()
}

fn ph() -> MeasuredPhases<f64> {
    Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap()
}

fn plain_ph() -> Phases<f64> {
    Phases::new(1000.0, 1.0, 1e-3, 1.8e-5).unwrap()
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
        "zivi_void_fraction" => go!(zivi_void_fraction_propagate, 5),
        "chisholm_void_fraction" => go!(chisholm_void_fraction_propagate, 5),
        "smith_void_fraction" => go!(smith_void_fraction_propagate, 5),
        "armand_void_fraction" => go!(armand_void_fraction_propagate, 5),
        "lockhart_martinelli_void_fraction" => go!(lockhart_martinelli_void_fraction_propagate, 5),
        "fauske_void_fraction" => go!(fauske_void_fraction_propagate, 5),
        "huq_loth_void_fraction" => go!(huq_loth_void_fraction_propagate, 5),
        "baroczy_void_fraction" => go!(baroczy_void_fraction_propagate, 5),
        "rouhani_axelsson_void_fraction" => go!(rouhani_axelsson_void_fraction_propagate, 8),
        "gregory_scott_void_fraction" => go!(gregory_scott_void_fraction_propagate, 5),
        "nicklin_wilkes_davidson_void_fraction" => {
            go!(nicklin_wilkes_davidson_void_fraction_propagate, 8)
        }
        "dix_void_fraction" => go!(dix_void_fraction_propagate, 8),
        "rouhani_axelsson_2_void_fraction" => go!(rouhani_axelsson_2_void_fraction_propagate, 9),
        _ => None,
    }
}

#[test]
fn reference_replay_matches_mpmath() {
    // Given each part-4 row of uncertain_reference.tsv, when replayed, then value, gradient and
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
    let p = plain_ph();
    let x = 0.3;
    macro_rules! same {
        ($u:ident, $plain:ident $(, $e:expr)*) => {{
            let r = $u(m(x), ph() $(, m($e))*).unwrap();
            let want = $plain(x, p $(, $e)*).unwrap();
            assert_eq!(r.value.to_bits(), want.to_bits(), stringify!($plain));
        }};
    }
    same!(zivi_void_fraction_u, zivi_void_fraction);
    same!(chisholm_void_fraction_u, chisholm_void_fraction);
    same!(smith_void_fraction_u, smith_void_fraction);
    same!(armand_void_fraction_u, armand_void_fraction);
    same!(
        lockhart_martinelli_void_fraction_u,
        lockhart_martinelli_void_fraction
    );
    same!(fauske_void_fraction_u, fauske_void_fraction);
    same!(huq_loth_void_fraction_u, huq_loth_void_fraction);
    same!(baroczy_void_fraction_u, baroczy_void_fraction);
    same!(gregory_scott_void_fraction_u, gregory_scott_void_fraction);
    same!(
        rouhani_axelsson_void_fraction_u,
        rouhani_axelsson_void_fraction,
        0.07,
        300.0,
        9.81
    );
    same!(
        nicklin_wilkes_davidson_void_fraction_u,
        nicklin_wilkes_davidson_void_fraction,
        300.0,
        0.05,
        9.81
    );
    same!(dix_void_fraction_u, dix_void_fraction, 0.07, 300.0, 9.81);
    same!(
        rouhani_axelsson_2_void_fraction_u,
        rouhani_axelsson_2_void_fraction,
        0.07,
        300.0,
        0.05,
        9.81
    );
    // f32 forms calculate in f64 and round once: the value is the plain f32 result
    let mf = |v: f32| Measured::new(v, v * 0.01).unwrap();
    let phf = Phases::new_u(mf(1000.0), mf(1.0), mf(1e-3), mf(1.8e-5)).unwrap();
    let r = huq_loth_void_fraction_u(mf(0.3), phf).unwrap();
    let plain =
        huq_loth_void_fraction(0.3_f32, Phases::new(1000.0_f32, 1.0, 1e-3, 1.8e-5).unwrap())
            .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
}

#[test]
fn exact_inputs_give_std_dev_zero_and_the_full_gradient() {
    // Given all inputs exact, when the _u function runs, then std_dev is 0; _propagate still gives
    // the full gradient and a negative std_dev is an error that names the input.
    let e = |v: f64| Measured::exact(v);
    let phe = Phases::new_u(e(1000.0), e(1.0), e(1e-3), e(1.8e-5)).unwrap();
    let r = smith_void_fraction_u(e(0.3), phe).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
    let p = zivi_void_fraction_propagate(&v, &[0.0; 5], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.gradient[0] > 0.0 && p.gradient[1] != 0.0 && p.gradient[2] != 0.0);
    let mut s = [0.0; 5];
    s[2] = -1.0;
    assert_eq!(
        zivi_void_fraction_propagate(&v, &s, None),
        Err(UncertainError::BadStdDev { input: "rho_gas" })
    );
}

#[test]
fn correlation_matrix_is_checked() {
    // Given a bad correlation matrix, when _propagate runs, then it is refused; a good one is used.
    let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
    let s = v.map(|x| x * 0.01);
    let mut r = [[0.0; 5]; 5];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let base = chisholm_void_fraction_propagate(&v, &s, Some(&r)).unwrap();
    assert_eq!(
        base,
        chisholm_void_fraction_propagate(&v, &s, None).unwrap()
    );
    r[1][2] = 0.9;
    assert!(matches!(
        chisholm_void_fraction_propagate(&v, &s, Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    r[2][1] = 0.9;
    let linked = chisholm_void_fraction_propagate(&v, &s, Some(&r)).unwrap();
    assert!(linked.output.std_dev != base.output.std_dev);
    r[2][2] = 2.0;
    assert!(matches!(
        chisholm_void_fraction_propagate(&v, &s, Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn near_limit_for_x_and_phases() {
    // Given a nominal x within 2 standard deviations of 0 or 1, or densities that are close, when the
    // _u function runs, then the full result comes with the near_limit warning that names the input.
    let r = zivi_void_fraction_u(Measured::new(0.01, 0.01).unwrap(), ph()).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("x"));
    let r = huq_loth_void_fraction_u(Measured::new(0.99, 0.01).unwrap(), ph()).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("x"));
    let near = Phases::new_u(
        Measured::new(1.01, 0.01).unwrap(),
        Measured::new(1.0, 0.01).unwrap(),
        m(1e-3),
        m(1.8e-5),
    )
    .unwrap();
    let r = gregory_scott_void_fraction_u(m(0.3), near).unwrap();
    assert!(r.warning.is_some());
    let r = zivi_void_fraction_u(m(0.3), ph()).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn infinite_slope_at_the_edge_is_unavailable_and_inside_is_normal() {
    // Given x at 0 or 1 with a standard deviation, when the function has an infinite slope in x there,
    // then the output is unavailable and names x; an exact x gives std_dev 0; inside the range it is normal.
    for x in [0.0, 1.0] {
        let r = lockhart_martinelli_void_fraction_u(Measured::new(x, 0.01).unwrap(), ph());
        assert!(matches!(r, Err(UncertainError::Unavailable(_))), "lm {x}");
        let r = baroczy_void_fraction_u(Measured::new(x, 0.01).unwrap(), ph());
        assert!(
            matches!(r, Err(UncertainError::Unavailable(_))),
            "baroczy {x}"
        );
        let r = lockhart_martinelli_void_fraction_u(Measured::exact(x), ph()).unwrap();
        assert_eq!(r.std_dev, 0.0);
    }
    let r = dix_void_fraction_u(
        Measured::new(1.0, 0.01).unwrap(),
        ph(),
        m(0.07),
        m(300.0),
        m(9.81),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = dix_void_fraction_u(
        Measured::new(0.0, 0.01).unwrap(),
        ph(),
        m(0.07),
        m(300.0),
        m(9.81),
    )
    .unwrap();
    assert!(r.std_dev > 0.0 && r.std_dev.is_finite());
    let v = [1.0, 1000.0, 1.0, 1e-3, 1.8e-5];
    assert!(matches!(
        baroczy_void_fraction_propagate(&v, &[0.0; 5], None),
        Err(UncertainError::Unavailable(_))
    ));
    let r = baroczy_void_fraction_u(Measured::new(0.999, 0.0006).unwrap(), ph()).unwrap();
    assert!(r.std_dev.is_finite() && r.warning.is_some());
}

/// A fixed-seed generator (xorshift64*) and a normal variate by the Box-Muller form.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

#[test]
fn monte_carlo_agrees_with_the_propagated_std_dev() {
    // Given inputs with a 1 % std_dev (rho_liquid and rho_gas linked at 0.8 in the last case), when 40000
    // fixed-seed samples run through the plain function, then the sample std_dev is within 3 % of std_dev.
    let nominal = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
    let extra = [0.07, 300.0, 9.81];
    let run = |name: &str, linked: bool| {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let n_in = if name == "dix" { 8 } else { 5 };
        let mut v = nominal.to_vec();
        if n_in == 8 {
            v.extend(extra);
        }
        let s: Vec<f64> = v.iter().map(|a| a * 0.01).collect();
        let mut corr = vec![vec![0.0; n_in]; n_in];
        for (i, row) in corr.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        if linked {
            corr[1][2] = 0.8;
            corr[2][1] = 0.8;
        }
        let (mut sum, mut sum2) = (0.0, 0.0);
        let count = 40000;
        for _ in 0..count {
            let z: Vec<f64> = (0..n_in).map(|_| rng.normal()).collect();
            let mut d: Vec<f64> = z.clone();
            if linked {
                d[2] = 0.8 * z[1] + 0.6 * z[2];
            }
            let a: Vec<f64> = (0..n_in).map(|i| v[i] + s[i] * d[i]).collect();
            let p = Phases::new(a[1], a[2], a[3], a[4]).unwrap();
            let y = match name {
                "smith" => smith_void_fraction(a[0], p).unwrap(),
                "huq" => huq_loth_void_fraction(a[0], p).unwrap(),
                "lm" => lockhart_martinelli_void_fraction(a[0], p).unwrap(),
                "baroczy" => baroczy_void_fraction(a[0], p).unwrap(),
                _ => dix_void_fraction(a[0], p, a[5], a[6], a[7]).unwrap(),
            };
            sum += y;
            sum2 += y * y;
        }
        let mean = sum / f64::from(count);
        let mc = (sum2 / f64::from(count) - mean * mean).sqrt();
        let c: Vec<Vec<f64>> = corr;
        let sd = if n_in == 5 {
            let mut r = [[0.0; 5]; 5];
            for i in 0..5 {
                for j in 0..5 {
                    r[i][j] = c[i][j];
                }
            }
            let a: [f64; 5] = v.clone().try_into().unwrap();
            let ss: [f64; 5] = s.clone().try_into().unwrap();
            let f = match name {
                "smith" => smith_void_fraction_propagate,
                "huq" => huq_loth_void_fraction_propagate,
                "lm" => lockhart_martinelli_void_fraction_propagate,
                _ => baroczy_void_fraction_propagate,
            };
            f(&a, &ss, Some(&r)).unwrap().output.std_dev
        } else {
            let mut r = [[0.0; 8]; 8];
            for i in 0..8 {
                for j in 0..8 {
                    r[i][j] = c[i][j];
                }
            }
            let a: [f64; 8] = v.clone().try_into().unwrap();
            let ss: [f64; 8] = s.clone().try_into().unwrap();
            dix_void_fraction_propagate(&a, &ss, Some(&r))
                .unwrap()
                .output
                .std_dev
        };
        assert!(
            (mc - sd).abs() <= 0.03 * sd,
            "{name} linked {linked}: mc {mc} sd {sd}"
        );
    };
    run("smith", false);
    run("huq", true);
    run("lm", false);
    run("baroczy", true);
    run("dix", true);
}
