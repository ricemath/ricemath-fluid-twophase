//! Builds `capi/tests/propagate.c` with the C99 flags of the gate against the static library and runs it.

use std::path::PathBuf;
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_propagate_scenarios_pass() {
    if !tool_present("cc", "--version") {
        return;
    }
    let capi = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = capi.parent().expect("workspace root").to_path_buf();
    let exe = std::env::current_exe().expect("test exe");
    let lib_name = "libricemath_fluid_twophase_capi.a";
    let find = |d: &std::path::Path| -> Option<PathBuf> {
        if d.join(lib_name).exists() {
            return Some(d.to_path_buf());
        }
        let build = d.join("build").join("ricemath-fluid-twophase-capi");
        std::fs::read_dir(build).ok()?.flatten().find_map(|e| {
            let out = e.path().join("out");
            out.join(lib_name).exists().then_some(out)
        })
    };
    let profile_dir = exe
        .ancestors()
        .find_map(find)
        .expect("static library near the test executable");
    let lib = profile_dir.join(lib_name);
    let out = profile_dir.join("propagate_c_test");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(capi.join("include"))
        .arg("-I")
        .arg(capi.join("tests"))
        .arg(capi.join("tests/propagate.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&out)
        .output()
        .expect("cc runs");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&out)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .arg(capi.join("include/ricemath_fluidtwophase.h"))
        .output()
        .expect("test runs");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
}
