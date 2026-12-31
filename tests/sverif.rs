//! SVERIF 2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and checks of the
//! statements of `docs/sverif/dod.md`. The expected values come from the oracle script, never
//! from the crate.

mod common;

use ricemath_fluid_twophase::{
    Error, Float, Phases, basic, chisholm, flow, friedel, gradient, separated, void_drift,
    void_slip,
};

type R<T> = Result<T, Error>;

fn call<T: Float>(name: &str, a: &[T]) -> Option<R<T>> {
    let p = |i| common::phases(a, i);
    Some(match name {
        "homogeneous_void_fraction" => p(1).and_then(|p| basic::homogeneous_void_fraction(a[0], p)),
        "homogeneous_density" => p(1).and_then(|p| basic::homogeneous_density(a[0], p)),
        "mcadams_viscosity" => p(1).and_then(|p| basic::mcadams_viscosity(a[0], p)),
        "lockhart_martinelli_xtt" => p(1).and_then(|p| basic::lockhart_martinelli_xtt(a[0], p)),
        "slip_void_fraction" => p(1).and_then(|p| basic::slip_void_fraction(a[0], p, a[5])),
        "zivi_void_fraction" => p(1).and_then(|p| void_slip::zivi_void_fraction(a[0], p)),
        "chisholm_void_fraction" => p(1).and_then(|p| void_slip::chisholm_void_fraction(a[0], p)),
        "smith_void_fraction" => p(1).and_then(|p| void_slip::smith_void_fraction(a[0], p)),
        "armand_void_fraction" => p(1).and_then(|p| void_slip::armand_void_fraction(a[0], p)),
        "lockhart_martinelli_void_fraction" => {
            p(1).and_then(|p| void_slip::lockhart_martinelli_void_fraction(a[0], p))
        }
        "drift_flux_void_fraction" => {
            p(1).and_then(|p| void_drift::drift_flux_void_fraction(a[0], p, a[5], a[6], a[7]))
        }
        "rouhani_axelsson_void_fraction" => {
            p(1).and_then(|p| void_drift::rouhani_axelsson_void_fraction(a[0], p, a[5], a[6], a[7]))
        }
        "martinelli_parameter" => chisholm::martinelli_parameter(a[0], a[1]),
        "chisholm_liquid_multiplier" => chisholm::chisholm_liquid_multiplier(a[0], a[1]),
        "chisholm_gas_multiplier" => chisholm::chisholm_gas_multiplier(a[0], a[1]),
        "lockhart_martinelli_gradient" => chisholm::lockhart_martinelli_gradient(a[0], a[1], a[2]),
        "friedel_multiplier" => p(1).and_then(|p| {
            friedel::friedel_multiplier(a[0], p, a[5], a[6], a[7], a[8], a[9], a[10])
        }),
        "two_phase_froude_number" => friedel::two_phase_froude_number(a[0], a[1], a[2], a[3]),
        "two_phase_weber_number" => friedel::two_phase_weber_number(a[0], a[1], a[2], a[3]),
        "friction_gradient" => gradient::friction_gradient(a[0], a[1], a[2], a[3]),
        "muller_steinhagen_heck_gradient" => {
            gradient::muller_steinhagen_heck_gradient(a[0], a[1], a[2])
        }
        "void_weighted_density" => p(1).and_then(|p| separated::void_weighted_density(a[0], p)),
        "momentum_density" => p(2).and_then(|p| separated::momentum_density(a[0], a[1], p)),
        "hydrostatic_gradient" => {
            p(1).and_then(|p| separated::hydrostatic_gradient(a[0], p, a[5], a[6]))
        }
        "gas_velocity" => p(2).and_then(|p| separated::gas_velocity(a[0], a[1], p, a[6])),
        "liquid_velocity" => p(2).and_then(|p| separated::liquid_velocity(a[0], a[1], p, a[6])),
        "superficial_gas_velocity" => {
            p(1).and_then(|p| flow::superficial_gas_velocity(a[0], p, a[5]))
        }
        "superficial_liquid_velocity" => {
            p(1).and_then(|p| flow::superficial_liquid_velocity(a[0], p, a[5]))
        }
        "equilibrium_quality" => flow::equilibrium_quality(a[0], a[1], a[2]),
        "slip_quality" => p(1).and_then(|p| flow::slip_quality(a[0], p, a[5])),
        "slip_ratio" => p(2).and_then(|p| flow::slip_ratio(a[0], a[1], p)),
        _ => return call_2(name, a),
    })
}

/// The 16 functions whose oracles are in `tools/oracle/gen_*.py`.
fn call_2<T: Float>(name: &str, a: &[T]) -> Option<R<T>> {
    let p = |i| common::phases(a, i);
    Some(match name {
        "chisholm_b_coefficient" => chisholm::chisholm_b_coefficient(a[0], a[1]),
        "chisholm_b_multiplier" => chisholm::chisholm_b_multiplier(a[0], a[1], a[2], a[3]),
        "chisholm_b_gradient" => chisholm::chisholm_b_gradient(a[0], a[1], a[2], a[3]),
        "gregory_scott_void_fraction" => {
            p(1).and_then(|p| void_drift::gregory_scott_void_fraction(a[0], p))
        }
        "nicklin_wilkes_davidson_void_fraction" => p(1).and_then(|p| {
            void_drift::nicklin_wilkes_davidson_void_fraction(a[0], p, a[5], a[6], a[7])
        }),
        "dix_void_fraction" => {
            p(1).and_then(|p| void_drift::dix_void_fraction(a[0], p, a[5], a[6], a[7]))
        }
        "rouhani_axelsson_2_void_fraction" => p(1).and_then(|p| {
            void_drift::rouhani_axelsson_2_void_fraction(a[0], p, a[5], a[6], a[7], a[8])
        }),
        "drift_flux_quality" => {
            p(1).and_then(|p| flow::drift_flux_quality(a[0], p, a[5], a[6], a[7]))
        }
        "total_superficial_velocity" => {
            p(1).and_then(|p| flow::total_superficial_velocity(a[0], p, a[5]))
        }
        "gronnerud_multiplier" => {
            p(1).and_then(|p| gradient::gronnerud_multiplier(a[0], p, a[5], a[6], a[7]))
        }
        "gronnerud_gradient" => {
            p(1).and_then(|p| gradient::gronnerud_gradient(a[0], p, a[5], a[6], a[7], a[8]))
        }
        "acceleration_pressure_change" => p(3).and_then(|pi| {
            p(9).and_then(|po| {
                separated::acceleration_pressure_change(a[0], a[1], a[2], pi, a[7], a[8], po)
            })
        }),
        "homogeneous_acceleration_pressure_change" => p(2).and_then(|pi| {
            p(7).and_then(|po| {
                separated::homogeneous_acceleration_pressure_change(a[0], a[1], pi, a[6], po)
            })
        }),
        "fauske_void_fraction" => p(1).and_then(|p| void_slip::fauske_void_fraction(a[0], p)),
        "huq_loth_void_fraction" => p(1).and_then(|p| void_slip::huq_loth_void_fraction(a[0], p)),
        "baroczy_void_fraction" => p(1).and_then(|p| void_slip::baroczy_void_fraction(a[0], p)),
        _ => return None,
    })
}

/// D1.5: each of the 47 functions is reachable through a one-line root `use`.
#[test]
fn all_47_functions_at_crate_root() {
    macro_rules! root {
        ($($name:ident),* $(,)?) => {{
            let mut n = 0_usize;
            $({
                use ricemath_fluid_twophase::$name;
                let _f = $name::<f64>;
                n += 1;
            })*
            n
        }};
    }
    let n = root!(
        homogeneous_void_fraction,
        homogeneous_density,
        mcadams_viscosity,
        lockhart_martinelli_xtt,
        slip_void_fraction,
        zivi_void_fraction,
        chisholm_void_fraction,
        smith_void_fraction,
        armand_void_fraction,
        lockhart_martinelli_void_fraction,
        fauske_void_fraction,
        huq_loth_void_fraction,
        baroczy_void_fraction,
        drift_flux_void_fraction,
        rouhani_axelsson_void_fraction,
        gregory_scott_void_fraction,
        nicklin_wilkes_davidson_void_fraction,
        dix_void_fraction,
        rouhani_axelsson_2_void_fraction,
        martinelli_parameter,
        chisholm_liquid_multiplier,
        chisholm_gas_multiplier,
        lockhart_martinelli_gradient,
        chisholm_b_coefficient,
        chisholm_b_multiplier,
        chisholm_b_gradient,
        friedel_multiplier,
        two_phase_froude_number,
        two_phase_weber_number,
        friction_gradient,
        muller_steinhagen_heck_gradient,
        gronnerud_multiplier,
        gronnerud_gradient,
        void_weighted_density,
        momentum_density,
        acceleration_pressure_change,
        homogeneous_acceleration_pressure_change,
        hydrostatic_gradient,
        gas_velocity,
        liquid_velocity,
        superficial_gas_velocity,
        superficial_liquid_velocity,
        total_superficial_velocity,
        drift_flux_quality,
        equilibrium_quality,
        slip_quality,
        slip_ratio,
    );
    assert_eq!(n, 47);
}

/// D2: the fresh points cover all 47 functions, 20 rows each.
#[test]
fn fresh_points_cover_47_functions() {
    let mut names: Vec<String> = rows().into_iter().map(|r| r[0].clone()).collect();
    assert_eq!(names.len(), 47 * 20);
    names.sort();
    for n in names.chunk_by(|a, b| a == b) {
        assert_eq!(n.len(), 20, "{}", n[0]);
    }
    names.dedup();
    assert_eq!(names.len(), 47, "{names:?}");
}

/// D2.18: route O (70 digits) and route S (120 digits) differ by less than 1e-45 relative at
/// every fresh point (column `rs`, written by the oracle script).
#[test]
fn fresh_points_route_s_agrees() {
    let mut worst = (0.0_f64, String::new());
    for r in rows() {
        assert_eq!(r.len(), 8, "{}: columns", r[0]);
        let rs = common::num(&r[7]);
        assert!(rs.is_finite() && rs >= 0.0, "{}: rs {}", r[0], r[7]);
        if rs > worst.0 {
            worst = (rs, r[0].clone());
        }
    }
    assert!(
        worst.0 < 1e-45,
        "route O and route S differ by {} in {}",
        worst.0,
        worst.1
    );
}

fn rows() -> Vec<Vec<String>> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function") && !l.starts_with("d3_"))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// The edge rows of the oracle script with the tag `tag` (`d3_13`, `d3_16`); the first column
/// is the function name without the tag.
fn edge_rows(tag: &str) -> Vec<Vec<String>> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let prefix = format!("{tag}:");
    text.lines()
        .filter_map(|l| l.strip_prefix(prefix.as_str()))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// Replays the edge rows `tag` in the type `T` against route O; returns the values.
fn replay_edge<T: Float>(tag: &str, o_col: usize, k_col: usize) -> Vec<(String, f64)> {
    let mut failures = Vec::new();
    let mut values = Vec::new();
    for r in edge_rows(tag) {
        assert_eq!(r.len(), 8, "{tag} {}: columns", r[0]);
        let a: Vec<T> = r[1]
            .split(' ')
            .map(|f| T::from_f64(common::num(f)))
            .collect();
        let (o, k) = (common::num(&r[o_col]), common::num(&r[k_col]));
        let rs = common::num(&r[7]);
        assert!(rs < 1e-45, "{tag} {}: route S differs by {rs}", r[1]);
        match run::<T>(&r[0], &a) {
            Ok(y) if common::within((y.to_f64() - o).abs(), k * common::eps::<T>() * o.abs()) => {
                values.push((r[0].clone(), y.to_f64()));
            }
            other => failures.push(format!(
                "{tag} {} {}: got {other:?}, oracle {o}",
                r[0], r[1]
            )),
        }
    }
    common::finish(tag, &failures);
    values
}

/// The absolute scale `S` of the bound `k eps (|o| + S)` of `spec/gradient.yaml` and
/// `spec/chisholm_b.yaml` for `dp_gas_only < dp_liquid_only` (finding F5, D2.17): the sum of the
/// magnitudes of the terms that cancel. `None` (bound `k eps |o|`) for other rows and functions.
fn cancel_scale(name: &str, a: &[f64]) -> Option<f64> {
    let msh = name == "muller_steinhagen_heck_gradient";
    if !(msh || name == "chisholm_b_multiplier" || name == "chisholm_b_gradient") {
        return None;
    }
    let (x, dl, dg) = (a[0], a[1], a[2]);
    if dg >= dl {
        return None;
    }
    if msh {
        let c = (1.0 - x).cbrt();
        return Some((dl + 2.0 * (dl - dg) * x) * c + dg * x * x * x);
    }
    let gamma = dg.sqrt() / dl.sqrt();
    let b = chisholm::chisholm_b_coefficient(gamma, a[3]).ok()?;
    let s = 1.0 + (1.0 - gamma * gamma) * (b * (x * (1.0 - x)).powf(0.875) + x.powf(1.75));
    Some(if name == "chisholm_b_gradient" {
        s * dl
    } else {
        s
    })
}

/// Replays every fresh row in the type `T`; `o_col` is the oracle column, `k_col` its factor.
fn replay_fresh<T: Float>(o_col: usize, k_col: usize) {
    let mut failures = Vec::new();
    let (mut count, mut cancel_rows) = (0, 0);
    for r in rows() {
        let a: Vec<T> = r[1]
            .split(' ')
            .map(|f| T::from_f64(common::num(f)))
            .collect();
        let (o, k) = (common::num(&r[o_col]), common::num(&r[k_col]));
        let Some(got) = call::<T>(&r[0], &a) else {
            failures.push(format!("{}: no call", r[0]));
            continue;
        };
        count += 1;
        let args: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        let scale = match cancel_scale(&r[0], &args) {
            Some(s) => {
                cancel_rows += 1;
                s
            }
            None => 0.0,
        };
        match got {
            Ok(y)
                if common::within(
                    (y.to_f64() - o).abs(),
                    k * common::eps::<T>() * (o.abs() + scale),
                ) => {}
            other => failures.push(format!("{} {}: got {other:?}, oracle {o}", r[0], r[1])),
        }
    }
    assert_eq!(count, 47 * 20, "fresh rows");
    assert!(
        cancel_rows >= 15,
        "{cancel_rows} rows with dp_gas < dp_liquid"
    );
    common::finish("fresh_points.tsv", &failures);
}

#[test]
fn fresh_points_f64() {
    replay_fresh::<f64>(2, 4);
}

#[test]
fn fresh_points_f32() {
    replay_fresh::<f32>(3, 5);
}

#[test]
fn fresh_points_header_and_no_fixture_rows() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py 20"));
    assert!(first.contains(" mpmath ") && first.contains(" upstream "));
    let mut fixtures = String::new();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let tsv = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv"));
        if name.starts_with("values") && tsv {
            fixtures += &std::fs::read_to_string(path).unwrap();
        }
    }
    assert_ne!(fixtures.len(), 0, "no fixture values");
    for r in rows() {
        let needle = format!("{}\t{}\t", r[0], r[1]);
        assert!(
            !fixtures.contains(&needle),
            "fixture row repeated: {}",
            r[0]
        );
    }
}

fn ph<T: Float>() -> Phases<T> {
    Phases::new(
        T::from_f64(958.0),
        T::from_f64(0.6),
        T::from_f64(2.8e-4),
        T::from_f64(1.2e-5),
    )
    .unwrap()
}

fn invalid_name<T: Float>(r: R<T>) -> Option<&'static str> {
    match r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

// D3.3
#[test]
fn xtt_no_value_at_zero_quality() {
    assert!(matches!(
        basic::lockhart_martinelli_xtt(0.0_f64, ph()),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(
        void_slip::lockhart_martinelli_void_fraction(0.0_f64, ph()).unwrap(),
        0.0
    );
}

// D3.4 and D4.6
#[test]
fn smith_ends_f64_f32() {
    assert_eq!(void_slip::smith_void_fraction(0.0_f64, ph()).unwrap(), 0.0);
    assert_eq!(void_slip::smith_void_fraction(0.0_f32, ph()).unwrap(), 0.0);
    assert!(common::close(
        void_slip::smith_void_fraction(1.0_f64, ph()).unwrap(),
        1.0,
        4.0
    ));
    assert!(common::close(
        void_slip::smith_void_fraction(1.0_f32, ph()).unwrap(),
        1.0,
        4.0
    ));
}

// D3.5: the quality argument rejects the five bad values with the name `x`.
#[test]
fn bad_quality_names_x() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.1] {
        let p = ph::<f64>();
        let calls: Vec<(&str, R<f64>)> = vec![
            (
                "homogeneous_void_fraction",
                basic::homogeneous_void_fraction(bad, p),
            ),
            ("slip_void_fraction", basic::slip_void_fraction(bad, p, 2.0)),
            ("zivi", void_slip::zivi_void_fraction(bad, p)),
            ("smith", void_slip::smith_void_fraction(bad, p)),
            ("armand", void_slip::armand_void_fraction(bad, p)),
            (
                "lm_void",
                void_slip::lockhart_martinelli_void_fraction(bad, p),
            ),
            (
                "friedel",
                friedel::friedel_multiplier(bad, p, 0.07, 500.0, 0.02, 0.02, 0.02, 9.8),
            ),
            (
                "msh",
                gradient::muller_steinhagen_heck_gradient(bad, 1.0, 2.0),
            ),
            (
                "superficial_gas",
                flow::superficial_gas_velocity(bad, p, 500.0),
            ),
        ];
        for (n, r) in calls {
            assert_eq!(invalid_name(r), Some("x"), "{n} at {bad}");
        }
    }
}

// D3.8
#[test]
fn phases_new_checks() {
    let n = |a: f64, b: f64, c: f64, d: f64| invalid_name(Phases::new(a, b, c, d).map(|_| 0.0));
    assert_eq!(n(1.0, 1.0, 2.0, 1.0), Some("rho_gas"));
    assert_eq!(n(1.0, 0.5, 1.0, 2.0), Some("mu_gas"));
    assert!(Phases::new(10.0_f64, 0.5, 1.0, 1.0).is_ok());
    for bad in [f64::NAN, 0.0, -1.0, f64::INFINITY] {
        assert_eq!(n(bad, 0.5, 1.0, 0.5), Some("rho_liquid"));
        assert_eq!(n(10.0, bad, 1.0, 0.5), Some("rho_gas"));
        assert_eq!(n(10.0, 0.5, bad, 0.5), Some("mu_liquid"));
        assert_eq!(n(10.0, 0.5, 1.0, bad), Some("mu_gas"));
    }
}

// D3.11 and D3.12
#[test]
fn f32_overflow_is_no_value_and_small_gradient_is_kept() {
    // The dod.md example (dp = 1e30 in f32) does not overflow: 22e30 < f32::MAX (a statement error).
    assert!(common::close(
        chisholm::lockhart_martinelli_gradient(1e30_f32, 1e30, 20.0).unwrap(),
        22e30_f32,
        16.0
    ));
    // A real overflow: 1 + C / X + 1 / X^2 at X = 1e-30 is 1e60.
    assert!(
        chisholm::chisholm_liquid_multiplier(1e-30_f64, 20.0)
            .unwrap()
            .is_finite()
    );
    assert!(matches!(
        chisholm::chisholm_liquid_multiplier(1e-30_f32, 20.0),
        Err(Error::NoValue { .. })
    ));
    assert!(
        friedel::two_phase_froude_number(1e20_f64, 1.0, 0.1, 9.8)
            .unwrap()
            .is_finite()
    );
    assert!(matches!(
        friedel::two_phase_froude_number(1e20_f32, 1.0, 0.1, 9.8),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        friedel::two_phase_weber_number(1e20_f32, 1.0, 0.1, 0.07),
        Err(Error::NoValue { .. })
    ));
    // 1e-30 + 20 * 1e-30 + 1e-30 = 22e-30 for C = 20; the f32 result must not be zero.
    let y = chisholm::lockhart_martinelli_gradient(1e-30_f32, 1e-30, 20.0).unwrap();
    assert!(common::close(y, 22e-30_f32, 16.0), "{y}");
}

// D3.2
#[test]
fn slip_ratio_rejects_closed_alpha_ends() {
    for alpha in [0.0_f64, 1.0] {
        assert!(
            invalid_name(flow::slip_ratio(0.3, alpha, ph())).is_some(),
            "alpha {alpha}"
        );
    }
    assert!(flow::slip_ratio(0.3, f64::from_bits(1.0_f64.to_bits() - 1), ph()).is_ok());
    assert!(flow::slip_ratio(0.3, 1e-6, ph()).is_ok());
}

// D4.4, D4.7, D4.9 and D4.14 (route P, 100 points)
#[test]
fn properties() {
    // A density ratio of 10 keeps alpha away from 1, so the inverse pair is well conditioned.
    let p = Phases::new(958.0_f64, 100.0, 2.8e-4, 1.2e-5).unwrap();
    for i in 1..80 {
        let x = f64::from(i) / 100.0;
        let s = 0.5 + f64::from(i) / 20.0;
        let alpha = basic::slip_void_fraction(x, p, s).unwrap();
        assert!(
            common::close(flow::slip_quality(alpha, p, s).unwrap(), x, 8.0),
            "inverse at {x}"
        );
        assert!(
            common::close(flow::slip_ratio(x, alpha, p).unwrap(), s, 8.0),
            "ratio at {x}"
        );
        let hom = basic::homogeneous_void_fraction(x, p).unwrap();
        assert!(
            common::close(basic::slip_void_fraction(x, p, 1.0).unwrap(), hom, 4.0),
            "S=1 at {x}"
        );
        let (jg, jl) = (
            flow::superficial_gas_velocity(x, p, 400.0).unwrap(),
            flow::superficial_liquid_velocity(x, p, 400.0).unwrap(),
        );
        let total = flow::total_superficial_velocity(x, p, 400.0).unwrap();
        assert!(common::close(jg + jl, total, 4.0), "sum at {x}");
        let (a, b) = (f64::from(i), 1.0 + f64::from(i) * 3.0);
        let m = chisholm::martinelli_parameter(a, b).unwrap();
        assert!(common::close(
            m,
            1.0 / chisholm::martinelli_parameter(b, a).unwrap(),
            4.0
        ));
        let (ug, ul) = (
            separated::gas_velocity(x, alpha, p, 400.0).unwrap(),
            separated::liquid_velocity(x, alpha, p, 400.0).unwrap(),
        );
        assert!(
            common::close(ug / ul, s, 8.0),
            "phase velocity ratio at {x}"
        );
    }
}

// D3.15
#[test]
fn error_display_names_input() {
    let e = basic::homogeneous_void_fraction(f64::NAN, ph()).unwrap_err();
    assert!(format!("{e}").contains('x'));
    let e = basic::lockhart_martinelli_xtt(0.0_f64, ph()).unwrap_err();
    assert_ne!(format!("{e}"), "");
}

// D5.8: the cgo binding exposes each of the 47 functions (the Go name is the CamelCase name).
#[test]
fn cgo_exposes_every_function() {
    let spec_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let cgo = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/go/cgo/fluidtwophasecgo.go"
    ))
    .unwrap();
    let mut missing = Vec::new();
    for e in std::fs::read_dir(spec_dir).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
        if text.lines().any(|l| {
            l == "status: planned"
                || l == "module: critical_fittings"
                || l == "module: boiling_condensation"
        }) {
            continue;
        }
        let Some(line) = text.lines().find(|l| l.starts_with("functions: [")) else {
            continue;
        };
        for name in line
            .trim_start_matches("functions: [")
            .trim_end_matches(']')
            .split(',')
        {
            let camel: String = name
                .trim()
                .split('_')
                .map(|w| w[..1].to_uppercase() + &w[1..])
                .collect();
            if !cgo.contains(&format!("func {camel}")) {
                missing.push(camel);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} missing in go/cgo: {missing:?}",
        missing.len()
    );
}

fn spec_files() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let mut v: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&p).unwrap())
        })
        .filter(|(_, t)| {
            !t.lines().any(|l| {
                l == "status: planned"
                    || l == "module: critical_fittings"
                    || l == "module: boiling_condensation"
            })
        })
        .filter(|(n, _)| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("yaml"))
        })
        .collect();
    v.sort();
    v
}

fn spec_functions() -> Vec<String> {
    let mut out = Vec::new();
    for (_, text) in spec_files() {
        if let Some(line) = text.lines().find(|l| l.starts_with("functions: [")) {
            out.extend(
                line.trim_start_matches("functions: [")
                    .trim_end_matches(']')
                    .split(',')
                    .map(|s| s.trim().to_owned()),
            );
        }
    }
    out
}

/// Every void fraction correlation of D4.1 at quality `x` (drift forms at G = 400, D = 0.02).
fn voids(x: f64, p: Phases<f64>) -> Vec<(&'static str, R<f64>)> {
    use void_drift as vd;
    let (g, sigma, d, gm) = (9.80665, 0.0589, 0.02, 400.0);
    vec![
        ("homogeneous", basic::homogeneous_void_fraction(x, p)),
        ("zivi", void_slip::zivi_void_fraction(x, p)),
        ("chisholm", void_slip::chisholm_void_fraction(x, p)),
        ("smith", void_slip::smith_void_fraction(x, p)),
        ("armand", void_slip::armand_void_fraction(x, p)),
        ("lm", void_slip::lockhart_martinelli_void_fraction(x, p)),
        ("fauske", void_slip::fauske_void_fraction(x, p)),
        ("huq_loth", void_slip::huq_loth_void_fraction(x, p)),
        ("baroczy", void_slip::baroczy_void_fraction(x, p)),
        (
            "drift_flux",
            vd::drift_flux_void_fraction(x, p, gm, 1.13, 0.2),
        ),
        ("ra", vd::rouhani_axelsson_void_fraction(x, p, sigma, gm, g)),
        ("gs", vd::gregory_scott_void_fraction(x, p)),
        (
            "nwd",
            vd::nicklin_wilkes_davidson_void_fraction(x, p, gm, d, g),
        ),
        ("dix", vd::dix_void_fraction(x, p, sigma, gm, g)),
        (
            "ra_2",
            vd::rouhani_axelsson_2_void_fraction(x, p, sigma, gm, d, g),
        ),
    ]
}

/// The two density ratios of the D4 grids: 1600 (water and steam) and 9.6 (high pressure).
fn two_phases() -> [Phases<f64>; 2] {
    [ph(), Phases::new(958.0_f64, 100.0, 2.8e-4, 1.2e-5).unwrap()]
}

// D4.1 and D4.12: every void fraction rises with x on 200 points inside (0, 1) and stays in
// [0, 1]; alpha + (1 - alpha) = 1.
#[test]
fn void_fractions_rise_and_stay_in_unit_range() {
    let mut failures = Vec::new();
    for p in two_phases() {
        let mut last: Vec<f64> = vec![f64::NEG_INFINITY; voids(0.5, p).len()];
        for i in 1..=200 {
            let x = f64::from(i) / 201.0;
            for (k, (n, r)) in voids(x, p).into_iter().enumerate() {
                let Ok(a) = r else {
                    failures.push(format!("{n} at {x}: {r:?}"));
                    continue;
                };
                if !(0.0..=1.0).contains(&a) || (a + (1.0 - a)).to_bits() != 1.0_f64.to_bits() {
                    failures.push(format!("{n} at {x}: {a} not in [0, 1]"));
                }
                if a < last[k] {
                    failures.push(format!("{n} falls at {x}: {} -> {a}", last[k]));
                }
                last[k] = a;
            }
        }
    }
    common::finish("D4.1", &failures);
}

// D4.2: the Chisholm liquid multiplier falls with X, the gas multiplier rises; Friedel >= 1.
#[test]
fn multipliers_monotone_and_friedel_at_least_one() {
    for c in [20.0_f64, 12.0, 10.0, 5.0] {
        let (mut l0, mut g0) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 1..=200 {
            let xm = 10f64.powf(-3.0 + 6.0 * f64::from(i) / 200.0);
            let l = chisholm::chisholm_liquid_multiplier(xm, c).unwrap();
            let g = chisholm::chisholm_gas_multiplier(xm, c).unwrap();
            assert!(l < l0 && g > g0, "C {c} X {xm}: {l} {g}");
            (l0, g0) = (l, g);
        }
    }
    for p in two_phases() {
        for i in 1..=200 {
            let x = f64::from(i) / 201.0;
            for gm in [50.0, 400.0, 2000.0] {
                let phi = friedel::friedel_multiplier(x, p, 0.0589, gm, 0.02, 0.02, 0.018, 9.80665)
                    .unwrap();
                assert!(phi >= 1.0, "Friedel {phi} at x {x}, G {gm}");
            }
        }
    }
}

// D4.3: the homogeneous density falls with x (so with alpha) and equals the void weighted
// density at the homogeneous void fraction within 4 eps.
#[test]
fn homogeneous_density_matches_void_weighted() {
    for p in two_phases() {
        let mut last = f64::INFINITY;
        for i in 1..=200 {
            let x = f64::from(i) / 201.0;
            let rho = basic::homogeneous_density(x, p).unwrap();
            let alpha = basic::homogeneous_void_fraction(x, p).unwrap();
            let rv = separated::void_weighted_density(alpha, p).unwrap();
            assert!(rho < last, "density rises at {x}");
            // Condition number of rho(alpha) = alpha rho_g + (1 - alpha) rho_l in alpha.
            let cond = alpha * (p.rho_liquid() - p.rho_gas()) / rho;
            assert!(
                common::close(rv, rho, 4.0 * (1.0 + cond)),
                "x {x}: {rv} {rho}"
            );
            last = rho;
        }
    }
}

// D4.5: drift_flux_quality inverts drift_flux_void_fraction within 16 eps.
#[test]
fn drift_flux_quality_inverts_void_fraction() {
    for p in two_phases() {
        for i in 1..=100 {
            let x = f64::from(i) / 101.0;
            let (c0, v) = (1.0 + f64::from(i % 7) * 0.05, 0.05 * f64::from(i % 5));
            for gm in [100.0, 1500.0] {
                let alpha = void_drift::drift_flux_void_fraction(x, p, gm, c0, v).unwrap();
                let back = flow::drift_flux_quality(alpha, p, gm, c0, v).unwrap();
                // Condition number of x(alpha) = alpha (c0 q + d) / (1 - alpha c0 p) in alpha.
                let pp = (p.rho_liquid() - p.rho_gas()) / p.rho_liquid();
                let cond = 1.0 / (1.0 - alpha * c0 * pp);
                assert!(
                    common::close(back, x, 16.0 * (1.0 + cond)),
                    "x {x} c0 {c0} v {v}: {back}"
                );
            }
        }
    }
}

// D4.6: the limits at the single-phase ends.
#[test]
fn single_phase_limits() {
    let p = ph::<f64>();
    for (n, r) in voids(0.0, p) {
        assert_eq!(r, Ok(0.0), "{n} at x = 0");
    }
    // The first nine are slip forms; Armand (S = 0.833 limit) does not reach 1.
    for (n, r) in voids(1.0, p)
        .into_iter()
        .take(9)
        .filter(|(n, _)| *n != "armand")
    {
        assert!(common::close(r.unwrap(), 1.0, 4.0), "{n} at x = 1: {r:?}");
    }
    // Multipliers at the single-phase ends.
    assert_eq!(
        friedel::friedel_multiplier(0.0, p, 0.0589, 400.0, 0.02, 0.02, 0.018, 9.80665),
        Ok(1.0)
    );
    assert_eq!(
        gradient::gronnerud_multiplier(0.0, p, 400.0, 0.02, 9.80665),
        Ok(1.0)
    );
    assert_eq!(
        gradient::muller_steinhagen_heck_gradient(0.0, 3.0, 7.0),
        Ok(3.0)
    );
    assert!(common::close(
        gradient::muller_steinhagen_heck_gradient(1.0, 3.0, 7.0).unwrap(),
        7.0,
        4.0
    ));
    // The Lockhart-Martinelli gradient with dp_g = 0 is dp_l.
    for dpl in [1.0e-3, 2.5, 4.0e4] {
        assert_eq!(
            chisholm::lockhart_martinelli_gradient(dpl, 0.0, 20.0),
            Ok(dpl)
        );
    }
}

// D4.8: Zivi and Smith equal the slip form with their slip ratio within 16 eps.
#[test]
fn zivi_and_smith_are_slip_forms() {
    let k = void_slip::SMITH_K;
    for p in two_phases() {
        let r = p.rho_liquid() / p.rho_gas();
        for i in 1..=100 {
            let x = f64::from(i) / 101.0;
            let s_zivi = r.cbrt();
            let e = k * (1.0 - x) / x;
            let s_smith = k + (1.0 - k) * ((r + e) / (1.0 + e)).sqrt();
            let z = void_slip::zivi_void_fraction(x, p).unwrap();
            let s = void_slip::smith_void_fraction(x, p).unwrap();
            let zs = basic::slip_void_fraction(x, p, s_zivi).unwrap();
            let ss = basic::slip_void_fraction(x, p, s_smith).unwrap();
            assert!(common::close(z, zs, 16.0), "Zivi at {x}: {z} vs {zs}");
            assert!(common::close(s, ss, 16.0), "Smith at {x}: {s} vs {ss}");
        }
    }
}

// D4.9 and D4.11: superficial velocities and mass conservation of the phase velocities.
#[test]
fn superficial_velocities_and_mass_conservation() {
    for p in two_phases() {
        let (rg, rl) = (p.rho_gas(), p.rho_liquid());
        for i in 1..=100 {
            let x = f64::from(i) / 101.0;
            for gm in [50.0, 400.0, 3000.0] {
                let jg = flow::superficial_gas_velocity(x, p, gm).unwrap();
                let jl = flow::superficial_liquid_velocity(x, p, gm).unwrap();
                let total = flow::total_superficial_velocity(x, p, gm).unwrap();
                assert!(common::close(jg + jl, total, 4.0), "sum at {x}");
                assert!(common::close(jg, x * gm / rg, 4.0), "j_g at {x}");
                assert!(common::close(jl, (1.0 - x) * gm / rl, 4.0), "j_l at {x}");
                let alpha = basic::slip_void_fraction(x, p, 1.0 + f64::from(i) / 10.0).unwrap();
                let ug = separated::gas_velocity(x, alpha, p, gm).unwrap();
                let ul = separated::liquid_velocity(x, alpha, p, gm).unwrap();
                assert!(common::close(alpha * rg * ug, x * gm, 8.0), "gas at {x}");
                assert!(
                    common::close((1.0 - alpha) * rl * ul, (1.0 - x) * gm, 8.0),
                    "{x}"
                );
            }
        }
    }
}

// D4.13: scaling the length unit by k (G by 1/k^2, rho by 1/k^3, g and D by k) keeps Fr, We and
// X; the gradient scales by 1/k^2. Scaling the mass unit by m (G, rho, sigma, dp by m) keeps the
// dimensionless outputs; the gradient scales by m.
#[test]
fn units_invariance() {
    let (gm, rho, d, g, sigma, f) = (400.0_f64, 50.0, 0.02, 9.80665, 0.0589, 0.03);
    let fr = friedel::two_phase_froude_number(gm, rho, d, g).unwrap();
    let we = friedel::two_phase_weber_number(gm, rho, d, sigma).unwrap();
    let grad = gradient::friction_gradient(f, gm, d, rho).unwrap();
    for k in [3.0_f64, 0.1, 1000.0] {
        let fr2 = friedel::two_phase_froude_number(gm / k / k, rho / k.powi(3), d * k, g * k);
        let we2 = friedel::two_phase_weber_number(gm / k / k, rho / k.powi(3), d * k, sigma);
        let grad2 = gradient::friction_gradient(f, gm / k / k, d * k, rho / k.powi(3));
        assert!(common::close(fr2.unwrap(), fr, 8.0), "Fr, length {k}");
        assert!(common::close(we2.unwrap(), we, 8.0), "We, length {k}");
        assert!(
            common::close(grad2.unwrap(), grad / k / k, 8.0),
            "grad, {k}"
        );
        let m = k;
        let fr3 = friedel::two_phase_froude_number(gm * m, rho * m, d, g).unwrap();
        let we3 = friedel::two_phase_weber_number(gm * m, rho * m, d, sigma * m).unwrap();
        let grad3 = gradient::friction_gradient(f, gm * m, d, rho * m).unwrap();
        assert!(common::close(fr3, fr, 8.0), "Fr, mass {m}");
        assert!(common::close(we3, we, 8.0), "We, mass {m}");
        assert!(common::close(grad3, grad * m, 8.0), "gradient, mass {m}");
        let xm = chisholm::martinelli_parameter(120.0, 7.0).unwrap();
        let xm3 = chisholm::martinelli_parameter(120.0 * m, 7.0 * m).unwrap();
        assert!(common::close(xm3, xm, 8.0), "X, pressure {m}");
        let lm = chisholm::lockhart_martinelli_gradient(120.0, 7.0, 20.0).unwrap();
        let lm3 = chisholm::lockhart_martinelli_gradient(120.0 * m, 7.0 * m, 20.0).unwrap();
        assert!(common::close(lm3, lm * m, 8.0), "LM gradient, pressure {m}");
        // Mass scaling of the phases (rho and mu by m) keeps quality-based outputs.
        let p = ph::<f64>();
        let pm = Phases::new(958.0 * m, 0.6 * m, 2.8e-4 * m, 1.2e-5 * m).unwrap();
        for i in 1..10 {
            let x = f64::from(i) / 10.0;
            let fm = |q, s, gq| friedel::friedel_multiplier(x, q, s, gq, d, 0.02, 0.018, g);
            let both = |h: fn(f64, Phases<f64>) -> R<f64>| (h(x, p), h(x, pm));
            let pairs = [
                both(basic::homogeneous_void_fraction),
                both(basic::lockhart_martinelli_xtt),
                both(void_slip::zivi_void_fraction),
                both(|x, q| flow::slip_quality(x, q, 2.0)),
                (fm(p, sigma, gm), fm(pm, sigma * m, gm * m)),
            ];
            for (j, (a, b)) in pairs.into_iter().enumerate() {
                assert!(
                    common::close(b.unwrap(), a.unwrap(), 8.0),
                    "{j} x {x} m {m}"
                );
            }
        }
    }
}

// D4.14: phi_g^2 = X^2 phi_l^2 within 16 eps at 79 points.
#[test]
fn gas_liquid_multiplier_relation() {
    for i in 1..80 {
        let (a, b) = (f64::from(i), 1.0 + f64::from(i) * 3.0);
        let xm = chisholm::martinelli_parameter(a, b).unwrap();
        for c in [20.0, 12.0, 10.0, 5.0] {
            let liq = chisholm::chisholm_liquid_multiplier(xm, c).unwrap();
            let gas = chisholm::chisholm_gas_multiplier(xm, c).unwrap();
            assert!(
                common::close(xm * xm * liq, gas, 16.0),
                "X {xm} C {c}: {gas}"
            );
        }
    }
}

// D4.15: the hydrostatic gradient follows sin_angle, is 0 at sin_angle = 0 and rho_mix g at 1.
#[test]
fn hydrostatic_sign_and_ends() {
    let p = ph::<f64>();
    let g = 9.80665;
    for alpha in [0.0, 0.1, 0.5, 0.97, 1.0] {
        let rho = separated::void_weighted_density(alpha, p).unwrap();
        assert_eq!(separated::hydrostatic_gradient(alpha, p, g, 0.0), Ok(0.0));
        let up = separated::hydrostatic_gradient(alpha, p, g, 1.0).unwrap();
        assert!(common::close(up, rho * g, 4.0), "alpha {alpha}");
        let down = separated::hydrostatic_gradient(alpha, p, g, -0.5).unwrap();
        assert!(down < 0.0 && up > 0.0, "sign at alpha {alpha}");
    }
}

// D4.16: the momentum density at the homogeneous void fraction is not smaller than the
// homogeneous density (it equals it within 16 eps, as the separated.yaml formula gives).
#[test]
fn momentum_density_at_homogeneous_alpha() {
    for p in two_phases() {
        for i in 1..=100 {
            let x = f64::from(i) / 101.0;
            let alpha = basic::homogeneous_void_fraction(x, p).unwrap();
            let rm = separated::momentum_density(x, alpha, p).unwrap();
            let rh = basic::homogeneous_density(x, p).unwrap();
            // Condition number of rho'(alpha) in alpha: alpha rho' |d(1/rho')/d alpha|.
            let (rg, rl) = (p.rho_gas(), p.rho_liquid());
            let d = -x * x / (alpha * alpha * rg)
                + (1.0 - x) * (1.0 - x) / ((1.0 - alpha).powi(2) * rl);
            let k = 16.0 * (1.0 + alpha * rm * d.abs());
            assert!(common::close(rm, rh, k), "x {x}: {rm} vs {rh}");
            assert!(rm >= rh * (1.0 - k * f64::EPSILON), "x {x}");
        }
        // The spec domain of alpha is open, so x = 0 and x = 1 are rejected with the name
        // alpha; the equality is checked next to the ends instead.
        for x in [0.0, 1.0] {
            let alpha = basic::homogeneous_void_fraction(x, p).unwrap();
            assert_eq!(
                invalid_name(separated::momentum_density(x, alpha, p)),
                Some("alpha"),
                "end x {x}"
            );
        }
        for x in [1e-9, 1.0 - 1e-9] {
            let alpha = basic::homogeneous_void_fraction(x, p).unwrap();
            let rh = basic::homogeneous_density(x, p).unwrap();
            let rm = separated::momentum_density(x, alpha, p).unwrap();
            assert!((rm - rh).abs() <= 1e-6 * rh, "near end x {x}: {rm} vs {rh}");
        }
    }
}

/// Calls every fresh row twice in `T` and compares the bit patterns of the two results.
fn repeat_bits<T: Float>() -> usize {
    let mut n = 0;
    for r in rows() {
        let a: Vec<T> = r[1]
            .split(' ')
            .map(|f| T::from_f64(common::num(f)))
            .collect();
        let first = call::<T>(&r[0], &a).unwrap().map(|y| y.to_f64().to_bits());
        let second = call::<T>(&r[0], &a).unwrap().map(|y| y.to_f64().to_bits());
        assert_eq!(first, second, "{} {}", r[0], r[1]);
        n += 1;
    }
    n
}

// D4.17: the same call in the same type gives bit-identical results on repeat (f64 and f32).
// Bit equality across platforms needs a second platform; this test runs on one.
#[test]
fn determinism_bit_identical_on_repeat() {
    assert_eq!(repeat_bits::<f64>(), 47 * 20);
    assert_eq!(repeat_bits::<f32>(), 47 * 20);
}

// ---- TWOPH-SVERIF-FIX-R2-3: D3 checks over all 47 functions. ----
// Each check starts from the first fresh row of a function (valid inputs from the oracle
// script) and changes one or more arguments; no value of the crate is typed here.

/// The argument names of each function in the slot order of `call`, one function a line;
/// `P` stands for the four `Phases` slots (`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`).
const SIGNATURES: &str = "homogeneous_void_fraction x P
homogeneous_density x P
mcadams_viscosity x P
lockhart_martinelli_xtt x P
slip_void_fraction x P slip
zivi_void_fraction x P
chisholm_void_fraction x P
smith_void_fraction x P
armand_void_fraction x P
lockhart_martinelli_void_fraction x P
fauske_void_fraction x P
huq_loth_void_fraction x P
baroczy_void_fraction x P
drift_flux_void_fraction x P mass_flux c0 drift_velocity
rouhani_axelsson_void_fraction x P sigma mass_flux g
gregory_scott_void_fraction x P
nicklin_wilkes_davidson_void_fraction x P mass_flux diameter g
dix_void_fraction x P sigma mass_flux g
rouhani_axelsson_2_void_fraction x P sigma mass_flux diameter g
martinelli_parameter dp_liquid dp_gas
chisholm_liquid_multiplier martinelli c
chisholm_gas_multiplier martinelli c
lockhart_martinelli_gradient dp_liquid dp_gas c
chisholm_b_coefficient gamma mass_flux
chisholm_b_multiplier x dp_liquid_only dp_gas_only mass_flux
chisholm_b_gradient x dp_liquid_only dp_gas_only mass_flux
friedel_multiplier x P sigma mass_flux diameter f_liquid_only f_gas_only g
two_phase_froude_number mass_flux density diameter g
two_phase_weber_number mass_flux density diameter sigma
friction_gradient darcy_f mass_flux diameter density
muller_steinhagen_heck_gradient x dp_liquid_only dp_gas_only
gronnerud_multiplier x P mass_flux diameter g
gronnerud_gradient x P dp_liquid_only mass_flux diameter g
void_weighted_density alpha P
momentum_density x alpha P
acceleration_pressure_change mass_flux x_in alpha_in P x_out alpha_out P
homogeneous_acceleration_pressure_change mass_flux x_in P x_out P
hydrostatic_gradient alpha P g sin_angle
gas_velocity x alpha P mass_flux
liquid_velocity x alpha P mass_flux
superficial_gas_velocity x P mass_flux
superficial_liquid_velocity x P mass_flux
total_superficial_velocity x P mass_flux
drift_flux_quality alpha P mass_flux c0 drift_velocity
equilibrium_quality enthalpy h_liquid h_gas
slip_quality alpha P slip
slip_ratio x alpha P";

const PHASE_NAMES: [&str; 4] = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];

/// Each function with the name of each slot (the `Phases` slots get the `Phases::new` names).
fn sigs() -> Vec<(&'static str, Vec<&'static str>)> {
    let slots = |n: &'static str| {
        if n == "P" {
            PHASE_NAMES.to_vec()
        } else {
            vec![n]
        }
    };
    let line = |l: &'static str| {
        let mut w = l.split(' ');
        (w.next().unwrap(), w.flat_map(slots).collect())
    };
    SIGNATURES.lines().map(line).collect()
}

/// The scalar (not `Phases`) arguments of a function: (slot, name).
fn scalars(slots: &[&'static str]) -> Vec<(usize, &'static str)> {
    let phase = |n: &&str| PHASE_NAMES.contains(n);
    slots
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, n)| !phase(n))
        .collect()
}

/// The valid base arguments of a function: its first fresh row.
fn base<T: Float>(name: &str) -> Vec<T> {
    let r = rows().into_iter().find(|r| r[0] == name).unwrap();
    r[1].split(' ')
        .map(|f| T::from_f64(common::num(f)))
        .collect()
}

fn run<T: Float>(name: &str, a: &[T]) -> R<T> {
    call::<T>(name, a).unwrap_or_else(|| panic!("{name}: no call"))
}

fn is_quality(n: &str) -> bool {
    matches!(n, "x" | "x_in" | "x_out")
}

#[test]
fn signatures_cover_47_functions_and_base_rows_are_ok() {
    assert_eq!(sigs().len(), 47);
    for (name, slots) in sigs() {
        assert_eq!(base::<f64>(name).len(), slots.len(), "{name}");
        assert!(run::<f64>(name, &base::<f64>(name)).is_ok(), "{name}");
        assert!(run::<f32>(name, &base::<f32>(name)).is_ok(), "{name}");
    }
}

/// Each scalar argument that `pick` keeps, set to each of `bads`, gives `InvalidInput` with
/// its own name. Returns the number of arguments checked.
fn named_rejects<T: Float>(pick: fn(&str) -> bool, bads: &[f64]) -> usize {
    let mut failures = Vec::new();
    let mut n = 0;
    for (name, slots) in sigs() {
        for (slot, arg) in scalars(&slots).into_iter().filter(|(_, a)| pick(a)) {
            n += 1;
            for &bad in bads {
                let mut a = base::<T>(name);
                a[slot] = T::from_f64(bad);
                let got = run(name, &a);
                if invalid_name(got) != Some(arg) {
                    failures.push(format!("{name} {arg}={bad}: {got:?}"));
                }
            }
        }
    }
    common::finish("named_rejects", &failures);
    n
}

const NON_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// D3.5 for every function with a quality argument (`x`, `x_in`, `x_out`).
#[test]
fn d3_5_bad_quality_all_functions_f64_f32() {
    let bads = [NON_FINITE.as_slice(), &[-0.1, 1.1]].concat();
    let n = named_rejects::<f64>(is_quality, &bads);
    assert_eq!(n, named_rejects::<f32>(is_quality, &bads));
    assert!(n >= 34, "only {n} quality arguments");
}

/// D3.6: every scalar input rejects NaN and both infinities with its own name.
#[test]
fn d3_6_non_finite_inputs_named_f64_f32() {
    named_rejects::<f64>(|_| true, &NON_FINITE);
    named_rejects::<f32>(|_| true, &NON_FINITE);
}

/// The lower end of each input, from the `range_note` of its spec:
/// `pos` (finite > 0: 0 and -1 are refused), `nonneg` (finite >= 0: 0 is allowed, -1 refused),
/// `ge1` (finite >= 1: `c0`), `above` (`h_gas` > `h_liquid`, about 1e5 here: 0 and -1 refused)
/// and `free` (no sign rule: the enthalpies `enthalpy`, `h_liquid` and `sin_angle` in [-1, 1]).
/// The `Phases` inputs are > 0 (`Phases::new`).
fn sign_class(func: &str, arg: &str) -> &'static str {
    // separated.yaml and flow.yaml: alpha (and x of slip_ratio) in (0, 1) here, else [0, 1].
    let open = matches!(
        func,
        "momentum_density"
            | "gas_velocity"
            | "liquid_velocity"
            | "slip_ratio"
            | "acceleration_pressure_change"
    ) && arg.starts_with("alpha")
        || (func, arg) == ("slip_ratio", "x");
    // flow.yaml, separated.yaml, gradient.yaml, friedel.yaml (Fr, We): mass_flux >= 0.
    let flux_nonneg = arg == "mass_flux"
        && matches!(
            func,
            "gas_velocity"
                | "liquid_velocity"
                | "superficial_gas_velocity"
                | "superficial_liquid_velocity"
                | "total_superficial_velocity"
                | "two_phase_froude_number"
                | "two_phase_weber_number"
                | "friction_gradient"
        );
    // chisholm.yaml: dp_liquid, c >= 0; dp_gas >= 0 in the gradient; martinelli >= 0 (gas);
    // gradient.yaml (MSH) and gronnerud.yaml: dp_liquid_only, dp_gas_only >= 0.
    let nonneg = flux_nonneg
        || matches!(
            arg,
            "x" | "x_in" | "x_out" | "alpha" | "dp_liquid" | "c" | "drift_velocity"
        )
        || matches!(
            (func, arg),
            ("lockhart_martinelli_gradient", "dp_gas")
                | ("chisholm_gas_multiplier", "martinelli")
                | ("muller_steinhagen_heck_gradient", _)
                | ("gronnerud_gradient", "dp_liquid_only")
        );
    if open || PHASE_NAMES.contains(&arg) {
        return "pos";
    }
    if nonneg {
        return "nonneg";
    }
    match arg {
        "c0" => "ge1",
        "h_gas" => "above",
        "enthalpy" | "h_liquid" | "sin_angle" => "free",
        _ => "pos",
    }
}

/// D3.6 (sign): each input set to 0 and to -1 gives `InvalidInput` with its own name where its
/// class refuses the value, and no `InvalidInput` with its name where the spec allows it.
fn sign_rejects<T: Float>() -> usize {
    let (mut failures, mut refused) = (Vec::new(), 0);
    for (name, slots) in sigs() {
        for (slot, arg) in slots.iter().copied().enumerate() {
            let class = sign_class(name, arg);
            for bad in [0.0, -1.0] {
                let mut a = base::<T>(name);
                a[slot] = T::from_f64(bad);
                let got = run(name, &a);
                let want = match class {
                    "pos" | "ge1" | "above" => true,
                    "nonneg" => bad < 0.0,
                    _ => false,
                };
                refused += usize::from(want);
                if want != (invalid_name(got) == Some(arg)) {
                    failures.push(format!("{name} {arg}={bad} ({class}): {got:?}"));
                }
            }
        }
    }
    common::finish("sign_rejects", &failures);
    refused
}

#[test]
fn d3_6_zero_and_negative_inputs_by_sign_table_f64_f32() {
    let n = sign_rejects::<f64>();
    assert_eq!(n, sign_rejects::<f32>());
    assert!(n > 300, "only {n} refused cases");
}

/// D3.7: with every scalar argument NaN the first one is named; with the last two NaN the
/// first of the two is named.
fn first_bad_named<T: Float>() {
    let mut failures = Vec::new();
    for (name, slots) in sigs() {
        let sc = scalars(&slots);
        for from in [0, sc.len().saturating_sub(2)] {
            let mut a = base::<T>(name);
            sc[from..]
                .iter()
                .for_each(|(s, _)| a[*s] = T::from_f64(f64::NAN));
            let (got, want) = (run(name, &a), sc[from].1);
            if invalid_name(got) != Some(want) {
                failures.push(format!("{name} NaN from {want}: {got:?}"));
            }
        }
    }
    common::finish("first_bad_named", &failures);
}

#[test]
fn d3_7_argument_order_f64_f32() {
    first_bad_named::<f64>();
    first_bad_named::<f32>();
}

/// D3.9, D3.10, D3.18 and D3.19: the tiny, subnormal and largest values of each input that
/// is positive in the base row (the `Phases` slots too) give a finite Ok, `NoValue`, or
/// `InvalidInput` that names that input; never NaN, infinity or a panic.
fn extremes<T: Float>(values: &[f64]) -> usize {
    let mut failures = Vec::new();
    let mut n = 0;
    let mut known = 0_usize;
    for (name, names) in sigs() {
        let b = base::<T>(name);
        for slot in (0..b.len()).filter(|&s| b[s].to_f64() > 0.0) {
            for &v in values {
                let mut a = b.clone();
                a[slot] = T::from_f64(v);
                n += 1;
                match run(name, &a) {
                    Ok(y) if y.to_f64().is_finite() => {}
                    Err(Error::NoValue { .. }) => {}
                    // The input itself, or a relation with it ("must be less than rho_liquid").
                    Err(Error::InvalidInput { name: got, reason })
                        if got == names[slot] || reason.contains(names[slot]) => {}
                    // Finding F6 (fixed): a slip correlation at a tiny rho_gas overflowed its
                    // internal slip ratio and named `slip`, an argument the caller did not
                    // pass. It now returns NoValue (D3.14), so the F6 list is empty.
                    Err(Error::InvalidInput { name: "slip", .. })
                        if names[slot] == "rho_gas" && F6.contains(&name) =>
                    {
                        known += 1;
                    }
                    other => failures.push(format!("{name} {}={v:e}: {other:?}", names[slot])),
                }
            }
        }
    }
    common::finish("extremes", &failures);
    assert_eq!(known, 0, "F6 cases: {known}");
    n
}

/// The functions of finding F6 that still name `slip` (fixed: none).
const F6: [&str; 0] = [];

/// F6 (D3.9, D3.14): the slip correlations at `rho_gas` = `MIN_POSITIVE / 2` and
/// `MIN_POSITIVE` give `NoValue` or a finite Ok, never an error that names `slip`.
fn slip_overflow_no_value<T: Float>(tiny: [T; 2]) {
    let mut failures = Vec::new();
    for rho_gas in tiny {
        let p = Phases::new(
            T::from_f64(1000.0),
            rho_gas,
            T::from_f64(1e-3),
            T::from_f64(1e-5),
        )
        .unwrap();
        for x in [0.0, 0.25, 0.5, 1.0].map(T::from_f64) {
            for (name, got) in [
                ("zivi", void_slip::zivi_void_fraction(x, p)),
                ("chisholm", void_slip::chisholm_void_fraction(x, p)),
                ("smith", void_slip::smith_void_fraction(x, p)),
                ("fauske", void_slip::fauske_void_fraction(x, p)),
            ] {
                match got {
                    Ok(y) if y.to_f64().is_finite() => {}
                    Err(Error::NoValue { .. }) => {}
                    other => {
                        failures.push(format!("{name} x={x:?} rho_gas={rho_gas:?}: {other:?}"));
                    }
                }
            }
        }
    }
    common::finish("slip_overflow_no_value", &failures);
}

#[test]
fn f6_slip_overflow_gives_no_value_f64_f32() {
    slip_overflow_no_value([f64::MIN_POSITIVE / 2.0, f64::MIN_POSITIVE]);
    slip_overflow_no_value([f32::MIN_POSITIVE / 2.0, f32::MIN_POSITIVE]);
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

/// D3.1: every quality argument at 0 and 1 gives a finite Ok or `NoValue` (D3.3); the
/// slip-type void fractions give 0 and 1, and density and viscosity give the single-phase
/// values of the base row.
fn quality_ends<T: Float>() -> usize {
    let mut failures = Vec::new();
    let mut n = 0;
    for (name, sig) in sigs() {
        for (slot, arg) in scalars(&sig).into_iter().filter(|(_, a)| is_quality(a)) {
            for end in [0.0, 1.0] {
                let mut a = base::<T>(name);
                a[slot] = T::from_f64(end);
                n += 1;
                let got = run(name, &a);
                let ok = match got {
                    Ok(y) => {
                        let y = y.to_f64();
                        let single = |i: usize| a[if end == 0.0 { i } else { i + 1 }].to_f64();
                        let tol = 16.0 * common::eps::<T>();
                        y.is_finite()
                            && match name {
                                "homogeneous_density" => rel(y, single(1)) <= tol,
                                "mcadams_viscosity" => rel(y, single(3)) <= tol,
                                // Armand (0.833 beta) and Gregory-Scott (drift) do not reach 1.
                                "armand_void_fraction" | "gregory_scott_void_fraction" => true,
                                _ if sig.len() == 2 && name.ends_with("_void_fraction") => {
                                    (y - end).abs() <= tol
                                }
                                _ => true,
                            }
                    }
                    Err(Error::NoValue { .. }) => true,
                    // slip_ratio divides by x and 1 - x: the open interval (D3.2).
                    Err(Error::InvalidInput { name: "x", .. }) => name == "slip_ratio",
                    Err(_) => false,
                };
                if !ok {
                    failures.push(format!("{name} {arg}={end}: {got:?}"));
                }
            }
        }
    }
    common::finish("quality_ends", &failures);
    n
}

#[test]
fn d3_1_quality_ends_f64_f32() {
    assert!(quality_ends::<f64>() >= 68);
    assert!(quality_ends::<f32>() >= 68);
}

/// D3.2: the functions that divide by `alpha` or `1 - alpha` reject the closed ends with the
/// name `alpha` and give a finite Ok one step inside.
fn alpha_ends<T: Float>() {
    let mut failures = Vec::new();
    // (function, rejects 0, rejects 1)
    let cases = [
        ("slip_ratio", true, true),
        ("momentum_density", true, true),
        ("gas_velocity", true, false),
        ("liquid_velocity", false, true),
    ];
    let inside = [T::from_f64(common::eps::<T>()), T::from_f64(0.5)];
    for (name, at0, at1) in cases {
        let slot = 1;
        for (end, rejects) in [(0.0, at0), (1.0, at1)] {
            let mut a = base::<T>(name);
            a[slot] = T::from_f64(end);
            let got = run(name, &a);
            if rejects && invalid_name(got) != Some("alpha") {
                failures.push(format!("{name} alpha={end}: {got:?}"));
            }
        }
        // One float step inside 1, and eps inside 0.
        let one_in = T::from_f64(1.0) - T::from_f64(common::eps::<T>() / 2.0);
        for v in inside.into_iter().chain([one_in]) {
            let mut a = base::<T>(name);
            a[slot] = v;
            match run(name, &a) {
                Ok(y) if y.to_f64().is_finite() => {}
                Err(Error::NoValue { .. }) => {}
                other => failures.push(format!("{name} alpha={:e}: {other:?}", v.to_f64())),
            }
        }
    }
    common::finish("alpha_ends", &failures);
}

#[test]
fn d3_2_alpha_ends_f64_f32() {
    alpha_ends::<f64>();
    alpha_ends::<f32>();
}

/// D3.13: Friedel at `mu_g = mu_l` and `mu_g = mu_l (1 - 1e-6)` is finite and continuous.
#[test]
fn d3_13_friedel_equal_viscosities() {
    let mut a = base::<f64>("friedel_multiplier");
    a[4] = a[3];
    let y0 = run("friedel_multiplier", &a).unwrap();
    a[4] = a[3] * (1.0 - 1e-6);
    let y1 = run("friedel_multiplier", &a).unwrap();
    assert!(y0.is_finite() && y1.is_finite());
    // The (1 - mu_g / mu_l)^0.7-type term moves the value by about 1e-4 of itself here.
    assert!(rel(y0, y1) < 1e-3, "{y0} {y1}");
}

/// D3.16: `chisholm_b_coefficient` at Gamma 28 uses the middle band (equal to the value one
/// step below 28, different from one step above); at 9.5 the value equals one neighbor.
#[test]
fn d3_16_chisholm_b_switches() {
    let g = base::<f64>("chisholm_b_coefficient")[1];
    let b = |gamma: f64| chisholm::chisholm_b_coefficient(gamma, g).unwrap();
    let down = |v: f64| f64::from_bits(v.to_bits() - 1);
    let up = |v: f64| f64::from_bits(v.to_bits() + 1);
    assert!(rel(b(28.0), b(down(28.0))) < 1e-12);
    assert!(rel(b(28.0), b(up(28.0))) > 1e-6, "no switch at 28");
    let (lo, at, hi) = (b(down(9.5)), b(9.5), b(up(9.5)));
    assert!(rel(at, lo) < 1e-12 || rel(at, hi) < 1e-12, "{lo} {at} {hi}");
}

/// D3.13 (route O): Friedel at `mu_g = mu_l` and at `mu_l (1 - 1e-6)`, three qualities and two
/// mass fluxes, agrees with the oracle in f64 and f32.
#[test]
fn d3_13_friedel_equal_viscosities_route_o_f64_f32() {
    assert_eq!(edge_rows("d3_13").len(), 12);
    assert_eq!(replay_edge::<f64>("d3_13", 2, 4).len(), 12);
    assert_eq!(replay_edge::<f32>("d3_13", 3, 5).len(), 12);
}

/// D3.16 (route O and gap): the Chisholm B coefficient one step below, at and one step above
/// Gamma 9.5 and 28, and the Chisholm B gradient at Gamma^2 (1 - 1e-9, 1, 1 + 1e-9), at
/// G = 300, 1000 and 2500, agree with the oracle in f64 and f32. In f64 the gradient is
/// continuous from below to the edge and jumps above it.
#[test]
fn d3_16_chisholm_b_band_edges_route_o_f64_f32() {
    assert_eq!(edge_rows("d3_16").len(), 36);
    assert_eq!(replay_edge::<f32>("d3_16", 3, 5).len(), 36);
    let v = replay_edge::<f64>("d3_16", 2, 4);
    let grad: Vec<f64> = v
        .iter()
        .filter(|(n, _)| n == "chisholm_b_gradient")
        .map(|(_, y)| *y)
        .collect();
    assert_eq!(grad.len(), 18);
    for g in grad.chunks(3) {
        assert!(
            rel(g[0], g[1]) < 1e-6,
            "not continuous below the edge: {g:?}"
        );
        assert!(rel(g[1], g[2]) > 1e-3, "no gap above the edge: {g:?}");
    }
}

/// D3.17: a branch value equals the limit of the general form next to it.
#[test]
fn d3_17_branch_values_are_limits() {
    let near = |name: &str, slot: usize, at: f64| {
        let mut a = base::<f64>(name);
        let scale = run(name, &a).unwrap().abs();
        a[slot] = at;
        let y = run(name, &a).unwrap();
        for d in [-1e-9, 1e-9] {
            a[slot] = at + d;
            if let Ok(z) = run(name, &a) {
                let ok = (y - z).abs() <= 1e-6 * y.abs().max(z.abs()).max(scale);
                assert!(ok, "{name} slot {slot} at {at}: {y} {z}");
            }
        }
    };
    near("drift_flux_void_fraction", 7, 0.0);
    near("drift_flux_void_fraction", 6, 1.0);
    near("drift_flux_quality", 7, 0.0);
    near("drift_flux_quality", 6, 1.0);
    for s in [-1.0, 0.0, 1.0] {
        near("hydrostatic_gradient", 6, s);
    }
    near("slip_void_fraction", 5, 1.0);
    near("slip_quality", 5, 1.0);
    let mut a = base::<f64>("slip_void_fraction");
    a[5] = 1.0;
    let s1 = run("slip_void_fraction", &a).unwrap();
    let h = run("homogeneous_void_fraction", &a[..5]).unwrap();
    assert!(rel(s1, h) < 8.0 * f64::EPSILON, "{s1} {h}");
}

#[test]
fn d3_9_10_18_19_extreme_positive_inputs_f64_f32() {
    let v = [f64::MIN_POSITIVE / 2.0, f64::MIN_POSITIVE, 1e-300, f64::MAX];
    assert!(extremes::<f64>(&v) > 100);
    let m = f64::from(f32::MIN_POSITIVE);
    assert!(extremes::<f32>(&[m / 2.0, m, 1e-30, f64::from(f32::MAX)]) > 100);
}

/// Reads one repository file as text.
fn repo_file(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// The 47 function names of the `functions: [...]` lines of spec/*.yaml, sorted.
fn spec_names() -> Vec<String> {
    let spec_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let mut names = Vec::new();
    for e in std::fs::read_dir(spec_dir).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
        if text.lines().any(|l| {
            l == "status: planned"
                || l == "module: critical_fittings"
                || l == "module: boiling_condensation"
        }) {
            continue;
        }
        let Some(line) = text.lines().find(|l| l.starts_with("functions: [")) else {
            continue;
        };
        names.extend(
            line.trim_start_matches("functions: [")
                .trim_end_matches(']')
                .split(',')
                .map(|n| n.trim().to_string()),
        );
    }
    names.sort();
    assert_eq!(names.len(), 47, "{names:?}");
    names
}

/// `snake_case` to `lowerCamelCase`.
fn lower_camel(snake: &str) -> String {
    let mut out = String::new();
    for (i, w) in snake.split('_').enumerate() {
        if i == 0 {
            out.push_str(w);
        } else {
            out.push_str(&(w[..1].to_uppercase() + &w[1..]));
        }
    }
    out
}

/// The text of a joined file: `tools/parts.py --show` joins it at run time, so a fresh clone works.
fn joined_file(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap()
}

// D1.3: each upstream name that PLAN.md, PROVENANCE.md or a spec names (the fluids source is not
// read) maps to a crate function of a spec or to a written reason.
#[test]
fn upstream_names_map_to_crate_or_reason() {
    let upstream: &[(&str, Result<&str, &str>)] = &[
        ("homogeneous", Ok("homogeneous_void_fraction")),
        ("gas_liquid_viscosity", Ok("mcadams_viscosity")),
        ("Lockhart_Martinelli_Xtt", Ok("lockhart_martinelli_xtt")),
        ("Zivi", Ok("zivi_void_fraction")),
        ("Smith", Ok("smith_void_fraction")),
        ("Chisholm_voidage", Ok("chisholm_void_fraction")),
        ("Armand", Ok("armand_void_fraction")),
        ("Steiner", Ok("rouhani_axelsson_void_fraction")),
        (
            "Muller_Steinhagen_Heck",
            Ok("muller_steinhagen_heck_gradient"),
        ),
        ("Friedel", Ok("friedel_multiplier")),
        (
            "two_phase_dP_acceleration",
            Ok("acceleration_pressure_change"),
        ),
        ("Chisholm", Ok("chisholm_b_multiplier")),
        ("Gregory_Scott", Ok("gregory_scott_void_fraction")),
        (
            "Nicklin_Wilkes_Davidson",
            Ok("nicklin_wilkes_davidson_void_fraction"),
        ),
        ("Dix", Ok("dix_void_fraction")),
        ("Rouhani_2", Ok("rouhani_axelsson_2_void_fraction")),
        ("Gronnerud", Ok("gronnerud_multiplier")),
        ("Fauske", Ok("fauske_void_fraction")),
        ("Huq_Loth", Ok("huq_loth_void_fraction")),
        ("Baroczy", Ok("baroczy_void_fraction")),
        (
            "friction_factor",
            Err("PLAN.md adjustment 2: friction factors are inputs"),
        ),
        (
            "one_phase_dP",
            Err("PLAN.md adjustment 2: the single-phase gradient is an input (F11 closed)"),
        ),
    ];
    let root = env!("CARGO_MANIFEST_DIR");
    let mut sources = std::fs::read_to_string(format!("{root}/PLAN.md")).unwrap();
    sources += &joined_file("PROVENANCE.md");
    for (_, t) in spec_files() {
        sources += &t;
    }
    let plan = std::fs::read_to_string(format!("{root}/PLAN.md")).unwrap();
    assert!(
        plan.contains("`one_phase_dP` has no crate function"),
        "PLAN.md gives no reason for one_phase_dP (finding F11)"
    );
    let crate_fns = spec_functions();
    assert_eq!(crate_fns.len(), 47);
    let mut bad = Vec::new();
    for (name, target) in upstream {
        let named = sources.contains(&format!("`{name}`"))
            || sources.contains(&format!("fluids {name}"))
            || sources.contains(&format!(" {name},"))
            || sources.contains(&format!(" {name} "));
        if !named {
            bad.push(format!(
                "{name}: not named in PLAN.md, PROVENANCE.md or spec/"
            ));
        }
        match target {
            Ok(f) if !crate_fns.iter().any(|c| c == f) => {
                bad.push(format!("{name}: {f} is not a spec function"));
            }
            Ok(f) => println!("D1.3 {name} -> {f}"),
            Err(r) => println!("D1.3 {name} -> none: {r}"),
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

// D1.8: every spec has the 14 fields; `read` is a field of each citation.
#[test]
fn spec_files_have_14_fields() {
    const TOP: [&str; 13] = [
        "name",
        "module",
        "status",
        "row",
        "functions",
        "signatures",
        "summary",
        "fixture",
        "formula",
        "range_note",
        "citations",
        "validation",
        "types",
    ];
    let files = spec_files();
    assert_eq!(files.len(), 14);
    let mut missing = Vec::new();
    for (file, text) in &files {
        let keys: Vec<&str> = text
            .lines()
            .filter(|l| !l.starts_with([' ', '#', '-']) && l.contains(':'))
            .map(|l| l.split(':').next().unwrap())
            .collect();
        let mut present = Vec::new();
        for f in TOP {
            if keys.contains(&f) {
                present.push(f);
            } else {
                missing.push(format!("{file}: {f}"));
            }
        }
        let sources = text
            .lines()
            .filter(|l| l.trim_start().starts_with("- source:"))
            .count();
        let reads = text.lines().filter(|l| l.starts_with("    read:")).count();
        // `read` is a field of each citation; 4 specs also repeat it at the top level.
        if sources == 0 || reads != sources {
            missing.push(format!("{file}: read ({reads} of {sources} citations)"));
        } else if keys.contains(&"read") {
            present.push("read (each citation and top level)");
        } else {
            present.push("read (each citation)");
        }
        println!(
            "D1.8 {file}: {} fields: {}",
            present.len(),
            present.join(", ")
        );
    }
    assert!(missing.is_empty(), "{missing:?}");
}

/// The profile folder (for example `target/debug`) above the test executable.
fn profile_dir(exe: &std::path::Path) -> std::path::PathBuf {
    exe.ancestors()
        .find(|a| a.join("build").is_dir() || a.join("deps").is_dir())
        .expect("profile folder")
        .to_path_buf()
}

/// The target triples that `rustc` knows.
fn rustc_target_list(rustc: &str) -> Vec<String> {
    std::process::Command::new(rustc)
        .args(["--print", "target-list"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The target triple of a cross build: the name of the folder above the profile folder when it
/// is a known triple (`<target-dir>/<triple>/<profile>`); `None` for a host build
/// (`<target-dir>/<profile>`).
fn profile_target_triple(profile: &std::path::Path, known: &[String]) -> Option<String> {
    let name = profile.parent()?.file_name()?.to_str()?;
    known.iter().any(|t| t == name).then(|| name.to_owned())
}

// Regression for the cross run (aarch64, riscv64gc, s390x under qemu-user): the snippet check
// must take the triple from the profile path, and a host build must give no triple.
#[test]
fn rustc_check_target_triple_from_profile_path() {
    let known: Vec<String> = [
        "aarch64-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "s390x-unknown-linux-gnu",
        "x86_64-unknown-linux-gnu",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    for t in [
        "aarch64-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "s390x-unknown-linux-gnu",
    ] {
        let p = std::path::Path::new("/w/target").join(t).join("debug");
        assert_eq!(profile_target_triple(&p, &known).as_deref(), Some(t));
    }
    let host = std::path::Path::new("/w/target/debug");
    assert_eq!(profile_target_triple(host, &known), None);
    let release = std::path::Path::new("/w/target/release");
    assert_eq!(profile_target_triple(release, &known), None);
    let root = std::path::Path::new("/");
    assert_eq!(profile_target_triple(root, &known), None);
    // The real list of rustc holds the triples of the cross run.
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let real = rustc_target_list(&rustc);
    assert!(
        real.iter().any(|t| t == "s390x-unknown-linux-gnu"),
        "{real:?}"
    );
}

fn rustc_check(src: &str, tag: &str, externs: &[&str]) -> std::process::Output {
    // The profile folder (target/debug) holds the rlibs in `deps/` or in `build/*/*/out/`.
    let exe = std::env::current_exe().unwrap();
    let profile = profile_dir(&exe);
    let mut rlibs = Vec::new();
    let mut stack = vec![(profile, 0)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for p in rd.map(|e| e.unwrap().path()) {
            if p.is_dir() && depth < 4 {
                stack.push((p, depth + 1));
            } else if p
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("rlib"))
            {
                rlibs.push(p);
            }
        }
    }
    let mut dirs: Vec<std::path::PathBuf> = rlibs
        .iter()
        .map(|p| p.parent().unwrap().to_path_buf())
        .collect();
    dirs.sort();
    dirs.dedup();
    let newest = |krate: &str| {
        rlibs
            .iter()
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&format!("lib{krate}-"))
            })
            .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
            .unwrap_or_else(|| panic!("rlib of {krate} in the profile folder"))
            .clone()
    };
    let dir = std::env::temp_dir().join(format!("sverif-d110-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("snippet.rs");
    std::fs::write(&file, src).unwrap();
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let mut cmd = std::process::Command::new(&rustc);
    cmd.args([
        "--edition",
        "2024",
        "--crate-type",
        "lib",
        "--emit",
        "metadata",
    ])
    .arg("--out-dir")
    .arg(&dir);
    // A cross build (`cargo test --target T`) puts the rlibs under `<target-dir>/T/<profile>`;
    // they are for T, so the snippet must be checked for T too (else rustc gives E0461).
    if let Some(triple) = profile_target_triple(&profile_dir(&exe), &rustc_target_list(&rustc)) {
        cmd.arg("--target").arg(triple);
    }
    for d in &dirs {
        cmd.arg("-L").arg(format!("dependency={}", d.display()));
    }
    for krate in externs {
        cmd.arg("--extern")
            .arg(format!("{krate}={}", newest(krate).display()));
    }
    cmd.arg(&file).output().unwrap()
}

// D1.10: `Float` is sealed. A local type cannot implement it (compile fail); f32 and f64 do.
#[test]
fn float_is_sealed_compile_fail() {
    let ok = rustc_check(
        "fn f<T: ricemath_fluid_twophase::Float>() {}\npub fn g() { f::<f32>(); f::<f64>(); }\n",
        "ok",
        &["ricemath_fluid_twophase"],
    );
    assert!(
        ok.status.success(),
        "control snippet: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    // `Float` through the crate: a local type cannot meet its bounds.
    let bad = rustc_check(
        concat!(
            "#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]\n",
            "pub struct Local(f64);\n",
            "impl ricemath_fluid_twophase::Float for Local {}\n",
        ),
        "bad",
        &["ricemath_fluid_twophase"],
    );
    let err = String::from_utf8_lossy(&bad.stderr);
    assert!(
        !bad.status.success(),
        "impl Float for a local type compiled"
    );
    assert!(
        err.contains("BaseFloat"),
        "error does not name BaseFloat: {err}"
    );
    // The base of the bound chain (`Scalar`, under `BaseFloat`) needs the private `Sealed` trait.
    let base = rustc_check(
        concat!(
            "#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]\n",
            "pub struct Local(f64);\n",
            "impl ricemath_core::Scalar for Local {}\n",
        ),
        "base",
        &["ricemath_core"],
    );
    let err_base = String::from_utf8_lossy(&base.stderr);
    assert!(
        !base.status.success(),
        "impl Scalar for a local type compiled"
    );
    assert!(
        err_base.contains("Sealed"),
        "error does not name Sealed: {err_base}"
    );
    println!("D1.10 compile fail: {}", err.lines().next().unwrap_or(""));
    println!(
        "D1.10 sealed base: {}",
        err_base
            .lines()
            .find(|l| l.contains("Sealed"))
            .unwrap_or("")
    );
}

/// The parameter names of the Rust `pub fn name<T: Float>(...)` in src/.
fn rust_params(name: &str) -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let key = format!("pub fn {name}<");
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        // Subdirectories of src/ hold no `pub fn` of the crate root; skip them.
        if !path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        let Some(at) = text.find(&key) else { continue };
        let rest = &text[at..];
        let open = rest.find('(').unwrap();
        let close = rest.find(") ->").unwrap();
        return rest[open + 1..close]
            .split(',')
            .filter_map(|p| p.split(':').next())
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
    }
    panic!("no `pub fn {name}<` in src/");
}

/// The `name(...)` members of `export interface Functions` in the wasm .d.ts, with parameter names.
fn dts_functions() -> Vec<(String, Vec<String>)> {
    let dts = repo_file("wasm/js/fluid-twophase.d.ts");
    let start = dts.find("export interface Functions {").unwrap();
    let body = &dts[start..];
    let body = &body[..body.find("\n}").unwrap()];
    body.lines()
        .skip(1)
        .filter_map(|l| {
            let l = l.trim();
            // Each member has the plain overload first and a measured overload second: read the plain one.
            if !l.ends_with("): number;") {
                return None;
            }
            let open = l.find('(')?;
            let close = l.find("):")?;
            let params = l[open + 1..close]
                .split(',')
                .filter_map(|p| p.split(':').next())
                .map(|p| p.trim().to_string())
                .collect();
            Some((l[..open].to_string(), params))
        })
        .collect()
}

// D5.6: the wasm `Functions` interface lists each of the 47 functions once, in the Rust parameter order.
#[test]
fn wasm_functions_keys_equal_spec_names() {
    let found = dts_functions();
    let mut keys: Vec<String> = found.iter().map(|(k, _)| k.clone()).collect();
    keys.sort();
    let mut want: Vec<String> = spec_names().iter().map(|n| lower_camel(n)).collect();
    want.sort();
    assert_eq!(keys, want);
    for (snake, (key, params)) in spec_names().iter().map(|n| {
        let k = lower_camel(n);
        (n.clone(), found.iter().find(|f| f.0 == k).unwrap().clone())
    }) {
        let rust: Vec<String> = rust_params(&snake).iter().map(|p| lower_camel(p)).collect();
        assert_eq!(params, rust, "{key}");
    }
    let dts = repo_file("wasm/js/fluid-twophase.d.ts");
    for status in [
        "OK: 0;",
        "INVALID_INPUT: 1;",
        "NO_VALUE: 2;",
        "NULL_POINTER: 3;",
        "PANIC: 4;",
        "UNKNOWN_ERROR: 5;",
    ] {
        assert!(dts.contains(status), "STATUS {status}");
    }
    assert!(dts.contains("export interface Precision extends Functions"));
}

// D5.9: `_functions.TABLE` lists each of the 47 functions with the Rust parameter order; the error
// kinds and classes exist; `__all__` takes every `FUNCTIONS` name.
#[test]
fn python_table_equals_spec_names() {
    let text = repo_file("python/pyrmathfluidtwophase/_functions.py");
    let start = text.find("TABLE: dict[str, str] = {").unwrap();
    let body = &text[start..];
    let body = &body[body.find('\n').unwrap()..body.find("\n}").unwrap()];
    let mut table: Vec<(String, Vec<String>)> = body
        .lines()
        .filter_map(|l| {
            let mut q = l.split('"');
            q.next()?;
            let name = q.next()?.to_string();
            q.next()?;
            let args = q.next()?.split_whitespace().map(String::from).collect();
            Some((name, args))
        })
        .collect();
    table.sort();
    let names: Vec<String> = table.iter().map(|t| t.0.clone()).collect();
    assert_eq!(names, spec_names());
    for (name, args) in &table {
        assert_eq!(args, &rust_params(name), "{name}");
    }
    let errors = repo_file("python/pyrmathfluidtwophase/_errors.py");
    for kind in [
        "INVALID_INPUT = 1",
        "NO_VALUE = 2",
        "NULL_POINTER = 3",
        "PANIC = 4",
        "UNKNOWN_ERROR = 5",
        "class ErrorKind(enum.IntEnum):",
        "class FluidTwophaseError(Exception):",
        "class InvalidInputError(FluidTwophaseError",
    ] {
        assert!(errors.contains(kind), "{kind}");
    }
    let init = repo_file("python/pyrmathfluidtwophase/__init__.py");
    assert!(init.contains(r#"globals()["__all__"] = [*__all__, *FUNCTIONS]"#));
}

/// The value text of `#define RM_FLUIDTWOPHASE_<item> <value>` in the C header.
fn header_define(header: &str, item: &str) -> String {
    let key = format!("#define RM_FLUIDTWOPHASE_{item} ");
    let line = header
        .lines()
        .find(|l| l.starts_with(&key))
        .unwrap_or_else(|| panic!("no {key}"));
    line[key.len()..].trim().to_string()
}

// D5.2, D5.3, D5.4: the C header codes, the error name function, the constants against the Rust
// values, the `*out` rule and the detail bits.
#[test]
fn c_header_items() {
    let h = repo_file("capi/include/ricemath_fluidtwophase.h");
    for (item, code) in [
        ("OK", "0"),
        ("INVALID_INPUT", "1"),
        ("NO_VALUE", "2"),
        ("NULL_POINTER", "3"),
        ("PANIC", "4"),
        ("UNKNOWN_ERROR", "5"),
        ("DETAIL_EXPECTED", "1u"),
        ("DETAIL_FOUND", "2u"),
    ] {
        assert_eq!(header_define(&h, item), code, "{item}");
    }
    for (item, rust) in [
        ("CHISHOLM_C_TT", ricemath_fluid_twophase::CHISHOLM_C_TT),
        ("CHISHOLM_C_VT", ricemath_fluid_twophase::CHISHOLM_C_VT),
        ("CHISHOLM_C_TV", ricemath_fluid_twophase::CHISHOLM_C_TV),
        ("CHISHOLM_C_VV", ricemath_fluid_twophase::CHISHOLM_C_VV),
        ("SMITH_K", ricemath_fluid_twophase::SMITH_K),
    ] {
        let c: f64 = header_define(&h, item).parse().unwrap();
        assert_eq!(c.to_bits(), rust.to_bits(), "{item}");
    }
    assert!(h.contains("const char *rm_fluidtwophase_error_kind_name(int32_t code);"));
    assert!(h.contains("Code 0 writes *out; other codes leave it unchanged."));
    assert!(h.contains("Required null pointers give kind 3."));
}

/// The path of the `go` tool: `PATH` first, then `$HOME/.local/go/bin/go` (as tools/gate.sh).
fn go_tool() -> std::path::PathBuf {
    let mut dirs: Vec<std::path::PathBuf> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(std::path::Path::new(&home).join(".local/go/bin"));
    }
    dirs.into_iter()
        .map(|d| d.join("go"))
        .find(|p| p.is_file())
        .expect("go tool not found (tools/gate.sh requires it)")
}

/// The CamelCase names of the 47 functions with no generic `func Name[T Float](` in go/*.go.
fn go_missing_names() -> Vec<String> {
    let mut go_src = String::new();
    for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/go")).unwrap() {
        let path = e.unwrap().path();
        let stem = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if path.extension().is_some_and(|x| x == "go") && !stem.ends_with("_test") {
            go_src.push_str(&std::fs::read_to_string(&path).unwrap());
        }
    }
    spec_names()
        .iter()
        .map(|n| {
            let c = lower_camel(n);
            c[..1].to_uppercase() + &c[1..]
        })
        .filter(|c| !go_src.contains(&format!("func {c}[T Float](")))
        .collect()
}

// D5.7, D5.13 (Go): each of the 47 functions is a generic `func Name[T Float](` in go/ (float64
// and float32); one `errors.Is` call per Go error, through `InvalidInputError` and
// `NoValueError`; NaN at `x` gives `InvalidInputError` with the name `x`.
#[test]
fn go_errors_is_each_error() {
    let errors = repo_file("go/errors.go");
    assert!(errors.contains(
        "func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }"
    ));
    assert!(
        errors.contains(
            "func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }"
        )
    );
    let missing = go_missing_names();
    assert!(missing.is_empty(), "missing in go/: {missing:?}");
    let go_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/go");
    let tmp = std::env::temp_dir().join(format!("sverif-go-errors-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    std::fs::write(
        tmp.join("go.mod"),
        format!(
            "module sverifcheck\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-fluid-twophase-rust/go v0.0.0\n\nreplace github.com/ricemath/ricemath-fluid-twophase-rust/go => {go_dir}\n"
        ),
    )
    .unwrap();
    std::fs::write(
        tmp.join("main.go"),
        r#"package main

import (
	"errors"
	"fmt"
	"math"

	ft "github.com/ricemath/ricemath-fluid-twophase-rust/go"
)

func main() {
	var in error = &ft.InvalidInputError{Name: "x", Reason: "r"}
	var nv error = &ft.NoValueError{Reason: "r"}
	fmt.Println("invalid_input", errors.Is(fmt.Errorf("w: %w", in), ft.ErrInvalidInput), errors.Is(in, ft.ErrNoValue))
	fmt.Println("no_value", errors.Is(fmt.Errorf("w: %w", nv), ft.ErrNoValue), errors.Is(nv, ft.ErrInvalidInput))
	p, err := ft.NewPhases(1000.0, 1.0, 1e-3, 1e-5)
	if err != nil {
		panic(err)
	}
	_, err = ft.HomogeneousVoidFraction(math.NaN(), p)
	var ie *ft.InvalidInputError
	fmt.Println("nan_x", errors.Is(err, ft.ErrInvalidInput) && errors.As(err, &ie) && ie.Name == "x")
}
"#,
    )
    .unwrap();
    let out = std::process::Command::new(go_tool())
        .args(["run", "."])
        .current_dir(&tmp)
        .env("GOWORK", "off")
        .env("GOFLAGS", "-mod=mod")
        .env("GOPROXY", "off")
        .env("GOTOOLCHAIN", "local")
        .output()
        .unwrap();
    std::fs::remove_dir_all(&tmp).unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        text,
        "invalid_input true false\nno_value true false\nnan_x true\n"
    );
}

// D5.12: each binding doc names each of the 47 functions (Go: the CamelCase name; wasm.md lists the
// snake names and states the camelCase rule).
#[test]
fn binding_docs_name_47_functions() {
    let mut missing = Vec::new();
    for (doc, go_case) in [
        ("docs/c-api.md", false),
        ("docs/wasm.md", false),
        ("docs/go.md", true),
        ("docs/python.md", false),
    ] {
        let text = repo_file(doc);
        for name in spec_names() {
            let shown = if go_case {
                let c = lower_camel(&name);
                c[..1].to_uppercase() + &c[1..]
            } else {
                name.clone()
            };
            if !text.contains(&shown) {
                missing.push(format!("{doc}: {shown}"));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

// ---- R2-6: documentation (D6.1 to D6.6) and release (D7.1 to D7.3, D7.5 to D7.7, D7.10) ----

/// The lists below are `|`-separated words; `listed` and `has_any` read them.
const SRC_MODULES: &str =
    "basic|chisholm|flow|friedel|gradient|phases|separated|void_drift|void_slip";

fn listed(list: &str, word: &str) -> bool {
    list.split('|').any(|w| w == word)
}

fn has_any(text: &str, list: &str) -> bool {
    list.split('|').any(|w| text.contains(w))
}

/// One public function of `src/`: module, name, its `///` doc and the `//!` doc of its module.
struct PubFn {
    module: &'static str,
    name: String,
    doc: String,
    module_doc: String,
}

/// The `pub fn` items of `src/` (free functions and the methods of `Phases`), with their docs.
fn pub_fns() -> Vec<PubFn> {
    let mut out = Vec::new();
    for module in SRC_MODULES.split('|') {
        let text = repo_file(&format!("src/{module}.rs"));
        let lines: Vec<&str> = text.lines().collect();
        let module_doc: String = lines
            .iter()
            .filter_map(|l| l.strip_prefix("//!"))
            .collect::<Vec<_>>()
            .join("\n");
        let end = lines
            .iter()
            .position(|l| l.trim_start().starts_with("#[cfg(test)]"))
            .unwrap_or(lines.len());
        for (i, line) in lines[..end].iter().enumerate() {
            let Some(rest) = line.trim_start().strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // The uncertain forms have their own tests (tests/uncertain_*.rs).
            if name.ends_with("_u") || name.ends_with("_u_f32") || name.ends_with("_propagate") {
                continue;
            }
            let mut doc = Vec::new();
            for prev in lines[..i].iter().rev() {
                let t = prev.trim_start();
                if let Some(d) = t.strip_prefix("///") {
                    doc.push(d);
                } else if !t.starts_with("#[") {
                    break;
                }
            }
            doc.reverse();
            out.push(PubFn {
                module,
                name,
                doc: doc.join("\n"),
                module_doc: module_doc.clone(),
            });
        }
    }
    out
}

const UNIT_WORDS: &str = "dimensionless|unitless|kg/m|Pa|m/s|J/kg|N/m|units|SI |m)";
const F32_RULE_WORDS: &str = "caller's type|in the type|`f32`|f32|from_f64";

/// Recheck 2 finding F7 (docs/sverif/report.md): function docs that state no unit word. Closed by
/// TWOPH-SVERIF-FIX-R3-1 (doc edits in `src/`); the list stays empty.
const F7_NO_UNITS: &str = "";

/// Recheck 2 finding F8: modules whose function docs state no f32 rule (D6.2); for the first five
/// the module doc states it (`T::from_f64` of each coefficient, or the caller's type).
const F8_NO_RULE_MODULES: &str = "chisholm|flow|gradient|void_drift|void_slip";
/// Recheck 2 finding F8: modules whose module doc states no f32 rule either. Closed by
/// TWOPH-SVERIF-FIX-R3-1 (each function doc of `phases` and `separated` states it); stays empty.
const F8_NO_RULE_AT_ALL: &str = "";

// D6.1, D6.2: each of the 52 public functions states its units and the f32 rule. The test lists
// what is missing and fails on any doc that is not in the recorded findings F7 and F8.
#[test]
fn d6_1_d6_2_docs_state_units_and_f32_rule() {
    let fns = pub_fns();
    assert_eq!(fns.len(), 52, "public functions of src/");
    let (mut no_units, mut no_rule, mut no_rule_at_all) = (Vec::new(), Vec::new(), Vec::new());
    for f in &fns {
        if !has_any(&f.doc, UNIT_WORDS) {
            no_units.push(f.name.as_str());
            assert!(listed(F7_NO_UNITS, &f.name), "{}: no unit word", f.name);
        }
        if !has_any(&f.doc, F32_RULE_WORDS) {
            no_rule.push(f.name.as_str());
            assert!(
                listed(F8_NO_RULE_MODULES, f.module),
                "{}: no f32 rule",
                f.name
            );
            if !has_any(&f.module_doc, F32_RULE_WORDS) {
                no_rule_at_all.push(f.name.as_str());
                assert!(listed(F8_NO_RULE_AT_ALL, f.module), "{}: none", f.name);
            }
        }
    }
    println!("D6.1 no unit word: {no_units:?}");
    println!("D6.2 no f32 rule in the function doc: {no_rule:?}");
    println!("D6.2 no f32 rule in function or module doc: {no_rule_at_all:?}");
}

// D6.3: each public function doc has an example code block (`cargo test --doc` in the gate runs it).
#[test]
fn d6_3_each_public_function_has_an_example() {
    let missing: Vec<_> = pub_fns()
        .into_iter()
        .filter(|f| !(f.doc.contains("# Examples") && f.doc.contains("```")))
        .map(|f| f.name)
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

// D6.4: the docs and the specs name the same 47 free functions, and each spec has a citation with a
// `read:` value and a range note. (The formula texts are not compared word by word.)
#[test]
fn d6_4_docs_and_specs_name_the_same_functions() {
    let mut fns = pub_fns();
    fns.retain(|f| f.module != "phases");
    let mut in_src: Vec<String> = fns.into_iter().map(|f| f.name).collect();
    in_src.sort();
    assert_eq!(in_src, spec_names());
    for (path, text) in files_in(&["spec"], "yaml") {
        for key in ["citations", "read:", "range_note", "formula:"] {
            assert!(text.contains(key), "{path}: no {key}");
        }
    }
}

/// Recheck 2 finding F10: correlation docs with no "no range is checked" sentence (PLAN.md C4).
/// Closed by TWOPH-SVERIF-FIX-R3-1 (doc edits in `src/`); the list stays empty.
const F10_NO_RANGE_NOTE: &str = "";
/// Definitions, not correlations: no published range applies.
const NO_RANGE_APPLIES: &str = "two_phase_froude_number|two_phase_weber_number|friction_gradient";

// D6.5: every spec citation is `read: none`, so no doc may claim a read source; each correlation
// module doc (or each of its function docs) states that no correlation range is checked.
#[test]
fn d6_5_no_read_claim_and_no_range_check_stated() {
    for (path, text) in files_in(&["spec"], "yaml") {
        for line in text.lines().filter(|l| l.trim_start().starts_with("read:")) {
            assert_eq!(line.trim(), "read: none", "{path}");
        }
    }
    // Definition modules (phases, basic, separated, flow) are not correlations: no range applies.
    let defs = "phases|basic|separated|flow";
    for f in pub_fns().iter().filter(|f| !listed(defs, f.module)) {
        let all = format!("{}\n{}", f.doc, f.module_doc)
            .replace('\n', " ")
            .replace("  ", " ");
        let stated = has_any(
            &all,
            "range is checked|range is not checked|ranges are not checked",
        );
        let excused = listed(NO_RANGE_APPLIES, &f.name) || listed(F10_NO_RANGE_NOTE, &f.name);
        assert!(
            stated || excused,
            "{}: no 'range is checked' statement",
            f.name
        );
        // Docs state absences ("No paper text was read"), so only positive claim phrases count.
        let claims = "we read|as read in|read: direct|read: via";
        assert!(!has_any(&all, claims), "{}: claims a read source", f.name);
    }
}

// D6.6: README lists each of the 47 functions, and PLAN.md does not put Gronnerud or Chisholm B
// in the "not in 0.1" list.
#[test]
fn d6_6_readme_and_plan_match_the_base() {
    let readme = repo_file("README.md");
    let missing: Vec<_> = spec_names()
        .into_iter()
        .filter(|n| !readme.contains(n.as_str()))
        .collect();
    assert!(missing.is_empty(), "README.md lacks {missing:?}");
    let plan = repo_file("PLAN.md");
    for line in plan
        .lines()
        .filter(|l| l.to_lowercase().contains("not in 0.1"))
    {
        for name in ["Gronnerud", "Chisholm B", "chisholm_b"] {
            assert!(!line.contains(name), "PLAN.md: {line}");
        }
    }
}

/// Recheck 2 finding F9 is fixed: `tools/oracle/gen_acceleration.py` writes the acceleration
/// rows with the versions, the oracle value and k. No function is a known case.
const F9_FUNCTIONS: &str = "";

/// The fixture files: (path, text) of tests/fixtures/*.tsv and tests/data/*.tsv.
fn fixture_files() -> Vec<(String, String)> {
    // critical_fittings.tsv belongs to a planned module with its own layout; tests/critical_fittings_prereq.rs checks it.
    let mut v = files_in(&["tests/fixtures", "tests/data"], "tsv");
    v.retain(|(p, _)| !p.ends_with("/critical_fittings.tsv"));
    // uncertain_reference.tsv has its own layout; tests/uncertain.rs and tests/uncertain_boiling.rs replay it.
    v.retain(|(p, _)| !p.ends_with("/uncertain_reference.tsv"));
    v
}

/// (path, text) of the files of `dirs` with extension `ext`, sorted by path.
fn files_in(dirs: &[&str], ext: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for dir in dirs {
        let full = format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"));
        for e in std::fs::read_dir(full).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_some_and(|x| x == ext) {
                let text = std::fs::read_to_string(&path).unwrap();
                out.push((path.display().to_string(), text));
            }
        }
    }
    out.sort();
    out
}

/// The data rows (function, args, k) of one fixture text.
fn fixture_rows(text: &str) -> Vec<(&str, &str, &str)> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0], c[1], c[6])
        })
        .collect()
}

// D7.1: each fixture header names the generator, its version, Python, mpmath, numpy, fluids, the
// date and the precision; the MANIFEST lists each fixture of tests/fixtures (the gate runs
// tools/check_fixtures.py for the sha256).
#[test]
fn d7_1_fixture_headers_name_generator_and_versions() {
    let manifest = repo_file("tests/fixtures/MANIFEST");
    for (path, text) in fixture_files() {
        let head: Vec<&str> = text.lines().take_while(|l| l.starts_with('#')).collect();
        let head = head.join("\n");
        // The derivative fixture uses mpmath only (no numpy or fluids route) and states its digits.
        let words = if path.contains("derivatives") {
            "generator: tools/oracle/|python|mpmath|date|digits"
        } else {
            "generator: tools/oracle/|python|mpmath|numpy|fluids|date|eps"
        };
        for word in words.split('|') {
            assert!(head.contains(word), "{path}: header lacks {word}");
        }
        if path.contains("tests/fixtures/") {
            let file = path.rsplit('/').next().unwrap();
            assert!(manifest.contains(file), "MANIFEST lacks {file}");
        }
    }
}

// D7.2: the function test files take expected values from the fixtures through tests/common/ (the
// replay helper); none compares a result with a second call of the crate except route P.
#[test]
fn d7_2_tests_replay_fixtures() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    let missing: Vec<_> = SRC_MODULES
        .split('|')
        .filter(|m| *m != "phases")
        .map(|m| format!("{dir}/{m}.rs"))
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|t| !t.contains("common::")))
        .collect();
    assert!(
        missing.is_empty(),
        "test files without the fixture replay: {missing:?}"
    );
}

// D7.3: no fixture row tolerance is wider than the bound of PLAN.md C9: k in 1..=128, a power of 2.
#[test]
fn d7_3_fixture_tolerance_within_c9() {
    // The derivative fixture has no k column (its tolerance rule is in its own test file).
    let files = fixture_files()
        .into_iter()
        .filter(|(p, _)| !p.contains("derivatives"));
    for (path, text) in files {
        for (name, args, k) in fixture_rows(&text).into_iter().filter(|r| r.2 != "-") {
            let ok = k
                .parse::<u32>()
                .is_ok_and(|k| k.is_power_of_two() && k <= 128);
            assert!(ok, "{path}: {name} {args}: k {k}");
        }
    }
}

// D7.5: the hard cases of PLAN.md are fixture rows in f64 and f32: Smith at x = 0, the
// Lockhart-Martinelli gradient at 1e30, Friedel (its `1 - mu_g / mu_l` form).
#[test]
fn d7_5_hard_cases_in_the_fixtures() {
    for file in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv"] {
        let text = repo_file(file);
        let rows = fixture_rows(&text);
        let count = |f: &dyn Fn(&(&str, &str, &str)) -> bool| rows.iter().filter(|r| f(r)).count();
        let smith =
            count(&|r| r.0 == "smith_void_fraction" && r.1.split(' ').next() == Some("0.0"));
        let lm = count(&|r| {
            r.0 == "lockhart_martinelli_gradient" && (r.1.contains("e+30") || r.1.contains("1e30"))
        });
        let friedel = count(&|r| r.0 == "friedel_multiplier");
        println!(
            "{file}: smith x=0 {smith}, lockhart_martinelli_gradient 1e30 {lm}, friedel {friedel}"
        );
        assert!(smith >= 1 && lm >= 1 && friedel >= 1, "{file}");
    }
}

// D7.6: each of the 47 functions has at least 10 fixture rows in f64 and in f32.
#[test]
fn d7_6_fixture_rows_per_function() {
    let files = fixture_files();
    let mut short = Vec::new();
    for name in spec_names() {
        for f32_file in [false, true] {
            let n: usize = files
                .iter()
                .filter(|(p, _)| p.ends_with("_f32.tsv") == f32_file && !p.contains("derivatives"))
                .map(|(_, t)| fixture_rows(t).iter().filter(|r| r.0 == name).count())
                .sum();
            if n < 10 && !listed(F9_FUNCTIONS, &name) {
                short.push(format!("{name} f32={f32_file}: {n}"));
            }
        }
    }
    assert!(short.is_empty(), "{short:?}");
}

// D7.7: the mutants reports state that no mutant survives at the end of their run.
#[test]
fn d7_7_mutants_reports_have_no_survivor() {
    let one = repo_file("docs/mutants/1-float.md");
    assert!(one.contains("zero missed"), "docs/mutants/1-float.md");
    let two = repo_file("docs/mutants/2-chisholm-flow.md").replace('\n', " ");
    assert!(
        two.contains("with no misses or timeouts"),
        "docs/mutants/2-chisholm-flow.md"
    );
}

// D7.10: no_std without `std`, forbid(unsafe_code), default feature std, libm (and num_core, the
// owner exception) the only dependencies, and no allocation or unsafe in src/.
#[test]
fn d7_10_no_std_no_unsafe_libm_only() {
    let lib = repo_file("src/lib.rs");
    assert!(lib.contains("#![cfg_attr(not(feature = \"std\"), no_std)]"));
    assert!(lib.contains("#![cfg_attr(not(feature = \"simd\"), forbid(unsafe_code))]"));
    assert!(lib.contains("#![cfg_attr(feature = \"simd\", deny(unsafe_code))]"));
    let cargo = repo_file("Cargo.toml");
    assert!(cargo.contains("default = [\"std\"]"));
    let deps = cargo.split("[dependencies]").nth(1).unwrap();
    let deps = deps.split("\n[").next().unwrap();
    let names: Vec<&str> = deps
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split([' ', '=']).next().unwrap())
        .collect();
    assert_eq!(names, ["libm", "num_core"]);
    for module in SRC_MODULES.split('|').chain(["lib", "float", "error"]) {
        let text = repo_file(&format!("src/{module}.rs"));
        let banned = "unsafe |unsafe{|alloc::|Vec<|Box<|String|vec!|format!";
        assert!(
            !has_any(&text, banned),
            "src/{module}.rs: allocation or unsafe"
        );
    }
}

/// Compare spec text after folding case, white space, Markdown and subscript punctuation.
/// Powers keep their exponent digits, so a changed coefficient or exponent still fails.
fn spec_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '`' | '_' | '"'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Given the 47 release functions, their docs state their spec formulas, domains and citations.
#[test]
fn d6_4_spec_text_in_function_docs() {
    let functions = pub_fns();
    let mut count = 0;
    assert_ne!(spec_text("rho_g^0.5"), spec_text("rho_g^0.05"));
    assert_ne!(spec_text("1 - x"), spec_text("1 + x"));
    for (_, spec) in spec_files() {
        let names = spec
            .lines()
            .find_map(|line| line.strip_prefix("functions: ["))
            .unwrap()
            .trim_end_matches(']');
        for name in names.split(',').map(str::trim) {
            let function = functions.iter().find(|f| f.name == name).unwrap();
            let doc = spec_text(&function.doc);
            for line in spec.lines() {
                let line = line.trim();
                let value = [
                    "formula:",
                    "range_note:",
                    "- source:",
                    "locator:",
                    "read:",
                    "work:",
                ]
                .iter()
                .find_map(|key| line.strip_prefix(key));
                if let Some(value) = value {
                    assert!(doc.contains(&spec_text(value)), "{name}: missing {line}");
                }
            }
            count += 1;
        }
    }
    assert_eq!(count, 47);
}

/// Collect explicitly qualified calls and function-reference headings, including unknown names.
fn binding_doc_names(text: &str, prefix: &str) -> Vec<String> {
    let qualified = text.split(prefix).skip(1).map(|rest| {
        rest.chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect::<String>()
            .to_ascii_lowercase()
    });
    let headings = text.lines().filter_map(|line| {
        line.strip_prefix("### `")
            .and_then(|rest| rest.strip_suffix('`'))
            .map(str::to_ascii_lowercase)
    });
    qualified
        .chain(headings)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Given the four binding guides, all named calls have a spec or a documented helper role.
#[test]
fn d5_12_other_binding_docs_have_no_unknown_functions() {
    // The current API also has 13 post-release functions. Check their actual specs rather than
    // misreporting these implemented extensions as missing release-0.1 functions.
    let names: Vec<String> = files_in(&["spec"], "yaml")
        .into_iter()
        .flat_map(|(_, text)| {
            text.lines()
                .filter_map(|l| l.strip_prefix("functions: ["))
                .flat_map(|l| l.trim_end_matches(']').split(','))
                .map(|s| s.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    for (path, prefix) in [
        ("docs/excel.md", "FLUIDTWOPHASE."),
        ("docs/excel-xll.md", "FLUIDTWOPHASE."),
        ("docs/matlab.md", "ricemath.fluidtwophase."),
        ("docs/perl.md", "Math::RiceMath::FluidTwophase::"),
    ] {
        let text = repo_file(path);
        let found = binding_doc_names(&text, prefix);
        assert!(!found.is_empty(), "{path}: no names extracted");
        for name in found {
            let base = name
                .strip_suffix("_f32")
                .or_else(|| name.strip_suffix("_u"))
                .unwrap_or(&name);
            assert!(
                names.iter().any(|n| n == base)
                    || listed(
                        "phases|phases_new|version|functions|error_kind_name|error",
                        base
                    ),
                "{path}: unknown function {name}"
            );
        }
        for name in spec_names() {
            let shown = if prefix == "FLUIDTWOPHASE." {
                name.to_ascii_uppercase()
            } else {
                name.clone()
            };
            assert!(text.contains(&shown), "{path}: missing {shown}");
        }
        let mutation = format!("{text}\n{prefix}invented_correlation(0)\n");
        assert!(binding_doc_names(&mutation, prefix).contains(&"invented_correlation".into()));
    }
}

/// Check each test separately: replay counts come from fixtures; other assertions name route P.
/// This is a source audit guard, not a proof of arbitrary Rust data flow. The actual replay
/// helpers and property assertions run as tests, independently of this check.
fn expected_provenance_errors(text: &str) -> Vec<String> {
    text.split("#[test]")
        .skip(1)
        .filter_map(|part| {
            let start = part.find("fn ")?;
            let name = part[start + 3..].split('(').next()?;
            let body = part[start..].split("\n}").next()?;
            let replay = name.starts_with("replay_") && body.contains("replay_all::<")
                || body.contains("// Route O/X: fixture replay");
            let property = body.contains("// Route P: ");
            (!replay && !property).then(|| name.to_owned())
        })
        .collect()
}

/// Given each release function test, its expected values have a stated fixture or property route.
#[test]
fn d7_2_each_test_states_expected_value_provenance() {
    for (file, _) in spec_files() {
        let path = format!("tests/{}.rs", file.trim_end_matches(".yaml"));
        let text = repo_file(&path);
        assert!(text.contains("#[test]"), "{path}: no tests");
        assert!(
            expected_provenance_errors(&text).is_empty(),
            "{path}: {:?}",
            expected_provenance_errors(&text)
        );
    }
    // A self-comparison without a named property must fail the audit.
    let circular =
        "#[test]\nfn self_oracle() {\n let expected = f(x);\n assert_eq!(f(x), expected);\n}";
    assert_eq!(expected_provenance_errors(circular), ["self_oracle"]);
}
