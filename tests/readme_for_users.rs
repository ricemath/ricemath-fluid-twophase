//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README
        .lines()
        .scan(0_usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| line.trim_end() == heading)
        .map(|(start, _)| start)
}

// Given README.md, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-twophase"));
}

// Given README.md, when its headings are read, then Install, Example and Citations come in order.
#[test]
fn main_headings_are_in_order() {
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    if let Some(other) = heading_position("## Other languages") {
        assert!(
            example < other,
            "## Other languages must come after ## Example"
        );
    }
}

// Given README.md, when it is searched, then it has the cargo add command.
#[test]
fn install_uses_cargo_add() {
    assert!(README.contains("cargo add ricemath-fluid-twophase"));
}

// Given README.md, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_repository_work_text() {
    for text in [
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
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

// Given README.md, when the language section is read, then each language has a header,
// a status and a link to its document.
#[test]
fn each_language_has_status_and_link() {
    let other = heading_position("## Other languages").expect("## Other languages");
    let section = &README[other..];
    let mut last = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = section
            .find(&format!("\n{header}\n"))
            .unwrap_or_else(|| panic!("missing {header}"));
        assert!(start > last, "{header} is out of order");
        last = start;
        let body = section[start + header.len() + 2..]
            .split("\n#")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("See [{document}]({document}).")),
            "{header} has no link to {document}"
        );
    }
}
