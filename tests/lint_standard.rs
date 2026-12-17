//! Given/When/Then regression tests for lint standard v1 enforcement.

use std::path::Path;
use std::process::Command;

/// True when `tool` runs. A repository-tool test that needs a missing tool skips with a reason.
fn tool_available(tool: &str, test: &str) -> bool {
    let found = Command::new(tool).arg("--version").output().is_ok();
    if !found {
        eprintln!("SKIP {test}: the tool {tool} is not installed");
    }
    found
}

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
    if !tool_available(
        "python3",
        "given_malformed_ruff_baseline_when_checked_then_rejected",
    ) {
        return;
    }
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
    if !tool_available(
        "python3",
        "given_conditional_attributes_when_checked_then_allow_and_missing_reason_detected",
    ) {
        return;
    }
    check_python(
        r#"
allow = checker['ALLOW_ATTR']
counts = checker['expect_names']
assert allow.search('#' + '[cfg_attr(feature = "std", allow(dead_code))]')
assert allow.search('#!' + '[cfg_attr(test, inline, allow(dead_code))]')
assert counts('#' + '[expect(dead_code, unused_imports, reason = "documented")]') == (2, 0)
assert counts('#' + '[cfg_attr(test, expect(dead_code))]') == (1, 1)
assert counts('#' + '[expect(dead_code)]') == (1, 1)
"#,
    );
}

#[test]
fn given_repository_when_self_test_runs_then_seven_mutations_rejected() {
    if !tool_available(
        "python3",
        "given_repository_when_self_test_runs_then_seven_mutations_rejected",
    ) {
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
        .arg("--self-test")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("7 mutations rejected"));
}

#[test]
fn given_ruff_process_failure_when_checked_then_not_accepted_as_clean() {
    if !tool_available(
        "python3",
        "given_ruff_process_failure_when_checked_then_not_accepted_as_clean",
    ) {
        return;
    }
    check_python(
        r#"
import pathlib, tempfile
rule = checker['rule5']
rule.__globals__['shutil'].which = lambda _: '/unavailable/ruff'
with tempfile.TemporaryDirectory() as temporary:
    root = pathlib.Path(temporary)
    (root / 'tools/lint').mkdir(parents=True)
    (root / 'tools/lint/ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n', encoding='utf-8')
    (root / 'tools/example.py').write_text('', encoding='utf-8')
    for status, stdout in [(2, ''), (2, '[]'), (0, '')]:
        rule.__globals__['run_captured'] = lambda argv: (status, stdout, 'ruff failed')
        assert rule(root, run_ruff=True), (status, stdout)
"#,
    );
}

#[test]
fn given_simd_policy_mutations_when_checked_then_each_is_rejected() {
    if !tool_available(
        "python3",
        "given_simd_policy_mutations_when_checked_then_each_is_rejected",
    ) {
        return;
    }
    check_python(
        r#"
import pathlib, tempfile
policy, module = checker['UNSAFE_POLICY'], checker['SIMD_MODULE']
check = checker['unsafe_policy']
with tempfile.TemporaryDirectory() as temporary:
    root = pathlib.Path(temporary)
    (root / 'src').mkdir()
    lib = root / 'src/lib.rs'
    good = policy + '\n' + module
    lib.write_text(good, encoding='utf-8')
    assert not check(root)
    for bad in [
        good.replace(policy, '#![deny(unsafe_code)]'),
        good.replace(module, module.split('\n', 1)[1]),
        good.replace(policy, policy.split('\n', 1)[0]),
    ]:
        lib.write_text(bad, encoding='utf-8')
        assert check(root), bad
    lib.write_text(good, encoding='utf-8')
    (root / 'src/other.rs').write_text(
        '#' + '[expect(unsafe_code, reason = "invalid")]\nmod other;',
        encoding='utf-8')
    assert check(root)
"#,
    );
}
