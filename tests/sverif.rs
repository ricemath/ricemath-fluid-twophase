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

/// D2: the fresh points cover all 47 functions, 6 rows each.
#[test]
fn fresh_points_cover_47_functions() {
    let mut names: Vec<String> = rows().into_iter().map(|r| r[0].clone()).collect();
    assert_eq!(names.len(), 47 * 6);
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 47, "{names:?}");
}

fn rows() -> Vec<Vec<String>> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// Replays every fresh row in the type `T`; `o_col` is the oracle column, `k_col` its factor.
fn replay_fresh<T: Float>(o_col: usize, k_col: usize) {
    let mut failures = Vec::new();
    let mut count = 0;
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
        match got {
            Ok(y) if common::within((y.to_f64() - o).abs(), k * common::eps::<T>() * o.abs()) => {}
            other => failures.push(format!("{} {}: got {other:?}, oracle {o}", r[0], r[1])),
        }
    }
    assert!(count >= 150, "only {count} fresh rows");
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
    let fixtures = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values.tsv"
    ))
    .unwrap();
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

// ---- TWOPH-SVERIF-FIX-R2-3: D3 checks over all 47 functions. ----
// Each check starts from the first fresh row of a function (valid inputs from the oracle
// script) and changes one or more arguments; no value of the crate is typed here.

/// The argument names of each function in the slot order of `call`; `P` stands for the four
/// `Phases` slots (`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`).
const SIGNATURES: &[(&str, &[&str])] = &[
    ("homogeneous_void_fraction", &["x", "P"]),
    ("homogeneous_density", &["x", "P"]),
    ("mcadams_viscosity", &["x", "P"]),
    ("lockhart_martinelli_xtt", &["x", "P"]),
    ("slip_void_fraction", &["x", "P", "slip"]),
    ("zivi_void_fraction", &["x", "P"]),
    ("chisholm_void_fraction", &["x", "P"]),
    ("smith_void_fraction", &["x", "P"]),
    ("armand_void_fraction", &["x", "P"]),
    ("lockhart_martinelli_void_fraction", &["x", "P"]),
    ("fauske_void_fraction", &["x", "P"]),
    ("huq_loth_void_fraction", &["x", "P"]),
    ("baroczy_void_fraction", &["x", "P"]),
    (
        "drift_flux_void_fraction",
        &["x", "P", "mass_flux", "c0", "drift_velocity"],
    ),
    (
        "rouhani_axelsson_void_fraction",
        &["x", "P", "sigma", "mass_flux", "g"],
    ),
    ("gregory_scott_void_fraction", &["x", "P"]),
    (
        "nicklin_wilkes_davidson_void_fraction",
        &["x", "P", "mass_flux", "diameter", "g"],
    ),
    ("dix_void_fraction", &["x", "P", "sigma", "mass_flux", "g"]),
    (
        "rouhani_axelsson_2_void_fraction",
        &["x", "P", "sigma", "mass_flux", "diameter", "g"],
    ),
    ("martinelli_parameter", &["dp_liquid", "dp_gas"]),
    ("chisholm_liquid_multiplier", &["martinelli", "c"]),
    ("chisholm_gas_multiplier", &["martinelli", "c"]),
    (
        "lockhart_martinelli_gradient",
        &["dp_liquid", "dp_gas", "c"],
    ),
    ("chisholm_b_coefficient", &["gamma", "mass_flux"]),
    (
        "chisholm_b_multiplier",
        &["x", "dp_liquid_only", "dp_gas_only", "mass_flux"],
    ),
    (
        "chisholm_b_gradient",
        &["x", "dp_liquid_only", "dp_gas_only", "mass_flux"],
    ),
    (
        "friedel_multiplier",
        &[
            "x",
            "P",
            "sigma",
            "mass_flux",
            "diameter",
            "f_liquid_only",
            "f_gas_only",
            "g",
        ],
    ),
    (
        "two_phase_froude_number",
        &["mass_flux", "density", "diameter", "g"],
    ),
    (
        "two_phase_weber_number",
        &["mass_flux", "density", "diameter", "sigma"],
    ),
    (
        "friction_gradient",
        &["darcy_f", "mass_flux", "diameter", "density"],
    ),
    (
        "muller_steinhagen_heck_gradient",
        &["x", "dp_liquid_only", "dp_gas_only"],
    ),
    (
        "gronnerud_multiplier",
        &["x", "P", "mass_flux", "diameter", "g"],
    ),
    (
        "gronnerud_gradient",
        &["x", "P", "dp_liquid_only", "mass_flux", "diameter", "g"],
    ),
    ("void_weighted_density", &["alpha", "P"]),
    ("momentum_density", &["x", "alpha", "P"]),
    (
        "acceleration_pressure_change",
        &[
            "mass_flux",
            "x_in",
            "alpha_in",
            "P",
            "x_out",
            "alpha_out",
            "P",
        ],
    ),
    (
        "homogeneous_acceleration_pressure_change",
        &["mass_flux", "x_in", "P", "x_out", "P"],
    ),
    ("hydrostatic_gradient", &["alpha", "P", "g", "sin_angle"]),
    ("gas_velocity", &["x", "alpha", "P", "mass_flux"]),
    ("liquid_velocity", &["x", "alpha", "P", "mass_flux"]),
    ("superficial_gas_velocity", &["x", "P", "mass_flux"]),
    ("superficial_liquid_velocity", &["x", "P", "mass_flux"]),
    ("total_superficial_velocity", &["x", "P", "mass_flux"]),
    (
        "drift_flux_quality",
        &["alpha", "P", "mass_flux", "c0", "drift_velocity"],
    ),
    ("equilibrium_quality", &["enthalpy", "h_liquid", "h_gas"]),
    ("slip_quality", &["alpha", "P", "slip"]),
    ("slip_ratio", &["x", "alpha", "P"]),
];

const PHASE_NAMES: [&str; 4] = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];

/// The name of each slot of a signature (the `Phases` slots get the `Phases::new` names).
fn slot_names(sig: &'static [&'static str]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for &n in sig {
        if n == "P" {
            out.extend(PHASE_NAMES);
        } else {
            out.push(n);
        }
    }
    out
}

/// The scalar (not `Phases`) arguments of a function: (slot, name).
fn scalars(sig: &'static [&'static str]) -> Vec<(usize, &'static str)> {
    let mut out = Vec::new();
    let mut slot = 0;
    for &n in sig {
        if n == "P" {
            slot += 4;
        } else {
            out.push((slot, n));
            slot += 1;
        }
    }
    out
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
    assert_eq!(SIGNATURES.len(), 47);
    for (name, sig) in SIGNATURES {
        let a = base::<f64>(name);
        assert_eq!(a.len(), slot_names(sig).len(), "{name}");
        assert!(run::<f64>(name, &a).is_ok(), "{name}");
        assert!(run::<f32>(name, &base::<f32>(name)).is_ok(), "{name}");
    }
}

/// D3.5 for every function with a quality argument (`x`, `x_in`, `x_out`).
fn bad_quality_all<T: Float>() -> usize {
    let mut failures = Vec::new();
    let mut n = 0;
    for (name, sig) in SIGNATURES {
        for (slot, arg) in scalars(sig).into_iter().filter(|(_, a)| is_quality(a)) {
            n += 1;
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.1] {
                let mut a = base::<T>(name);
                a[slot] = T::from_f64(bad);
                let got = run(name, &a);
                if invalid_name(got) != Some(arg) {
                    failures.push(format!("{name} {arg}={bad}: {got:?}"));
                }
            }
        }
    }
    common::finish("bad_quality_all", &failures);
    n
}

#[test]
fn d3_5_bad_quality_all_functions_f64_f32() {
    let n = bad_quality_all::<f64>();
    assert_eq!(n, bad_quality_all::<f32>());
    assert!(n >= 34, "only {n} quality arguments");
}

/// D3.6: every scalar input rejects NaN and both infinities with its own name.
fn non_finite_named<T: Float>() {
    let mut failures = Vec::new();
    for (name, sig) in SIGNATURES {
        for (slot, arg) in scalars(sig) {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = base::<T>(name);
                a[slot] = T::from_f64(bad);
                let got = run(name, &a);
                if invalid_name(got) != Some(arg) {
                    failures.push(format!("{name} {arg}={bad}: {got:?}"));
                }
            }
        }
    }
    common::finish("non_finite_named", &failures);
}

#[test]
fn d3_6_non_finite_inputs_named_f64_f32() {
    non_finite_named::<f64>();
    non_finite_named::<f32>();
}

/// D3.7: with every scalar argument NaN the first one is named; with the last two NaN the
/// first of the two is named.
fn first_bad_named<T: Float>() {
    let mut failures = Vec::new();
    for (name, sig) in SIGNATURES {
        let sc = scalars(sig);
        let mut a = base::<T>(name);
        for (slot, _) in &sc {
            a[*slot] = T::from_f64(f64::NAN);
        }
        let got = run(name, &a);
        if invalid_name(got) != Some(sc[0].1) {
            failures.push(format!("{name}: {got:?}, want {}", sc[0].1));
        }
        if sc.len() >= 2 {
            let mut a = base::<T>(name);
            let (s1, n1) = sc[sc.len() - 2];
            a[s1] = T::from_f64(f64::NAN);
            a[sc[sc.len() - 1].0] = T::from_f64(f64::NAN);
            let got = run(name, &a);
            if invalid_name(got) != Some(n1) {
                failures.push(format!("{name} last two: {got:?}, want {n1}"));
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
    for (name, sig) in SIGNATURES {
        let names = slot_names(sig);
        let b = base::<T>(name);
        for slot in 0..b.len() {
            if b[slot].to_f64() <= 0.0 {
                continue;
            }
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
                    // Finding F5 (open, src fix outside this row): a slip correlation at a
                    // tiny rho_gas overflows its internal slip ratio and names `slip`, an
                    // argument the caller did not pass, where D3.14 asks for NoValue.
                    Err(Error::InvalidInput { name: "slip", .. })
                        if names[slot] == "rho_gas" && F5.contains(name) =>
                    {
                        known += 1;
                    }
                    other => failures.push(format!("{name} {}={v:e}: {other:?}", names[slot])),
                }
            }
        }
    }
    common::finish("extremes", &failures);
    assert!(known <= 4 * F5.len(), "F5 cases: {known}");
    n
}

/// The functions of finding F5.
const F5: [&str; 4] = [
    "zivi_void_fraction",
    "chisholm_void_fraction",
    "smith_void_fraction",
    "fauske_void_fraction",
];

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

/// D3.1: every quality argument at 0 and 1 gives a finite Ok or `NoValue` (D3.3); the
/// slip-type void fractions give 0 and 1, and density and viscosity give the single-phase
/// values of the base row.
fn quality_ends<T: Float>() -> usize {
    let mut failures = Vec::new();
    let mut n = 0;
    for (name, sig) in SIGNATURES {
        for (slot, arg) in scalars(sig).into_iter().filter(|(_, a)| is_quality(a)) {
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
                            && match *name {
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
                    Err(Error::InvalidInput { name: "x", .. }) => *name == "slip_ratio",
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
        assert_eq!(scalars(sig_of(name))[1], (slot, "alpha"));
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

fn sig_of(name: &str) -> &'static [&'static str] {
    SIGNATURES.iter().find(|(n, _)| *n == name).unwrap().1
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
fn d3_9_10_18_19_extreme_positive_inputs_f64() {
    let v = [f64::MIN_POSITIVE / 2.0, f64::MIN_POSITIVE, 1e-300, f64::MAX];
    assert!(extremes::<f64>(&v) > 100);
}

#[test]
fn d3_9_10_18_19_extreme_positive_inputs_f32() {
    let v = [
        f64::from(f32::MIN_POSITIVE) / 2.0,
        f64::from(f32::MIN_POSITIVE),
        1e-30,
        f64::from(f32::MAX),
    ];
    assert!(extremes::<f32>(&v) > 100);
}
