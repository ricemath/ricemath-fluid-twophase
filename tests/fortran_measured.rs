//! Fortran measured generic interfaces: the Fortran test programs run over the C `_propagate` exports.
//!
//! Given the Fortran package, when `fortran/run_tests.sh` runs, then the plain tests, the replay and the
//! measured test (every row of `tests/data/uncertain_reference.tsv`, edge cases, seams, unavailable
//! outputs) pass, and the README example matches its expected output.

use std::path::Path;
use std::process::Command;

fn tool_exists(name: &str) -> bool {
    Command::new(name).arg("--version").output().is_ok()
}

#[test]
fn fortran_package_checks_pass() {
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

#[test]
fn generated_fortran_files_are_current() {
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
