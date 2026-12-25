//! Builds the C99 and C++ measured tests against the static library and runs them.
//! Scenarios: Shared measured ABI, Complete measured surface, Measured reference replay,
//! Measured output notes, Measured errors preserve memory, Four concurrent callers,
//! Plain caller compatibility.

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[cfg(test)]
fn library_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("test exe");
    let lib_name = "libricemath_fluid_twophase_capi.a";
    let find = |d: &Path| -> Option<PathBuf> {
        if d.join(lib_name).exists() {
            return Some(d.to_path_buf());
        }
        let build = d.join("build").join("ricemath-fluid-twophase-capi");
        std::fs::read_dir(build).ok()?.flatten().find_map(|e| {
            let out = e.path().join("out");
            out.join(lib_name).exists().then_some(out)
        })
    };
    exe.ancestors()
        .find_map(find)
        .expect("static library near the test executable")
}

fn capi() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(all(test, unix))]
fn run_cc(compiler: &str, std: &str, extra: &[&str], src: &str, out: &Path, link: bool) {
    let dir = library_dir();
    let mut cmd = Command::new(compiler);
    cmd.args([std, "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(capi().join("include"))
        .arg("-I")
        .arg(capi().join("tests"))
        .args(extra)
        .arg(capi().join("tests").join(src));
    if link {
        cmd.arg(dir.join("libricemath_fluid_twophase_capi.a"))
            .args(["-ldl", "-lpthread", "-lm"]);
    }
    let build = cmd.arg("-o").arg(out).output();
    let ok = build.as_ref().is_ok_and(|b| b.status.success());
    let stderr = build
        .map(|b| String::from_utf8_lossy(&b.stderr).to_string())
        .unwrap_or_default();
    assert!(ok, "{stderr}");
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_scenarios_pass() {
    if !tool_present("cc", "--version") {
        return;
    }
    let out = library_dir().join("measured_c_test");
    run_cc("cc", "-std=c99", &["-pedantic"], "measured.c", &out, true);
    let root = capi().parent().expect("workspace root").to_path_buf();
    let run = Command::new(&out)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("test runs");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn headers_coexist_in_c99_and_cpp_in_both_orders() {
    let cc_ok = tool_present("cc", "--version");
    let cxx_ok = tool_present("c++", "--version");
    if !(cc_ok && cxx_ok) {
        return;
    }
    for (compiler, std) in [("cc", "-std=c99"), ("c++", "-std=c++11")] {
        for flags in [&[][..], &["-DORDER_OTHER_FIRST"][..]] {
            let out = library_dir().join("coexist_test");
            let src = "coexist.c";
            let mut extra = flags.to_vec();
            if compiler == "c++" {
                extra.extend(["-x", "c++"]);
            }
            run_cc(compiler, std, &extra, src, &out, false);
            assert!(Command::new(&out).status().expect("runs").success());
        }
    }
}

#[test]
fn every_in_scope_function_has_both_measured_exports() {
    let inc = capi().join("include");
    let plain = std::fs::read_to_string(inc.join("ricemath_fluidtwophase.h")).expect("plain");
    let unc = std::fs::read_to_string(inc.join("ricemath_fluid_twophase_uncertain.h")).expect("u");
    assert!(
        !plain.contains("rm_measured") && !plain.contains("_u("),
        "plain header is plain"
    );
    let mut count = 0;
    for line in unc.lines().filter(|l| l.contains("_propagate(")) {
        let name = line
            .split("rm_fluidtwophase_")
            .nth(1)
            .and_then(|s| s.split("_propagate(").next())
            .expect("name");
        for suffix in ["_u(", "_f32_u("] {
            let sym = format!("int32_t rm_fluid_twophase_{name}{suffix}");
            let found = unc.lines().find(|l| l.starts_with(&sym)).expect(&sym);
            assert!(found.contains("rm_measured"), "{found}");
            assert!(
                found.ends_with("rm_fluidtwophase_error_detail *detail);"),
                "{found}"
            );
        }
        count += 1;
    }
    assert!(count >= 50, "{count}");
}
