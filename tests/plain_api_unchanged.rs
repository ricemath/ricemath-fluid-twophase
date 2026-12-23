//! A caller who wants no uncertainty must see no change: the public signatures, the C header
//! functions and the result bits of the plain scalar functions are pinned in
//! `tests/data/plain_api.txt`. A new function is allowed; a changed or missing one fails.
//! To write the data again (this test never writes it):
//! `cargo test --offline --locked --test plain_api_write -- --ignored`
#[path = "plain_api_cases/header.rs"]
mod header;
#[path = "plain_api_cases/results.rs"]
mod results;
#[path = "plain_api_cases/sigs.rs"]
mod sigs;

use std::collections::HashSet;

fn pinned() -> Vec<String> {
    std::fs::read_to_string("tests/data/plain_api.txt")
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(str::to_owned)
        .collect()
}

fn check(prefix: &str, now: &[String]) {
    let now: HashSet<_> = now.iter().collect();
    let bad: Vec<_> = pinned()
        .into_iter()
        .filter(|l| l.starts_with(prefix) && !now.contains(l))
        .collect();
    assert!(bad.is_empty(), "changed or missing: {bad:#?}");
}

#[test]
fn pinned_rust_signatures_unchanged() {
    // Given the pinned signatures, when the sources are read, then each is still present.
    check("sig ", &sigs::source_signatures());
}

#[test]
fn pinned_c_header_functions_unchanged() {
    check("capi ", &header::header_functions());
}

#[test]
fn pinned_result_bits_unchanged() {
    check("res ", &results::result_lines());
}

#[test]
fn pin_has_enough_points() {
    let p = pinned();
    let res = p.iter().filter(|l| l.starts_with("res f64 ")).count();
    assert!(res >= 3 * 60, "{res}");
    assert!(p.iter().filter(|l| l.starts_with("capi ")).count() >= 60);
    assert!(
        !p.iter().any(|l| l.contains(" err:")),
        "pinned points must be normal"
    );
}
