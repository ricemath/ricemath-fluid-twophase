//! Given/When/Then regression tests for lint standard v1 enforcement.

use std::path::Path;
use std::process::Command;

fn check_python(assertions: &str) {
    let checker = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py");
    let script = format!("import runpy, sys\nchecker = runpy.run_path(sys.argv[1])\n{assertions}");
    let output = Command::new("python3")
        .args(["-I", "-c", &script])
        .arg(checker)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_malformed_ruff_baseline_when_checked_then_rejected() {
    check_python(
        r#"
parse = checker['baseline_pairs']
header = 'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n'
for entry in [
    '"tools/example.py" = ["S603", invalid]',
    '"tools/example.py" = ["S603", "not-a-code"]',
    '"tools/example.py" = ["S603"] trailing',
    '"tools/example.py" = ["S603"]\n"tools/example.py" = ["S607"]',
]:
    assert parse(header + entry)[1], entry
pairs, faults = parse(header + '"tools/example.py" = ["S603", "S607"]')
assert not faults, faults
assert pairs == {('tools/example.py', 'S603'), ('tools/example.py', 'S607')}
"#,
    );
}

#[test]
fn given_conditional_attributes_when_checked_then_allow_and_missing_reason_detected() {
    check_python(
        r##"
allow = checker['ALLOW_ATTR']
counts = checker['expect_names']
assert allow.search('#' + '[cfg_attr(feature = "std", allow(dead_code))]')
assert allow.search('#!' + '[cfg_attr(test, inline, allow(dead_code))]')
assert counts('#' + '[expect(dead_code, unused_imports, reason = "documented")]') == (2, 0)
assert counts('#' + '[cfg_attr(test, expect(dead_code))]') == (1, 1)
assert counts('#' + '[expect(dead_code)]') == (1, 1)
"##,
    );
}

#[test]
fn given_repository_when_self_test_runs_then_three_mutations_rejected() {
    let output = Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
        .arg("--self-test")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("3 mutations rejected"));
}
