//! Checks of the Java page: the plain example comes first, then a separate uncertainty section.

use std::fs;

const PAGE: &str = "java/README.md";

#[test]
fn plain_example_comes_before_the_uncertainty_section() {
    let page = fs::read_to_string(PAGE).expect("page");
    let example = page.find("## Example").expect("example");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(example < section);
    assert!(!page[..section].to_lowercase().contains("uncertain"));
}

#[test]
fn section_shows_plain_and_measured_calls_and_unchanged_plain_calls() {
    let page = fs::read_to_string(PAGE).expect("page");
    let section = &page[page
        .find("## Numbers with an uncertainty")
        .expect("section")..];
    let section = &section[..section.find("\n## Functions that").expect("end")];
    assert!(section.contains("Plain calls do not change"));
    assert!(section.contains("// Plain call"));
    assert!(section.contains("FluidTwophase.thomVoidFraction(0.3, 20.0)"));
    assert!(
        section.contains("thomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2))")
    );
    assert!(section.contains("near_limit"));
}
