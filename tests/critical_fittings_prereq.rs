//! Prerequisite tests for the `critical_fittings` module registration, its oracle fixture and
//! its spec (row TWOPH-X39-FLOW-PATTERN-MAPS-TAITEL-DUK-RS-3-1).
//!
//! 1. Leung omega rows hold the `w = 1` check value `r = exp(-1/2)` within 1e-15 relative.
//! 2. The generator is reproducible and the MANIFEST lines match (`tools/check_fixtures.py`).
//! 3. The fixture holds rows for all six methods, the edge rows and the error rows.
//! 4. The spec gives units, range and citation with a `read` field for each function.
//! 5. `src/lib.rs` registers the module and the module has no public function.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// True when the program succeeds; repository tests require it.
fn can_start(program: &str) -> bool {
    let started = Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        started || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {program}"
    );
    if !started {
        eprintln!("SKIP: {program} cannot start");
    }
    started
}

const FIXTURE: &str = "tests/fixtures/critical_fittings.tsv";
const GENERATOR: &str = "tools/oracle/gen_critical_fittings.py";
const FUNCTIONS: [&str; 6] = [
    "critical_pressure_ratio_leung",
    "critical_mass_flux_leung",
    "critical_slip_ratio_fauske",
    "critical_slip_ratio_moody",
    "fitting_multiplier_homogeneous",
    "fitting_multiplier_chisholm",
];

/// Bitwise equality of two floats read from the fixture.
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

fn read(rel: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), rel].iter().collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// One fixture row: function, numeric arguments, error kind and the float64 value.
struct Row {
    function: String,
    args: Vec<f64>,
    error: String,
    value: Option<f64>,
}

fn rows() -> Vec<Row> {
    read(FIXTURE)
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            Row {
                function: c[0].to_string(),
                args: c[1].split(' ').map(|v| v.parse().unwrap()).collect(),
                error: c[2].to_string(),
                value: c[3].parse().ok(),
            }
        })
        .collect()
}

fn value_rows<'a>(all: &'a [Row], name: &str) -> Vec<&'a Row> {
    all.iter()
        .filter(|r| r.function == name && r.error == "-")
        .collect()
}

fn find(all: &[Row], name: &str, args: &[f64]) -> f64 {
    value_rows(all, name)
        .into_iter()
        .find(|r| r.args.iter().zip(args).all(|(a, b)| same(*a, *b)))
        .and_then(|r| r.value)
        .unwrap_or_else(|| panic!("no row {name} {args:?}"))
}

#[test]
fn leung_omega_fixture_holds_the_w_equals_1_check_value() {
    let all = rows();
    let got = find(&all, FUNCTIONS[0], &[1.0]);
    let want = (-0.5_f64).exp();
    assert!(
        (got - want).abs() <= 1e-15 * want,
        "w = 1: {got} against {want}"
    );
    // The mass flux row at w = 1 is r sqrt(p0 rho0).
    let flux = find(&all, FUNCTIONS[1], &[1.0, 1.0e6, 800.0]);
    let expect = got * (1.0e6_f64 * 800.0).sqrt();
    assert!(
        (flux - expect).abs() <= 1e-14 * expect,
        "{flux} against {expect}"
    );
}

#[test]
fn oracle_fixtures_are_reproducible_and_listed_in_the_manifest() {
    if !can_start("python3") {
        return;
    }
    let check = Command::new("python3")
        .args(["-I", "tools/check_fixtures.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let manifest = read("tests/fixtures/MANIFEST");
    for path in [FIXTURE, GENERATOR] {
        assert!(
            manifest.lines().any(|l| l.ends_with(&format!(" {path}"))),
            "{path} is not in MANIFEST"
        );
    }
    // Check reproducibility when available; repository tests require mpmath.
    let has_mpmath = Command::new("python3")
        .args(["-I", "-c", "import mpmath"])
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        has_mpmath || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: mpmath"
    );
    if has_mpmath {
        let run = Command::new("python3")
            .args(["-I", GENERATOR, "--check"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("python3 runs");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stdout)
        );
    }
}

#[test]
fn fixtures_cover_every_method_and_the_out_of_range_cases() {
    let all = rows();
    for name in FUNCTIONS {
        assert!(!value_rows(&all, name).is_empty(), "{name}: no value rows");
        assert!(
            all.iter().any(|r| r.function == name && r.error != "-"),
            "{name}: no error rows"
        );
    }
    // Chisholm B = 1 equals the homogeneous row.
    for r in value_rows(&all, FUNCTIONS[5])
        .iter()
        .filter(|r| same(r.args[3], 1.0))
    {
        let want = find(&all, FUNCTIONS[4], &r.args[..3]);
        let got = r.value.unwrap();
        assert!((got - want).abs() <= 1e-15 * want.abs(), "{:?}", r.args);
    }
    // x = 0 and x = 1 edge rows.
    for r in value_rows(&all, FUNCTIONS[4]) {
        let ratio = r.args[1] / r.args[2];
        if same(r.args[0], 0.0) {
            assert!(same(r.value.unwrap(), 1.0));
        } else if same(r.args[0], 1.0) {
            assert!((r.value.unwrap() - ratio).abs() <= 1e-13 * ratio);
        }
    }
    for edge in [0.0, 1.0] {
        let chisholm = value_rows(&all, FUNCTIONS[5]);
        assert!(chisholm.iter().any(|r| same(r.args[0], edge)));
    }
}

#[test]
fn fixtures_mark_out_of_range_rows_as_errors() {
    let all = rows();
    // Out-of-range rows are marked as errors, with no value.
    let errors: Vec<&Row> = all.iter().filter(|r| r.error != "-").collect();
    assert!(
        errors
            .iter()
            .all(|r| r.error.starts_with("InvalidInput:") && r.value.is_none())
    );
    let any_error = |f: &dyn Fn(&Row) -> bool| errors.iter().any(|r| f(r));
    assert!(any_error(
        &|r| r.function == FUNCTIONS[0] && same(r.args[0], 0.0)
    ));
    assert!(any_error(&|r| r.function == FUNCTIONS[0] && r.args[0] < 0.0));
    assert!(any_error(&|r| r.args.iter().any(|v| v.is_nan())));
    assert!(any_error(&|r| r.args.iter().any(|v| v.is_infinite())));
    assert!(any_error(
        &|r| r.function == FUNCTIONS[1] && r.error.ends_with(":p0")
    ));
    assert!(any_error(
        &|r| r.function == FUNCTIONS[1] && r.error.ends_with(":rho0")
    ));
    assert!(any_error(&|r| r.function == FUNCTIONS[4] && r.args[0] > 1.0));
    assert!(any_error(&|r| r.function == FUNCTIONS[4] && r.args[0] < 0.0));
    assert!(any_error(
        &|r| r.function == FUNCTIONS[2] && r.args[0] < r.args[1]
    ));
    assert!(any_error(
        &|r| r.function == FUNCTIONS[5] && r.error.ends_with(":b")
    ));
}

#[test]
fn spec_lists_units_range_and_citation_for_each_function() {
    let spec = read("spec/critical_fittings.yaml");
    for name in [
        "critical_pressure_ratio_leung",
        "critical_mass_flux_leung",
        "critical_slip_ratio_fauske",
        "critical_slip_ratio_moody",
        "fitting_multiplier_homogeneous",
        "fitting_multiplier_chisholm",
    ] {
        assert!(
            spec.contains(&format!("pub fn {name}<")),
            "{name}: no signature"
        );
        assert!(
            spec.contains(&format!("  {name}: ")),
            "{name}: no formula and units line"
        );
    }
    assert!(spec.contains("range_note:"));
    assert!(spec.contains("kg/(m^2 s)") && spec.contains("Pa"));
    let citations = spec.matches("    read: none").count();
    assert!(citations >= 4, "each citation needs a read field");
    assert_eq!(spec.matches("    locator:").count(), citations);
    assert!(spec.contains("Leung") && spec.contains("Fauske") && spec.contains("Moody"));
}

#[test]
fn module_is_registered_and_empty() {
    assert!(read("src/lib.rs").contains("pub mod critical_fittings;"));
    let module = read("src/critical_fittings.rs");
    assert!(module.contains("pub fn critical_pressure_ratio_leung"));
    assert!(!module.contains("unsafe"));
}
