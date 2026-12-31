//! The review gate scope: `tools/gate_scope.py --self-test` checks its language rules against
//! `tools/gate.sh`. The crate package has no `tools/` folder, so the test passes with a message
//! when the script or `python3` is not there.

use std::path::Path;
use std::process::Command;

mod tool_present;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope: tools/gate_scope.py is not in this package; test skipped");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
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
}
