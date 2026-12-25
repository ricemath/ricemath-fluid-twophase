//! Release contract of the optional uncertain header: archive content, export coverage, the
//! plain-first page and its working C example.
//! Scenarios: Optional header in release, Complete exported symbols, Plain first documentation.

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).expect(path)
}

#[cfg(test)]
fn library() -> PathBuf {
    let exe = std::env::current_exe().expect("test exe");
    let name = "libricemath_fluid_twophase_capi.a";
    exe.ancestors()
        .find_map(|d| {
            if d.join(name).exists() {
                return Some(d.join(name));
            }
            let build = d.join("build").join("ricemath-fluid-twophase-capi");
            std::fs::read_dir(build).ok()?.flatten().find_map(|e| {
                let out = e.path().join("out").join(name);
                out.exists().then_some(out)
            })
        })
        .expect("static library near the test executable")
}

#[test]
fn archive_copies_both_headers_and_builds_both_samples() {
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("LIB_HEADER: ricemath_fluidtwophase.h\n"));
    assert!(wf.contains("LIB_HEADER_UNCERTAIN: ricemath_fluid_twophase_uncertain.h\n"));
    assert!(wf.contains(
        "cp capi/include/\"$LIB_HEADER\" capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""
    ));
    assert!(wf.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(wf.contains("capi/tests/smoke.c"));
    assert!(wf.contains("capi/examples/uncertain.c"));
    assert!(
        root()
            .join("capi/include/ricemath_fluidtwophase.h")
            .exists()
    );
    assert!(
        root()
            .join("capi/include/ricemath_fluid_twophase_uncertain.h")
            .exists()
    );
}

/// Names that a header declares: an identifier before "(" on a declaration line.
fn declared(header: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in header.lines() {
        let starts = line.starts_with("int32_t ")
            || line.starts_with("const char *")
            || line.starts_with("void ")
            || line.starts_with("uint32_t ");
        if !starts || !line.ends_with(");") {
            continue;
        }
        if let Some(head) = line.split('(').next() {
            let name = head.rsplit([' ', '*']).next().unwrap_or("");
            if name.starts_with("rm_fluid") {
                names.push(name.to_string());
            }
        }
    }
    names
}

#[test]
fn every_declared_symbol_is_in_the_library_and_no_export_is_lost() {
    let lib = std::fs::read(library()).expect("library");
    let has = |name: &str| {
        let needle = name.as_bytes();
        lib.windows(needle.len() + 1)
            .any(|w| &w[..needle.len()] == needle && w[needle.len()] == 0)
    };
    let plain = declared(&read("capi/include/ricemath_fluidtwophase.h"));
    let unc_text = read("capi/include/ricemath_fluid_twophase_uncertain.h");
    let unc = declared(&unc_text);
    assert!(plain.len() >= 100, "plain declarations: {}", plain.len());
    for name in plain.iter().chain(unc.iter()) {
        assert!(has(name), "not exported: {name}");
    }
    for suffix in ["_u", "_f32_u", "_propagate", "_propagate_f32"] {
        assert!(unc.iter().any(|n| n.ends_with(suffix)), "no {suffix}");
    }
    assert!(unc.iter().any(|n| n == "rm_fluidtwophase_note_text"));
    // Each `_propagate` has both measured forms, as the scope page lists the in-scope functions.
    let scope = read("docs/uncertainty-scope.md");
    assert!(scope.contains("uncertain"));
    let n = unc.iter().filter(|n| n.ends_with("_propagate")).count();
    assert_eq!(unc.iter().filter(|n| n.ends_with("_f32_u")).count(), n);
    assert_eq!(
        unc.iter()
            .filter(|n| n.ends_with("_u") && !n.ends_with("_f32_u"))
            .count(),
        n
    );
}

#[cfg(test)]
fn page_section() -> String {
    let text = read("docs/c-api.md");
    let (_, tail) = text
        .split_once("\n## Numbers with an uncertainty\n")
        .expect("section");
    tail.to_string()
}

#[test]
fn page_keeps_plain_first_and_shows_side_by_side_calls() {
    let text = read("docs/c-api.md");
    let plain_at = text.find("\n## Functions").expect("plain functions");
    let section_at = text
        .find("\n## Numbers with an uncertainty\n")
        .expect("section");
    assert!(plain_at < section_at);
    assert_eq!(
        text.matches("\n## Numbers with an uncertainty\n").count(),
        1
    );
    let sec = page_section();
    assert!(sec.contains("rm_fluidtwophase_zivi_void_fraction(0.1"));
    assert!(sec.contains("rm_fluid_twophase_zivi_void_fraction_u("));
    for word in ["note", "near_limit", "unavailable", "status"] {
        assert!(sec.contains(word), "{word}");
    }
    let linked = sec
        .find("rm_fluidtwophase_zivi_void_fraction_propagate")
        .expect("linked");
    let measured = sec
        .rfind("rm_fluid_twophase_zivi_void_fraction_u(")
        .expect("measured");
    assert!(measured < linked, "linked-input form comes last");
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn example_runs_and_matches_the_page() {
    if !tool_present("cc", "--version") {
        return;
    }
    let dir = library().parent().expect("dir").to_path_buf();
    let exe = dir.join("uncertain_example_test");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/examples/uncertain.c"))
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe).output().expect("example");
    assert!(run.status.success());
    let got = String::from_utf8_lossy(&run.stdout).to_string();
    let sec = page_section();
    let (_, after) = sec
        .split_once("<!-- expected output of capi/examples/uncertain.c -->\n```text\n")
        .expect("expected block");
    let want = after.split("```").next().expect("block");
    assert_eq!(got, want);
    // The example reads note on status zero.
    assert!(got.contains("near the limit: status=0"));
    assert!(got.contains("note kind=1"));
}
