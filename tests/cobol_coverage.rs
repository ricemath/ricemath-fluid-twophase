//! COBOL coverage check: every function with an uncertainty form in the C header has a -U entry in
//! `cobol/copy/RMTWOPHP.cpy`, or is in the reasoned list below.
//!
//! Given the header and the cobol/ listing, when the check runs, then it passes only when no function
//! is missing. Given a copy of the listing with one form removed, then the check fails and names it.

use std::collections::BTreeSet;
use std::path::Path;

/// Functions that cannot have a COBOL -U form: (name, reason). Empty: the earlier tasks reported none.
const NO_FORM: &[(&str, &str)] = &[];

/// Base names of the functions with an uncertainty form in the header (`_f32` counts with `f64`).
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_fluid") else {
            continue;
        };
        let rest = rest
            .strip_prefix("twophase_")
            .or_else(|| rest.strip_prefix("_twophase_"));
        let Some(rest) = rest else { continue };
        let name = rest.split('(').next().unwrap_or("");
        for suffix in ["_propagate_f32", "_propagate", "_f32_u", "_u"] {
            if let Some(base) = name.strip_suffix(suffix) {
                set.insert(base.to_string());
                break;
            }
        }
    }
    set
}

/// Names of the functions without a -U entry in the listing and not in the reasoned list.
fn missing(header: &str, listing: &str) -> Vec<String> {
    header_functions(header)
        .into_iter()
        .filter(|f| !NO_FORM.iter().any(|(n, _)| n == f))
        .filter(|f| !listing.contains(&format!("\"rm_fluidtwophase_{f}_propagate\"")))
        .collect()
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

const HEADER: &str = "capi/include/ricemath_fluid_twophase_uncertain.h";
const LISTING: &str = "cobol/copy/RMTWOPHP.cpy";

#[test]
fn every_function_with_an_uncertainty_form_has_a_cobol_form() {
    let header = read(HEADER);
    assert_eq!(header_functions(&header).len(), 60);
    assert_eq!(missing(&header, &read(LISTING)), Vec::<String>::new());
}

#[test]
fn check_fails_and_names_the_function_when_a_form_is_removed() {
    let header = read(HEADER);
    let listing = read(LISTING);
    let dir = std::env::temp_dir().join(format!("cobol_cov_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy_path = dir.join("RMTWOPHP.cpy");
    let victim = "homogeneous_density";
    let cut = listing.replace(
        &format!("\"rm_fluidtwophase_{victim}_propagate\""),
        "\"removed\"",
    );
    assert_ne!(cut, listing);
    std::fs::write(&copy_path, &cut).unwrap();
    let got = missing(&header, &std::fs::read_to_string(&copy_path).unwrap());
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(got, vec![victim.to_string()]);
}

#[test]
fn every_reasoned_entry_has_a_real_reason() {
    for (name, reason) in NO_FORM {
        let r = reason.to_lowercase();
        assert!(!name.is_empty() && reason.len() > 10, "{name}");
        assert!(!r.contains("not written") && !r.contains("todo"), "{name}");
    }
}
