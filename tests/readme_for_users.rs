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
    let mut last = 0;
    for heading in [
        "\n**Languages:**",
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "\n<!-- user-page -->",
    ] {
        let at = README
            .find(heading)
            .unwrap_or_else(|| panic!("missing: {heading}"));
        assert!(at > last, "out of order: {heading}");
        last = at;
    }
    assert!(!README.contains("\n## Other languages\n"));
}

// Given README.md, when read, then it shows the install command and the release dates.
#[test]
fn has_cargo_add_line_and_release_dates() {
    assert!(README.contains("cargo add ricemath-fluid-twophase"));
    assert!(README.contains("### 0.1.2 (2026-12-14)"));
    assert!(README.contains("### 0.1.1 (2026-12-12)"));
    assert!(README.contains("### 0.1.0 (2026-12-08)"));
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

// Given README.md, when searched, then the status "not yet published" does not appear.
#[test]
fn has_no_progress_status() {
    assert!(!README.contains("not yet published"));
    assert!(!README.contains("Status:"));
}

// Given README.md, when the public functions are compared, then each has a section with all parts.
#[test]
fn each_function_has_all_parts() {
    let sections: Vec<&str> = README.split("\n### `").skip(1).collect();
    assert!(
        sections.len() >= 48,
        "function sections: {}",
        sections.len()
    );
    for section in sections {
        let name = section.split('`').next().unwrap_or_default();
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "- **Inputs:**\n\n  - `",
            "- **Result:** ",
            "- **Errors:** ",
            "- **Example:**",
            "  It prints:",
            "- **Method:** ",
        ] {
            assert!(section.contains(part), "{name}: missing {part}");
        }
    }
}

// Given README.md, when every link is read, then each is absolute or a `#` link in the page.
#[test]
fn links_are_absolute_or_anchors() {
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://github.com/ricemath/ricemath-fluid-twophase/")
                || target.starts_with("https://justanyone.com")
                || target.starts_with('#'),
            "link: {target}"
        );
    }
}

// Given README.md, when the Sources section is read, then it does not say that a source was read.
#[test]
fn sources_do_not_claim_reading() {
    let sources = README
        .split("\n## Sources\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("Sources section");
    assert!(!sources.contains("was read"));
    assert!(sources.contains("PROVENANCE.md"));
}

// Given README.md, when every table is listed, then no table has four or more columns.
#[test]
fn tables_have_at_most_three_columns() {
    let mut fenced = false;
    for line in README.lines() {
        fenced ^= line.trim_start().starts_with("```");
        if !fenced && line.trim_start().starts_with('|') {
            let pipes = line.replace("\\|", "").matches('|').count();
            assert!(pipes <= 4, "wide table row: {line}");
        }
    }
}

// Given the Rust blocks of README.md, when measured, then no line is longer than 72 characters.
#[test]
fn rust_lines_fit_the_crates_io_column() {
    for block in README.split("```rust\n").skip(1) {
        for line in block.split("```").next().unwrap_or_default().lines() {
            let code = line.trim_start_matches(' ');
            assert!(line.chars().count() <= 72, "long line: {code}");
        }
    }
}
