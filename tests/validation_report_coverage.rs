//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason; no page gives a wrong number of report functions.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Documented functions that have no reference rows, each with the reason. A name here must not
/// be in the report. A function with an "open fault" (an entry outside its tolerance) goes here too.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "Phases::new",
        "constructor; checked by unit tests of the input rules, no reference rows",
    ),
    (
        "Phases::rho_liquid",
        "accessor; returns the stored value, no reference rows",
    ),
    (
        "Phases::rho_gas",
        "accessor; returns the stored value, no reference rows",
    ),
    (
        "Phases::mu_liquid",
        "accessor; returns the stored value, no reference rows",
    ),
    (
        "Phases::mu_gas",
        "accessor; returns the stored value, no reference rows",
    ),
    (
        "homogeneous_void_fraction_batch",
        "batch wrapper; checked against the scalar function by a property",
    ),
    (
        "homogeneous_density_batch",
        "batch wrapper; checked against the scalar function by a property",
    ),
    (
        "mcadams_viscosity_batch",
        "batch wrapper; checked against the scalar function by a property",
    ),
    (
        "slip_void_fraction_batch",
        "batch wrapper; checked against the scalar function by a property",
    ),
    (
        "batch_kernel",
        "helper of the batch wrappers; checked by a property, no reference rows",
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The names of the `### \`name\`` sections of the functions page.
fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### `")?.strip_suffix('`'))
        .map(str::to_string)
        .collect()
}

/// The names of the report entries.
fn reported() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| {
            let rest = l.split("\"name\":\"").nth(1)?;
            Some(rest.split('"').next()?.to_string())
        })
        .collect()
}

#[test]
fn given_documented_functions_when_compared_then_each_is_reported_or_listed() {
    let report = reported();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let missing: Vec<String> = documented()
        .into_iter()
        .filter(|n| !report.contains(n) && !listed.contains(n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the report and not listed: {missing:?}"
    );
}

#[test]
fn given_not_in_report_list_when_compared_then_no_name_is_reported() {
    let report = reported();
    let documented = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(
            documented.contains(*name),
            "{name}: no section in functions.md"
        );
    }
}

#[test]
fn given_report_when_read_then_every_entry_is_documented_and_unique() {
    let documented = documented();
    let text = read("docs/validation-report.json");
    let mut seen = BTreeSet::new();
    for line in text.lines().filter(|l| l.contains("\"name\":")) {
        let name = line
            .split("\"name\":\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .unwrap();
        let ty = line
            .split("\"type\":\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .unwrap();
        assert!(
            documented.contains(name),
            "{name} has no section in functions.md"
        );
        assert!(
            seen.insert((name.to_string(), ty.to_string())),
            "{name} {ty} twice"
        );
    }
}

#[test]
fn given_pages_when_read_then_no_wrong_number_of_report_functions() {
    let count = reported().len();
    for path in [
        "README.md",
        "docs/c-api.md",
        "docs/guide/accuracy-and-validation.md",
        "docs/excel.md",
        "docs/perl.md",
        "wasm/js/README.md",
    ] {
        for line in read(path)
            .lines()
            .filter(|l| l.contains("validation") && l.contains("report"))
        {
            let words: Vec<&str> = line.split_whitespace().collect();
            for pair in words.windows(2) {
                if matches!(pair[1], "functions" | "functions," | "functions.") {
                    if let Ok(n) = pair[0].parse::<usize>() {
                        // "first 31 functions" is true as a prefix of the report.
                        assert!(n <= count, "{path}: {n} functions, the report has {count}");
                    }
                }
            }
        }
    }
}
