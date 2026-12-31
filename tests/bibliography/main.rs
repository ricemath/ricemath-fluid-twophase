//! The bibliography check (`tools/bibliography.py --check`) fails, with the name of the function,
//! for each fault that the register rules name. Each test copies the small sample tree of
//! `tests/bibliography/sample/`, breaks one thing and runs the check.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let target = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_tree(&item.path(), &target);
        } else {
            fs::copy(item.path(), target).unwrap();
        }
    }
}

/// A fresh copy of the sample tree for the test `name`.
fn sample(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bibliography-{name}"));
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample"),
        &dir,
    );
    dir
}

/// Runs the check on the tree; returns whether it passed and what it said.
fn check(dir: &Path) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg("--root")
        .arg(dir)
        .arg("--check")
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), said)
}

fn edit(dir: &Path, file: &str, from: &str, to: &str) {
    let path = dir.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} has no {from:?}");
    fs::write(path, text.replace(from, to)).unwrap();
}

fn append(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    let mut old = fs::read_to_string(&path).unwrap();
    old.push_str(text);
    fs::write(path, old).unwrap();
}

fn fails_naming(dir: &Path, needle: &str) {
    let (passed, said) = check(dir);
    assert!(!passed, "the check passed: {said}");
    assert!(
        said.contains(needle),
        "the check does not say {needle:?}: {said}"
    );
}

// Given the sample tree, when the check runs, then it passes.
#[test]
fn the_sample_passes() {
    let dir = sample("passes");
    let (passed, said) = check(&dir);
    assert!(passed, "{said}");
}

// Given a new public function with no entry, when the check runs, then it fails and names it.
#[test]
fn a_function_with_no_entry_fails_and_is_named() {
    let dir = sample("no_entry");
    append(
        &dir,
        "src/sample.rs",
        "\n/// New.\npub fn brand_new(x: f64) -> f64 {\n    x\n}\n",
    );
    fails_naming(&dir, "brand_new: no entry");
}

// Given a function whose only ref has read none, when it is not in the gap list, then it fails.
#[test]
fn an_unread_function_outside_the_gap_list_fails() {
    let dir = sample("not_in_gaps");
    fs::write(dir.join("docs/missing-citations.txt"), "").unwrap();
    fails_naming(&dir, "fitted: incomplete");
}

// Given a gap name that is not in first-gaps.txt, when the check runs, then it fails.
#[test]
fn a_gap_name_outside_first_gaps_fails() {
    let dir = sample("not_in_first");
    fs::write(dir.join("docs/bibliography/first-gaps.txt"), "").unwrap();
    fails_naming(&dir, "fitted: not in docs/bibliography/first-gaps.txt");
}

// Given a complete function in the gap list, when the check runs, then it fails and names it.
#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let dir = sample("complete_in_gaps");
    append(&dir, "docs/missing-citations.txt", "double\tnot needed\n");
    append(&dir, "docs/bibliography/first-gaps.txt", "double\n");
    fails_naming(&dir, "double: the function is complete");
}

// Given an entry for a name that is not in src/, when the check runs, then it fails.
#[test]
fn a_name_not_in_src_fails() {
    let dir = sample("ghost");
    append(
        &dir,
        "docs/bibliography/functions.toml",
        "\n[\"ghost\"]\nkind = \"same-as\"\nof = \"double\"\n",
    );
    fails_naming(&dir, "ghost: no such public function");
}

// Given a ref that names no work, when the check runs, then it fails and names the function.
#[test]
fn a_ref_with_no_work_fails() {
    let dir = sample("no_work");
    edit(
        &dir,
        "docs/bibliography/functions.toml",
        "work = \"smith1990\"",
        "work = \"nobody2000\"",
    );
    fails_naming(&dir, "fitted: ref names no work");
}

// Given a via ref with no via key, when the check runs, then it fails.
#[test]
fn a_via_ref_without_via_fails() {
    let dir = sample("no_via");
    edit(
        &dir,
        "docs/bibliography/functions.toml",
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 3\", read = \"via\"",
    );
    fails_naming(&dir, "fitted: read via needs via");
}

// Given a missing method heading, when the check runs, then it fails and names the function.
#[test]
fn a_missing_heading_fails() {
    let dir = sample("no_heading");
    edit(
        &dir,
        "docs/bibliography/functions.toml",
        "sample.md#fitted",
        "sample.md#absent",
    );
    fails_naming(&dir, "fitted: method section missing");
}

// Given a direct ref with no locator, when the check runs, then it fails.
#[test]
fn a_direct_ref_without_locator_fails() {
    let dir = sample("no_locator");
    edit(
        &dir,
        "docs/bibliography/functions.toml",
        "read = \"none\"",
        "read = \"direct\"",
    );
    fails_naming(&dir, "fitted: a direct or via ref needs a locator");
}

// Given a rustdoc file that differs from the output of --write, when the check runs, it fails.
#[test]
fn a_changed_generated_file_fails() {
    let dir = sample("drift");
    edit(&dir, "src/sample.rs", "- Kind:", "- Kinds:");
    fails_naming(&dir, "src/sample.rs: differs");
}

// Given a works.bib with a hand edit, when the check runs, it passes and writes the file again.
#[test]
fn a_made_file_is_written_and_not_compared() {
    let dir = sample("made");
    append(&dir, "docs/bibliography/works.bib", "% hand edit\n");
    fs::remove_file(dir.join("docs/pages/bibliography.md")).unwrap();
    let (passed, said) = check(&dir);
    assert!(passed, "{said}");
    let bib = fs::read_to_string(dir.join("docs/bibliography/works.bib")).unwrap();
    assert!(!bib.contains("hand edit"));
    assert!(dir.join("docs/pages/bibliography.md").is_file());
}

// Given a spec citation that says read direct for a work nobody read, when the check runs, it fails.
#[test]
fn a_spec_citation_above_the_register_fails() {
    let dir = sample("spec_read");
    fs::create_dir_all(dir.join("spec")).unwrap();
    fs::write(
        dir.join("spec/sample.yaml"),
        "citations:\n  - source: \"Smith (1990)\"\n    locator: \"p. 1\"\n    read: direct\n    work: smith1990\n",
    )
    .unwrap();
    fails_naming(&dir, "citation of smith1990 says read: direct");
}

// Generated forms share the plain citation; handwritten forms still require entries.
#[test]
fn generated_forms_inherit_citations_but_handwritten_ratio_functions_are_checked() {
    let dir = sample("generated_forms");
    fs::create_dir_all(dir.join("src/generated")).unwrap();
    fs::write(
        dir.join("src/generated/forms.rs"),
        "pub fn sample_ratio() {}\n",
    )
    .unwrap();
    let (passed, said) = check(&dir);
    assert!(passed, "{said}");
    append(&dir, "src/sample.rs", "\npub fn handwritten_ratio() {}\n");
    fails_naming(&dir, "handwritten_ratio: no entry");
}
