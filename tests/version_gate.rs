//! The Python package has the version of the crate, and the gate checks it.
use std::fs;

fn version_of(path: &str) -> String {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .find_map(|l| {
            l.strip_prefix("version = \"")
                .and_then(|r| r.strip_suffix('"'))
        })
        .unwrap()
        .to_string()
}

#[test]
fn python_version_equals_crate_version() {
    assert_eq!(
        version_of("python/pyproject.toml"),
        version_of("Cargo.toml")
    );
    assert_eq!(version_of("Cargo.toml"), "0.1.1");
}

#[test]
fn gate_has_the_version_check() {
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    assert!(gate.contains("python/pyproject.toml version equals the root Cargo.toml version"));
    assert!(gate.contains("VERSION_PYPROJECT"));
}

#[test]
fn root_manifest_keeps_publish_false() {
    assert!(
        fs::read_to_string("Cargo.toml")
            .unwrap()
            .contains("publish = false")
    );
}
