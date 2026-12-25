//! COBOL -U calls: the COBOL test programs run over the C `_propagate` exports.
//!
//! Given the COBOL package, when `cobol/run_tests.sh` runs, then the -U test (every row of
//! `tests/data/uncertain_reference.tsv`, edge cases, seams, unavailable outputs) passes and the README
//! examples match their expected output.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn tool_exists(name: &str) -> bool {
    Command::new(name).arg("--version").output().is_ok()
}

#[cfg(unix)]
#[test]
fn generated_cobol_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the generator, when it runs, then the committed copybooks do not change.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = ["cobol/copy/RMTWOPHU.cpy", "cobol/copy/RMTWOPHP.cpy"];
    let before: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(root.join(f)).unwrap())
        .collect();
    let out = Command::new("python3")
        .args(["-I", "tools/gen_cobol_measured.py"])
        .current_dir(root)
        .output()
        .expect("run the generator");
    assert!(out.status.success());
    for (f, old) in files.iter().zip(before) {
        let new = std::fs::read_to_string(root.join(f)).unwrap();
        assert_eq!(new, old, "{f} is not current");
    }
}

#[test]
fn every_propagate_function_has_a_u_entry() {
    // Given the C header, when the copybook is read, then every _propagate export has an entry.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_fluid_twophase_uncertain.h"))
            .unwrap();
    let copy = std::fs::read_to_string(root.join("cobol/copy/RMTWOPHP.cpy")).unwrap();
    let mut count = 0;
    for line in header.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_fluidtwophase_") {
            let name = rest.split('(').next().unwrap();
            if name.ends_with("_propagate") {
                count += 1;
                assert!(
                    copy.contains(&format!("\"rm_fluidtwophase_{name}\"")),
                    "{name}"
                );
            }
        }
    }
    assert_eq!(count, 60);
}

#[test]
fn readme_shows_plain_calls_first_then_the_measured_section() {
    // Given the COBOL README, when read, then plain examples come before the uncertainty section,
    // which says that plain calls do not change and shows the note text.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("cobol/README.md")).unwrap();
    let plain = text.find("## Example").unwrap();
    let section = text.find("## Numbers with an uncertainty").unwrap();
    let release = text.find("## Release notes").unwrap();
    assert!(plain < section && section < release);
    assert!(!text[..section].to_lowercase().contains("uncertain"));
    let body = &text[section..release];
    assert!(body.contains("Plain calls do not change."));
    assert!(body.contains("RM-U-NOTE-TEXT"));
    assert!(body.contains("_propagate"));
}

#[test]
fn cobol_package_checks_pass() {
    // Given GnuCOBOL, when the measured test runs through the C library, then it passes.
    if !tool_exists("cobc") {
        eprintln!("cobc is missing: skipped");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target/cobol");
    let lib = work.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-fluid-twophase-capi",
        ])
        .current_dir(root)
        .output()
        .expect("build the C library");
    assert!(build.status.success());
    std::fs::copy(
        root.join("target/release/libricemath_fluid_twophase_capi.a"),
        lib.join("libricemath_fluid_twophase_capi.a"),
    )
    .unwrap();
    let exe = work.join("measured");
    let cc = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I", "cobol/copy", "-o"])
        .arg(&exe)
        .arg("cobol/test/measured.cob")
        .arg(format!("-L{}", lib.display()))
        .args(["-lricemath_fluid_twophase_capi", "-ldl", "-lpthread", "-lm"])
        .current_dir(root)
        .output()
        .expect("run cobc");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe)
        .env(
            "RICEMATH_UNCERTAIN_REFERENCE",
            root.join("tests/data/uncertain_reference.tsv"),
        )
        .output()
        .expect("run the test");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("measured: all checks passed"), "{text}");
}
