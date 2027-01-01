//! The review gate scope: `tools/gate_scope.py --self-test` checks its language rules against
//! `tools/gate.sh`, including tests-only and documentation-only changes. The crate package has no
//! `tools/` folder, so the test passes with a message when the script or `python3` is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope: tools/gate_scope.py is not in this package; test skipped");
        return;
    }
    let python_starts = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !python_starts {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("gate_scope: python3 is not installed; test skipped");
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("run python3 tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // Given no review base, the selector must ask the caller for the unchanged whole gate.
    let merge = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "target/unused-gate-scope.sh"])
        .env_remove("SKYBUILD_REVIEW_BASE")
        .current_dir(root)
        .output()
        .expect("run gate scope without a review base");
    assert_eq!(merge.status.code(), Some(3));
}
