//! Writes `tests/data/plain_api.txt` again. Run only when a change of a plain result or signature
//! is wanted (owner decision):
//! `cargo test --offline --locked --test plain_api_write -- --ignored`
//! The test `plain_api_unchanged.rs` never writes the data.
#[path = "plain_api_cases/header.rs"]
mod header;
#[path = "plain_api_cases/results.rs"]
mod results;
#[path = "plain_api_cases/sigs.rs"]
mod sigs;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run by hand"]
fn write_plain_api_data() {
    let header = "# Pinned plain API of ricemath-fluid-twophase: signatures (sig), C header functions (capi) and\n\
# result bits (res <type> <function> <point> <bits or err:input>).\n\
# Written by: cargo test --offline --locked --test plain_api_write -- --ignored\n";
    let mut all = sigs::source_signatures();
    all.extend(header::header_functions());
    all.extend(results::result_lines());
    let text = all.join("\n") + "\n";
    std::fs::write("tests/data/plain_api.txt", format!("{header}{}", text)).unwrap();
}
