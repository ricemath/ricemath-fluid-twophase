//! Checks that README.md reads as a crate page for Rust users.

const README: &str = include_str!("../README.md");

// Given README.md, when read, then the first line is the crate name.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-twophase"));
}

// Given README.md, when read, then the main headings come in order.
#[test]
fn headings_are_in_order() {
    let install = README.find("\n## Install\n").expect("Install heading");
    let example = README.find("\n## Example\n").expect("Example heading");
    let cite = README
        .find("\n## Citations and licence\n")
        .expect("Citations heading");
    assert!(install < example && example < cite);
    if let Some(other) = README.find("\n## Other languages\n") {
        assert!(other > example);
    }
}

// Given README.md, when read, then it shows the install command.
#[test]
fn has_cargo_add_line() {
    assert!(README.contains("cargo add ricemath-fluid-twophase"));
}

// Given README.md, when searched, then no text about repository work is found.
#[test]
fn has_no_factory_text() {
    for bad in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(bad), "README has: {bad}");
    }
}

// Given README.md, when read, then each language has its own header.
#[test]
fn each_language_has_header_and_link() {
    for (head, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        assert!(README.contains(&format!("\n{head}\n")), "{head}");
        assert!(README.contains(&format!("]({doc})")), "{doc}");
    }
}
