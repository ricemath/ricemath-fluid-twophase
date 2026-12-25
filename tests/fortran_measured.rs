//! Fortran measured generic interfaces: the Fortran test programs run over the C `_propagate` exports.
//!
//! Given the Fortran package, when `fortran/run_tests.sh` runs, then the plain tests, the replay and the
//! measured test (every row of `tests/data/uncertain_reference.tsv`, edge cases, seams, unavailable
//! outputs) pass, and the README example matches its expected output.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn tool_exists(name: &str) -> bool {
    Command::new(name).arg("--version").output().is_ok()
}

#[cfg(unix)]
#[test]
fn fortran_package_checks_pass() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given gfortran and fpm, when the Fortran tests run through the C library, then they pass.
    if !(tool_exists("gfortran") && tool_exists("fpm")) {
        eprintln!("gfortran or fpm is missing: the gate requires both");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("bash")
        .arg("fortran/run_tests.sh")
        .current_dir(root)
        .output()
        .expect("run fortran/run_tests.sh");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("measured: all checks passed"), "{text}");
}

#[cfg(unix)]
#[test]
fn generated_fortran_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the generator, when it runs, then the committed files do not change.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = [
        "fortran/src/ricemath_fluid_twophase_measured.f90",
        "fortran/test/measured_dispatch.f90",
    ];
    let before: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(root.join(f)).unwrap())
        .collect();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_fortran_measured.py"])
        .current_dir(root)
        .output()
        .expect("run the generator");
    assert!(status.status.success());
    for (f, old) in files.iter().zip(before) {
        let new = std::fs::read_to_string(root.join(f)).unwrap();
        assert_eq!(new, old, "{f} is not current");
    }
}

#[test]
fn readme_shows_plain_calls_first_then_the_measured_section() {
    // Given the Fortran README, when read, then plain examples come before the uncertainty section,
    // which shows the note text and says that plain calls do not change.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("fortran/README.md")).unwrap();
    let plain = text.find("## Example").unwrap();
    let section = text.find("## Numbers with an uncertainty").unwrap();
    let release = text.find("## Release notes").unwrap();
    assert!(plain < section && section < release);
    assert!(!text[..section].to_lowercase().contains("uncertain"));
    let body = &text[section..release];
    assert!(body.contains("Plain calls do not change."));
    assert!(body.contains("rm_note_text"));
    assert!(body.contains("_propagate"));
}
