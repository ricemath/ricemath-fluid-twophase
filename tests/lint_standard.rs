//! Given/When/Then regression tests for lint standard v1 enforcement.

use std::path::Path;
use std::process::Command;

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
    if !can_start("python3") {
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
    if !can_start("python3") {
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
    if !can_start("python3") {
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
    if !can_start("python3") {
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
    if !can_start("python3") {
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

#[test]
fn given_missing_program_when_repo_tests_then_missing_tool_fails() {
    const PROGRAM: &str = "ricemath-missing-prerequisite-test";
    if std::env::var_os("RICEMATH_TOOL_PROBE").is_some() {
        assert!(!can_start(PROGRAM));
        return;
    }
    for required in ["0", "1"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "given_missing_program_when_repo_tests_then_missing_tool_fails",
                "--nocapture",
            ])
            .env("RICEMATH_TOOL_PROBE", "1")
            .env("RICEMATH_REPO_TESTS", required)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), required == "0");
        if required == "1" {
            let text = String::from_utf8_lossy(&output.stdout).into_owned()
                + &String::from_utf8_lossy(&output.stderr);
            assert!(text.contains(&format!("MISSING TOOL: {PROGRAM}")), "{text}");
        }
    }
}
