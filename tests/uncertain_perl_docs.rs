//! Checks of the Perl page: the plain call comes first, then a separate uncertain-input section.

use std::fs;

const PAGE: &str = "docs/perl.md";

#[test]
fn plain_calls_come_before_the_uncertain_section() {
    let page = fs::read_to_string(PAGE).expect("page");
    let section = page.find("## Uncertain inputs").expect("section");
    let functions = page.find("## Functions").expect("functions");
    assert!(functions < section, "plain functions come first");
    assert!(
        !page[..section].to_lowercase().contains("uncertain"),
        "no uncertainty term before the section"
    );
}

#[test]
fn section_has_side_by_side_calls_and_correlation_guidance() {
    let page = fs::read_to_string(PAGE).expect("page");
    let section = &page[page.find("## Uncertain inputs").expect("section")..];
    let section = &section[..section.find("\n## Errors").expect("end")];
    assert!(section.contains("Plain calls do not change"));
    assert!(section.contains("# Plain call: returns a number."));
    assert!(section.contains("# Same call with an uncertainty"));
    assert!(section.contains("**The inputs are independent.**"));
    assert!(section.contains("correlations would be\nlost"));
    assert!(section.contains("g[i] * g[j] * s[i] * s[j] * C[i][j]"));
    assert!(section.contains("near_limit"));
}
