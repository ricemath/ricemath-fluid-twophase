//! Given/When/Then regression tests for the public-function documentation gate.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// True when the program succeeds; repository tests require it.
fn can_start(program: &str) -> bool {
    let started = Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        started || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {program}"
    );
    if !started {
        eprintln!("SKIP: {program} cannot start");
    }
    started
}

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

struct SourceTree(PathBuf);

impl SourceTree {
    fn new(source: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/fn-docs-{}-{}",
            std::process::id(),
            NEXT_CASE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(root.join("nested")).unwrap();
        std::fs::write(root.join("nested/functions.rs"), source).unwrap();
        Self(root)
    }

    fn check(&self) -> Output {
        Command::new("python3")
            .arg("-I")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"))
            .arg(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for SourceTree {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

const DOCS: &str =
    "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";

#[test]
fn given_missing_sections_when_checked_then_reports_each_section_and_line() {
    if !can_start("python3") {
        return;
    }
    for section in ["Usage", "Examples", "See also"] {
        let source = DOCS.replace(&format!("/// # {section}\n"), "");
        let tree = SourceTree::new(&format!("{source}pub fn sample() {{}}\n"));
        let output = tree.check();
        assert_eq!(output.status.code(), Some(1));
        let diagnostic = String::from_utf8(output.stdout).unwrap();
        assert!(
            diagnostic.contains("nested/functions.rs:6:"),
            "{diagnostic}"
        );
        assert!(
            diagnostic.contains(&format!("missing # {section}")),
            "{diagnostic}"
        );
    }
    let output = SourceTree::new("pub fn bare() {}\n").check();
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    for section in ["Usage", "Examples", "See also"] {
        assert!(diagnostic.contains(&format!("# {section}")), "{diagnostic}");
    }
}

#[test]
fn given_multiline_result_when_errors_missing_then_fails() {
    if !can_start("python3") {
        return;
    }
    let source = format!(
        "{DOCS}#[must_use]\npub fn sample<T>(\n    value: T,\n) -> core::result::Result<T, Error> {{ Ok(value) }}\n"
    );
    let output = SourceTree::new(&source).check();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
    let output = SourceTree::new(&format!("/// # Errors\n/// Invalid input.\n{source}")).check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_attributes_and_non_result_when_checked_then_passes() {
    if !can_start("python3") {
        return;
    }
    let source = format!(
        "{DOCS}#[cfg_attr(\n    feature = \"std\",\n    must_use\n)]\npub const fn sample() -> u32 {{ 1 }}\n"
    );
    let output = SourceTree::new(&source).check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_comments_strings_and_private_functions_when_checked_then_ignored() {
    if !can_start("python3") {
        return;
    }
    let source = r####"
//! pub fn module_documentation() {}
/* outer /* nested */
pub fn comment() {}
*/
const TEXT: &str = r###"
pub fn raw_string() {}
"###;
const OTHER: &str = "
pub fn string() {}
";
fn private() {}
pub(crate) fn internal() {}
"####;
    let output = SourceTree::new(source).check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_headings_only_in_example_when_checked_then_missing_sections_fail() {
    if !can_start("python3") {
        return;
    }
    let source =
        "/// # Examples\n/// ```text\n/// # Usage\n/// # See also\n/// ```\npub fn sample() {}\n";
    let output = SourceTree::new(source).check();
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("# Usage"), "{diagnostic}");
    assert!(diagnostic.contains("# See also"), "{diagnostic}");
}

#[test]
fn given_inline_function_when_undocumented_then_fails_without_borrowing_docs() {
    if !can_start("python3") {
        return;
    }
    let source = format!("{DOCS}pub fn documented() {{}} pub fn bare() {{}}\n");
    let output = SourceTree::new(&source).check();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("bare: missing")
    );
}

#[test]
fn given_result_argument_when_return_is_plain_then_errors_not_required() {
    if !can_start("python3") {
        return;
    }
    let source =
        format!("{DOCS}pub fn sample(callback: fn() -> Result<(), Error>) -> u32 {{ 1 }}\n");
    let output = SourceTree::new(&source).check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_crate_when_documentation_checked_then_passes() {
    if !can_start("python3") {
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_ratio_functions_are_checked() {
    if !can_start("python3") {
        return;
    }
    let tree = SourceTree::new(&format!("{DOCS}pub fn sample() {{}}\n"));
    std::fs::create_dir_all(tree.0.join("generated")).unwrap();
    std::fs::write(
        tree.0.join("generated/forms.rs"),
        "pub fn sample_ratio() {}\n",
    )
    .unwrap();
    let output = tree.check();
    assert!(output.status.success(), "{output:?}");
    std::fs::write(
        tree.0.join("nested/forms.rs"),
        "pub fn handwritten_ratio() {}\n",
    )
    .unwrap();
    let output = tree.check();
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("handwritten_ratio: missing")
    );
}
