//! Linux: the shared library has the SONAME libricemath_fluid_twophase_capi.so, and a program
//! linked with its full path keeps only that short name in its NEEDED list.
#![cfg(target_os = "linux")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const SHORT: &str = "libricemath_fluid_twophase_capi.so";

/// `cargo test` does not build the cdylib, so build it here in the same target folder.
/// The cdylib sits in the profile folder (target/<profile>); the test binary is below it.
fn built_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            env!("CARGO_PKG_NAME"),
            "--lib",
        ])
        .status()
        .expect("run cargo build of the shared library");
    assert!(status.success(), "cargo build --lib of the C library");
    let exe = std::env::current_exe().expect("test binary path");
    exe.ancestors()
        .map(|dir| dir.join(SHORT))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("built shared library {SHORT} above {}", exe.display()))
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf -d");
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8(out.stdout).expect("utf-8 readelf output")
}

/// The names inside `[...]` on each line that has the given tag, such as `(NEEDED)`.
fn tagged_names(text: &str, tag: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| {
            let after = line.split_once('[')?.1;
            Some(after.split_once(']')?.0.to_owned())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let text = readelf_dynamic(&built_library());
    assert_eq!(
        tagged_names(&text, "(SONAME)"),
        vec![SHORT.to_owned()],
        "SONAME of the shared library"
    );
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    let lib = built_library();
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    fs::create_dir_all(&work).expect("create temp folder");
    let prog = work.join("prog");

    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(crate_dir.join("include"))
        .arg(crate_dir.join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .expect("run cc");
    assert!(status.success(), "cc linked with the full path");

    let needed = tagged_names(&readelf_dynamic(&prog), "(NEEDED)");
    let _ = fs::remove_dir_all(&work);
    assert!(
        needed.iter().any(|name| name == SHORT),
        "NEEDED has {SHORT}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
