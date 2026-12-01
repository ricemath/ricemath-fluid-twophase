//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Table, num, opt};
use ricemath_fluid_twophase::Float;

const PLAN: [&str; 31] = [
    "armand_void_fraction",
    "chisholm_gas_multiplier",
    "chisholm_liquid_multiplier",
    "chisholm_void_fraction",
    "drift_flux_void_fraction",
    "equilibrium_quality",
    "friction_gradient",
    "friedel_multiplier",
    "gas_velocity",
    "homogeneous_density",
    "homogeneous_void_fraction",
    "hydrostatic_gradient",
    "liquid_velocity",
    "lockhart_martinelli_gradient",
    "lockhart_martinelli_void_fraction",
    "lockhart_martinelli_xtt",
    "martinelli_parameter",
    "mcadams_viscosity",
    "momentum_density",
    "muller_steinhagen_heck_gradient",
    "rouhani_axelsson_void_fraction",
    "slip_quality",
    "slip_ratio",
    "slip_void_fraction",
    "smith_void_fraction",
    "superficial_gas_velocity",
    "superficial_liquid_velocity",
    "two_phase_froude_number",
    "two_phase_weber_number",
    "void_weighted_density",
    "zivi_void_fraction",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    let plan: Vec<String> = PLAN.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(names::<f64>(), plan, "values.tsv");
    assert_eq!(names::<f32>(), plan, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The rows of a function whose arguments start with `first` (relative match 1e-6) and
/// whose error column is `error` (`None`: a value row).
fn has(t: &Table, function: &str, first: &[f64], error: Option<&str>) -> bool {
    let (f, e) = (t.col("function"), t.col("error"));
    t.rows.iter().any(|r| {
        let a: Vec<f64> = r[t.col("args")].split(' ').map(num).collect();
        r[f] == function
            && a.len() >= first.len()
            && a.iter()
                .zip(first)
                .all(|(z, w)| (z - w).abs() <= 1e-6 * w.abs())
            && error.map_or(r[e] == "-", |want| r[e] == want)
    })
}

/// The hard cases of `PLAN.md` have rows in both files.
#[test]
fn the_hard_cases_have_rows() {
    let t64 = Table::read::<f64>();
    let t32 = Table::read::<f32>();
    for t in [&t64, &t32] {
        // x = 0: Smith's published form is NaN; the void fractions are 0; Xtt is infinite.
        assert!(has(t, "smith_void_fraction", &[0.0], None), "{}", t.name);
        assert!(has(t, "lockhart_martinelli_void_fraction", &[0.0], None));
        assert!(has(t, "lockhart_martinelli_xtt", &[0.0], Some("NoValue")));
        // The product dp_liquid * dp_gas overflows (1e60) and underflows (1e-60) in f32.
        assert!(has(t, "lockhart_martinelli_gradient", &[1e30, 1e30], None));
        assert!(has(
            t,
            "lockhart_martinelli_gradient",
            &[1e-30, 1e-30],
            None
        ));
        // Friedel with near and equal viscosities (1 - mu_g / mu_l cancels).
        assert!(has(
            t,
            "friedel_multiplier",
            &[0.5, 958.35, 0.5975, 1e-3, 0.999_999e-3],
            None
        ));
        assert!(has(
            t,
            "friedel_multiplier",
            &[0.5, 958.35, 0.5975, 1e-3, 1e-3],
            None
        ));
        // Qualities next to 0 and 1.
        assert!(has(t, "homogeneous_void_fraction", &[1e-30], None));
        assert!(has(t, "momentum_density", &[0.5, 1.0 - 1e-6], None));
        // The relations of the Phases value.
        assert!(has(
            t,
            "zivi_void_fraction",
            &[0.3],
            Some("InvalidInput:rho_gas")
        ));
        assert!(has(
            t,
            "friedel_multiplier",
            &[0.3],
            Some("InvalidInput:mu_gas")
        ));
    }
    // 1 / X^2 at X = 1e-30 is a value in f64 and above the largest f32.
    assert!(has(&t64, "chisholm_liquid_multiplier", &[1e-30], None));
    assert!(has(
        &t32,
        "chisholm_liquid_multiplier",
        &[1e-30],
        Some("NoValue")
    ));
    // An enthalpy just above the liquid enthalpy (the difference h - h_l is exact).
    let small = t64.rows.iter().any(|r| {
        r[t64.col("function")] == "equilibrium_quality"
            && opt(&r[t64.col("o")]).is_some_and(|v| v > 0.0 && v < 1e-6)
    });
    assert!(small);
}
