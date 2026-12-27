//! Repository test: NOTICE and its copies in the packages. It reads files outside the package, so
//! Cargo.toml leaves it out and tools/gate.sh runs it from the repository.

fn read(root: &std::path::Path, path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(root.join(path))
}

// Given the NOTICE file, when its first part is read, then libm is named MIT only, and the
// last section holds the licence texts of the compiled crates.
#[test]
fn notice_names_libm_as_mit_and_has_the_texts() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let notice = read(root, "NOTICE")?;
    let mark = "==== Licence texts of the code that compiled packages contain ====";
    let (head, texts) = notice
        .split_once(mark)
        .expect("NOTICE has the section mark");
    let libm = head
        .lines()
        .find(|l| l.starts_with("5. libm"))
        .expect("libm line");
    assert!(
        libm.contains("MIT") && !libm.contains("Apache"),
        "libm line: {libm}"
    );
    assert!(texts.contains("---- libm "), "libm text section missing");
    Ok(())
}

// Given the package files, when their licence lists are read, then each one names NOTICE with
// LICENSE-MIT and LICENSE-APACHE, and the copies made by the build scripts are ignored by git.
#[test]
fn packages_carry_notice_with_the_licences() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pyproject = read(root, "python/pyproject.toml")?;
    assert!(pyproject.contains(r#"license-files = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]"#));
    let npm = read(root, "wasm/build-npm.sh")?;
    assert!(npm.contains("NOTICE"), "wasm/build-npm.sh must copy NOTICE");
    let package = read(root, "wasm/js/package.json")?;
    assert!(
        package.contains(r#""NOTICE""#),
        "npm package must list NOTICE"
    );
    let c = read(root, ".github/workflows/c-release.yml")?;
    assert!(c.contains("NOTICE"), "C archive must carry NOTICE");
    let wheels = read(root, ".github/workflows/wheels.yml")?;
    assert!(wheels.contains("NOTICE"), "wheel workflow must copy NOTICE");
    let ignore = read(root, ".gitignore")?;
    for copy in [
        "/python/LICENSE-MIT",
        "/python/LICENSE-APACHE",
        "/python/NOTICE",
    ] {
        assert!(
            ignore.lines().any(|l| l == copy),
            "{copy} must be ignored by git"
        );
    }
    Ok(())
}
