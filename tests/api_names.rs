//! The names of the plain public functions: each one is in the pins, in the edge test and in the validation report.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_fluidtwophase_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of each file of a folder, in name order; empty when the folder is absent.
fn read_folder(name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let mut files: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| Some(file.ok()?.path()))
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let header = read_folder("capi/include");
    // The register is the joined file and the pieces, so a clean tree sees the names too.
    let register =
        read("docs/bibliography/functions.toml") + &read_folder("docs/bibliography/functions.d");
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

/// The names with a line `// not here: NAME: REASON` in the edge test.
fn excused() -> BTreeSet<String> {
    read("tests/edge_inputs.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("// not here: ")?.split_once(':'))
        .map(|(name, _)| name.trim().to_string())
        .collect()
}

fn missing(text: &str, excused: &BTreeSet<String>) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()) && !excused.contains(name))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    // The pins are the test of the plain calls, its cases and its data.
    let pins = read("tests/plain_api_unchanged.rs")
        + &read_folder("tests/plain_api_cases")
        + &read("tests/data/plain_api.txt");
    // A helper with no numbers to test is excused in the pins and the edge test; the report has a row for it.
    let none = BTreeSet::new();
    for (what, text, excuse) in [
        ("the pins of the plain calls", pins, excused()),
        (
            "tests/edge_inputs.rs",
            read("tests/edge_inputs.rs"),
            excused(),
        ),
        ("the validation report", report, none),
    ] {
        let lost = missing(&text, &excuse);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(
        missing(&rest.join(" "), &BTreeSet::new()),
        core::slice::from_ref(first)
    );
}
