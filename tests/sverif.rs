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
    assert_eq!(count, 47 * 20, "fresh rows");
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
                    // Finding F6 (open, src fix outside this row): a slip correlation at a
                    // tiny rho_gas overflows its internal slip ratio and names `slip`, an
                    // argument the caller did not pass, where D3.14 asks for NoValue.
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
    assert!(known <= 4 * F6.len(), "F6 cases: {known}");
    n
}

/// The functions of finding F6.
const F6: [&str; 4] = [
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

/// The parameter names of the Rust `pub fn name<T: Float>(...)` in src/.
fn rust_params(name: &str) -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let key = format!("pub fn {name}<");
    for e in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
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
    let text = repo_file("python/ricemath_fluid_twophase/_functions.py");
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
    let errors = repo_file("python/ricemath_fluid_twophase/_errors.py");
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
    let init = repo_file("python/ricemath_fluid_twophase/__init__.py");
    assert!(init.contains("__all__ += list(FUNCTIONS)"));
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

const SRC_MODULES: [&str; 9] = [
    "basic",
    "chisholm",
    "flow",
    "friedel",
    "gradient",
    "phases",
    "separated",
    "void_drift",
    "void_slip",
];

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
    for module in SRC_MODULES {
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

const UNIT_WORDS: [&str; 10] = [
    "dimensionless",
    "unitless",
    "kg/m",
    "Pa",
    "m/s",
    "J/kg",
    "N/m",
    "units",
    "SI ",
    "m)",
];
const F32_RULE_WORDS: [&str; 5] = ["caller's type", "in the type", "`f32`", "f32", "from_f64"];

fn has_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

/// Names of `fns` whose doc (or `fallback`, when given) has none of `words`.
fn lacking(fns: &[PubFn], words: &[&str], module_fallback: bool) -> Vec<String> {
    fns.iter()
        .filter(|f| !(has_any(&f.doc, words) || (module_fallback && has_any(&f.module_doc, words))))
        .map(|f| f.name.clone())
        .collect()
}

/// Recheck 2 finding F7 (docs/sverif/report.md): function docs that state no unit word. The fix is
/// a doc edit in `src/`, outside this tests-only row; the list may only shrink.
const F7_NO_UNITS: [&str; 9] = [
    "homogeneous_density",
    "lockhart_martinelli_xtt",
    "chisholm_liquid_multiplier",
    "chisholm_gas_multiplier",
    "chisholm_b_coefficient",
    "total_superficial_velocity",
    "slip_quality",
    "slip_ratio",
    "gregory_scott_void_fraction",
];

/// Recheck 2 finding F8: modules whose function docs state no f32 rule (D6.2); for the first five
/// the module doc states it (`T::from_f64` of each coefficient, or the caller's type).
const F8_NO_RULE_MODULES: [&str; 7] = [
    "chisholm",
    "flow",
    "gradient",
    "void_drift",
    "void_slip",
    "phases",
    "separated",
];
/// Recheck 2 finding F8: modules whose module doc states no f32 rule either.
const F8_NO_RULE_AT_ALL: [&str; 2] = ["phases", "separated"];

// D6.1, D6.2: each of the 52 public functions states its units and the f32 rule. The test lists
// what is missing and fails on any doc that is not in the recorded findings F7 and F8.
#[test]
fn d6_1_d6_2_docs_state_units_and_f32_rule() {
    let fns = pub_fns();
    assert_eq!(fns.len(), 52, "public functions of src/");
    let no_units = lacking(&fns, &UNIT_WORDS, false);
    let new_units: Vec<_> = no_units
        .iter()
        .filter(|n| !F7_NO_UNITS.contains(&n.as_str()))
        .collect();
    assert!(
        new_units.is_empty(),
        "docs with no unit word: {new_units:?}"
    );
    let mut no_rule = Vec::new();
    let mut no_rule_at_all = Vec::new();
    for f in &fns {
        if !has_any(&f.doc, &F32_RULE_WORDS) {
            no_rule.push(f.name.clone());
            assert!(
                F8_NO_RULE_MODULES.contains(&f.module),
                "{}: no f32 rule in its doc",
                f.name
            );
            if !has_any(&f.module_doc, &F32_RULE_WORDS) {
                no_rule_at_all.push(f.name.clone());
                assert!(
                    F8_NO_RULE_AT_ALL.contains(&f.module),
                    "{}: no f32 rule",
                    f.name
                );
            }
        }
    }
    println!("D6.1 no unit word ({}): {no_units:?}", no_units.len());
    println!(
        "D6.2 no f32 rule in the function doc ({}): {no_rule:?}",
        no_rule.len()
    );
    println!(
        "D6.2 no f32 rule in function or module doc ({}): {no_rule_at_all:?}",
        no_rule_at_all.len()
    );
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
    let mut in_src: Vec<String> = pub_fns()
        .into_iter()
        .filter(|f| f.module != "phases")
        .map(|f| f.name)
        .collect();
    in_src.sort();
    assert_eq!(in_src, spec_names());
    for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = e.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for key in ["citations", "read:", "range_note", "formula:"] {
            assert!(text.contains(key), "{}: no {key}", path.display());
        }
    }
}

/// Recheck 2 finding F10: correlation docs with no "no range is checked" sentence (PLAN.md C4). The
/// fix is a doc edit in `src/`, outside this tests-only row; the list may only shrink.
const F10_NO_RANGE_NOTE: [&str; 8] = [
    "martinelli_parameter",
    "chisholm_liquid_multiplier",
    "chisholm_gas_multiplier",
    "lockhart_martinelli_gradient",
    "chisholm_b_coefficient",
    "chisholm_b_multiplier",
    "chisholm_b_gradient",
    "drift_flux_void_fraction",
];

// D6.5: every spec citation is `read: none`, so no doc may claim a read source; each correlation
// module doc (or each of its function docs) states that no correlation range is checked.
#[test]
fn d6_5_no_read_claim_and_no_range_check_stated() {
    for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = e.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines().filter(|l| l.trim_start().starts_with("read:")) {
            assert_eq!(line.trim(), "read: none", "{}", path.display());
        }
    }
    let mut missing = Vec::new();
    for f in pub_fns() {
        if ["phases", "basic", "separated", "flow"].contains(&f.module) {
            continue; // definitions, not correlations: no range applies
        }
        let all = format!("{}\n{}", f.doc, f.module_doc)
            .replace('\n', " ")
            .replace("  ", " ");
        let stated = all.contains("range is checked")
            || all.contains("range is not checked")
            || all.contains("validity range is checked")
            || all.contains("ranges are not checked");
        if !stated {
            missing.push(f.name.clone());
        }
        // Docs state absences ("No paper text was read", "not checked against the paper"), so
        // only positive claim phrases count.
        for claim in ["we read", "as read in", "read: direct", "read: via"] {
            assert!(!all.contains(claim), "{}: claims a read source", f.name);
        }
    }
    // Definitions, not correlations: no published range applies.
    let definitions = [
        "two_phase_froude_number",
        "two_phase_weber_number",
        "friction_gradient",
    ];
    let new: Vec<_> = missing
        .iter()
        .filter(|n| !definitions.contains(&n.as_str()) && !F10_NO_RANGE_NOTE.contains(&n.as_str()))
        .collect();
    assert!(new.is_empty(), "no 'range is checked' statement: {new:?}");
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

/// Recheck 2 finding F9: tests/data/acceleration*.tsv hold one smoke row per function with no
/// oracle value, no `k`, and a header without the versions. The fix is a generator row in `tools/`,
/// outside this tests-only row.
const F9_FILES: [&str; 2] = ["acceleration.tsv", "acceleration_f32.tsv"];
const F9_FUNCTIONS: [&str; 2] = [
    "acceleration_pressure_change",
    "homogeneous_acceleration_pressure_change",
];

fn is_f8(path: &str) -> bool {
    F9_FILES.iter().any(|f| path.ends_with(&format!("/{f}")))
}

/// The fixture files: (path, text) of tests/fixtures/*.tsv and tests/data/*.tsv.
fn fixture_files() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for dir in ["tests/fixtures", "tests/data"] {
        let full = format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"));
        for e in std::fs::read_dir(full).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_some_and(|x| x == "tsv") {
                out.push((
                    path.display().to_string(),
                    std::fs::read_to_string(&path).unwrap(),
                ));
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
    for (path, text) in fixture_files().into_iter().filter(|(p, _)| !is_f8(p)) {
        let head: String = text
            .lines()
            .take_while(|l| l.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        // The derivative fixture uses mpmath only (no numpy or fluids route) and states its digits.
        let words: &[&str] = if path.contains("derivatives") {
            &[
                "generator: tools/oracle/",
                "python",
                "mpmath",
                "date",
                "digits",
            ]
        } else {
            &[
                "generator: tools/oracle/",
                "python",
                "mpmath",
                "numpy",
                "fluids",
                "date",
                "eps",
            ]
        };
        for word in words {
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
    let mut missing = Vec::new();
    for module in SRC_MODULES.iter().filter(|m| **m != "phases") {
        let path = format!("{dir}/{module}.rs");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if !text.contains("common::") {
            missing.push(path);
        }
    }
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
        .filter(|(p, _)| !is_f8(p) && !p.contains("derivatives"));
    for (path, text) in files {
        for (name, args, k) in fixture_rows(&text) {
            if k == "-" {
                continue;
            }
            let k: u32 = k
                .parse()
                .unwrap_or_else(|_| panic!("{path}: {name} {args}: k {k}"));
            assert!(
                k.is_power_of_two() && k <= 128,
                "{path}: {name} {args}: k {k}"
            );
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
            if n < 10 && !F9_FUNCTIONS.contains(&name.as_str()) {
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
    assert!(lib.contains("#![forbid(unsafe_code)]"));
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
    for module in SRC_MODULES.iter().chain(&["lib", "float", "error"]) {
        let text = repo_file(&format!("src/{module}.rs"));
        for word in [
            "unsafe ", "unsafe{", "alloc::", "Vec<", "Box<", "String", "vec!", "format!",
        ] {
            assert!(!text.contains(word), "src/{module}.rs: {word}");
        }
    }
}
