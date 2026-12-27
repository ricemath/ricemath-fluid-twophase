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
    assert!(
        wheels.contains("bash tools/python/stage_licences.sh"),
        "wheel workflow must stage NOTICE and licence files"
    );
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

// Given the wheel workflow, when its build steps and wheel jobs are checked, then every build
// stages the files first and every wheel job checks its output before upload.
#[test]
fn wheel_workflow_requires_staging_and_archive_checks() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let workflow = read(root, ".github/workflows/wheels.yml")?;
    assert_wheel_workflow_contract(&workflow);

    let changed = workflow.replacen("bash tools/python/stage_licences.sh", "true", 1);
    assert!(
        std::panic::catch_unwind(|| assert_wheel_workflow_contract(&changed)).is_err(),
        "a changed workflow without the staging call must be refused"
    );
    Ok(())
}

fn assert_wheel_workflow_contract(workflow: &str) {
    let lines: Vec<&str> = workflow.lines().collect();
    let build_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| line.contains("maturin build").then_some(index))
        .collect();
    assert_eq!(
        build_lines.len(),
        3,
        "expected Linux, matrix, and free-threaded builds"
    );
    for index in build_lines {
        let start = lines[..index]
            .iter()
            .rposition(|line| {
                line.trim_start().starts_with("- name:") || line.trim_start().starts_with("- uses:")
            })
            .unwrap_or(0);
        let end = lines[index..]
            .iter()
            .position(|line| {
                line.trim_start().starts_with("- name:") || line.trim_start().starts_with("- uses:")
            })
            .map_or(lines.len(), |offset| index + offset);
        let step = lines[start..end].join("\n");
        assert!(
            step.contains("bash tools/python/stage_licences.sh"),
            "maturin build at line {} must stage licences in the same step",
            index + 1
        );
        assert!(
            step.contains("tools/python/check_wheel_licences.py wheelhouse"),
            "maturin build at line {} must check its wheel",
            index + 1
        );
    }
    assert_eq!(
        workflow
            .matches("tools/python/check_wheel_licences.py wheelhouse")
            .count(),
        3
    );
    let wheel_jobs = workflow
        .split("\n  sdist:")
        .next()
        .expect("wheel job section");
    for position in [
        wheel_jobs
            .find("Build and test the wheel in the image")
            .expect("Linux build"),
        wheel_jobs
            .find("name: Build the wheel")
            .expect("matrix build"),
    ] {
        let next_upload = wheel_jobs[position..]
            .find("actions/upload-artifact")
            .expect("wheel upload");
        let next_check = wheel_jobs[position..]
            .find("tools/python/check_wheel_licences.py wheelhouse")
            .expect("wheel check");
        assert!(
            next_check < next_upload,
            "wheel licence check must precede upload"
        );
    }
    let freethreaded = workflow
        .split("\n  freethreaded:")
        .nth(1)
        .expect("free-threaded job")
        .split("\n  publish:")
        .next()
        .expect("free-threaded job end");
    assert!(freethreaded.contains("tools/python/check_wheel_licences.py wheelhouse"));
    assert!(
        freethreaded.find("tools/python/check_wheel_licences.py wheelhouse")
            < freethreaded.find("actions/upload-artifact")
    );
}
