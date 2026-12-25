//! Coverage of the Excel add-in: each function of the C header with an uncertainty form has a `_U`
//! form in `excel-xll/src/udf_list.h`, or is in the reasoned list below.
//! Given/When/Then: each test names its criterion in its first comment line.
//! The test reads the header and the list; it reads no log file and writes no state to a file
//! (the removal test writes only a copy in a temporary directory).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions that have an uncertainty form in the C header but cannot have a `_U` form, each with
/// its reason. A reason must appear in `docs/uncertainty-scope.md`. The list is empty today: every
/// function with a `_propagate` form has a `_U` form.
const CANNOT_HAVE_U: &[(&str, &str)] = &[];

const PLACEHOLDER_REASONS: &[&str] = &["not written yet", "todo", "tbd", "later", "missing"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names (f64 form, in header order) that have a `_propagate` form in the uncertainty headers.
fn header_names(root: &Path) -> Vec<String> {
    let dir = root.join("capi").join("include");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("capi/include is readable")
        .map(|e| e.expect("entry").path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.contains("uncertain")
                    && Path::new(n)
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("h"))
            })
        })
        .collect();
    files.sort();
    let mut names: Vec<String> = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("header is readable");
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("int32_t rm_fluidtwophase_") else {
                continue;
            };
            let Some(call) = rest.split('(').next() else {
                continue;
            };
            let name = call
                .strip_suffix("_propagate_f32")
                .or_else(|| call.strip_suffix("_propagate"));
            if let Some(name) = name {
                if !names.iter().any(|n| n == name) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

/// Names with a `UDFU(name,` line in `excel-xll/src/udf_list.h`.
fn xll_names(root: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(root.join("excel-xll").join("src").join("udf_list.h"))
        .expect("udf_list.h is readable");
    text.lines()
        .filter_map(|l| l.strip_prefix("UDFU("))
        .filter_map(|l| l.split(',').next())
        .map(|n| n.trim().to_string())
        .collect()
}

/// Checks a list of exemptions against the scope page; returns the failures.
fn check_reasons(list: &[(&str, &str)], scope_text: &str) -> Vec<String> {
    let scope = scope_text.to_lowercase();
    let mut errors = Vec::new();
    for (name, reason) in list {
        let r = reason.trim().to_lowercase();
        if r.is_empty() {
            errors.push(format!("{name}: empty reason"));
        } else if PLACEHOLDER_REASONS.iter().any(|p| r.contains(p)) {
            errors.push(format!("{name}: reason '{reason}' is not a reason"));
        } else if !scope.contains(&r) {
            errors.push(format!(
                "{name}: reason '{reason}' is not in docs/uncertainty-scope.md"
            ));
        }
    }
    errors
}

/// Returns the failures of the coverage check for the inputs under `root`.
fn coverage_errors(root: &Path, list: &[(&str, &str)]) -> Vec<String> {
    let scope = fs::read_to_string(root.join("docs").join("uncertainty-scope.md"))
        .expect("scope page is readable");
    let mut errors = check_reasons(list, &scope);
    let have = xll_names(root);
    for name in header_names(root) {
        if !have.contains(&name) && !list.iter().any(|(n, _)| *n == name) {
            errors.push(format!(
                "{name}: no _U form in excel-xll/ and not in the reasoned list"
            ));
        }
    }
    errors
}

#[test]
fn every_uncertain_function_has_a_u_form_or_a_reason() {
    // Given the C header and excel-xll/, when the coverage test runs, it passes only if each
    // function with an uncertainty form has a _U form or is in the reasoned list.
    assert!(
        !header_names(&root()).is_empty(),
        "the header has uncertainty forms"
    );
    let errors = coverage_errors(&root(), CANNOT_HAVE_U);
    assert!(errors.is_empty(), "coverage failures: {errors:?}");
}

#[test]
fn a_removed_u_form_fails_and_is_named() {
    // Given a copy of the inputs with one _U form removed, when the coverage test runs, it fails
    // and names that function.
    let tmp = std::env::temp_dir().join(format!("xll_coverage_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    for sub in ["capi/include", "excel-xll/src", "docs"] {
        fs::create_dir_all(tmp.join(sub)).expect("temp dir");
    }
    for entry in fs::read_dir(root().join("capi/include")).expect("include dir") {
        let p = entry.expect("entry").path();
        fs::copy(
            &p,
            tmp.join("capi/include").join(p.file_name().expect("name")),
        )
        .expect("copy");
    }
    fs::copy(
        root().join("docs/uncertainty-scope.md"),
        tmp.join("docs/uncertainty-scope.md"),
    )
    .expect("copy scope");
    let victim = header_names(&root())[0].clone();
    let list = fs::read_to_string(root().join("excel-xll/src/udf_list.h")).expect("udf_list.h");
    let prefix = format!("UDFU({victim},");
    let kept: Vec<&str> = list.lines().filter(|l| !l.starts_with(&prefix)).collect();
    assert_eq!(
        kept.len() + 1,
        list.lines().count(),
        "exactly one line removed"
    );
    fs::write(tmp.join("excel-xll/src/udf_list.h"), kept.join("\n")).expect("write copy");
    let errors = coverage_errors(&tmp, CANNOT_HAVE_U);
    let _ = fs::remove_dir_all(&tmp);
    assert!(
        errors.iter().any(|e| e.starts_with(&format!("{victim}:"))),
        "errors: {errors:?}"
    );
}

#[test]
fn placeholder_and_empty_reasons_are_rejected() {
    // Given a reasoned list entry with the reason "not written yet" or an empty reason, when the
    // coverage test runs, it fails.
    let scope = fs::read_to_string(root().join("docs/uncertainty-scope.md")).expect("scope page");
    assert_eq!(check_reasons(&[("f", "not written yet")], &scope).len(), 1);
    assert_eq!(check_reasons(&[("f", "")], &scope).len(), 1);
    assert_eq!(
        check_reasons(&[("f", "a reason nobody wrote down")], &scope).len(),
        1
    );
    let real = "batch and simd function: takes slices of numbers and writes a slice of results";
    let errs = check_reasons(&[("f", real)], &scope);
    assert!(errs.is_empty(), "{errs:?}");
}

#[test]
fn the_gate_runs_the_coverage_test() {
    // Given tools/gate.sh, when it runs, it runs the coverage test.
    let gate = fs::read_to_string(root().join("tools/gate.sh")).expect("gate.sh");
    assert!(
        gate.contains("--test xll_coverage"),
        "gate.sh runs tests/xll_coverage.rs"
    );
}
