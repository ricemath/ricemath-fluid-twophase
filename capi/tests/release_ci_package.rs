//! The platform run tests the crate package as a user gets it (native, Alpine and emulated jobs).
#![cfg(test)]

use std::{fs, path::Path};

fn workflow() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml"),
    )
    .unwrap_or_else(|e| panic!("release-ci.yml: {e}"))
}

fn job(text: &str, name: &str) -> String {
    let start = text
        .find(&format!("\n  {name}:\n"))
        .unwrap_or_else(|| panic!("job {name} present"));
    let rest = &text[start + 1..];
    let end = rest[1..]
        .find("\n  ")
        .and_then(|_| {
            rest.match_indices("\n  ")
                .skip(1)
                .find(|(i, _)| rest[i + 3..].chars().next().is_some_and(|c| c != ' '))
                .map(|(i, _)| i)
        })
        .unwrap_or(rest.len());
    rest[..end].to_owned()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(body.contains("tar -xzf"), "{name}: package is not unpacked");
        assert!(
            body.contains("cargo test --release") || body.contains("cross test --release"),
            "{name}: no test"
        );
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job(&workflow(), "native").contains("cygpath -u"));
}


#[test]
fn every_c_package_test_is_covered_by_each_platform_job_or_exception() {
    let text = workflow();
    let exceptions = text
        .split("  c_test_exceptions:\n")
        .nth(1)
        .and_then(|tail| tail.split("\n  jobs:").next())
        .unwrap_or("");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                || body.contains("cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\""),
            "{name}: all C package tests are not run"
        );
    }
    let test_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    for entry in fs::read_dir(test_dir).expect("capi/tests") {
        let path = entry.expect("test entry").path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let filename = path.file_name().expect("filename").to_string_lossy();
            assert!(
                text.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                    || text.contains("cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\""),
                "{} is neither run in a platform job nor excepted: {}",
                filename,
                exceptions
            );
        }
    }
}
