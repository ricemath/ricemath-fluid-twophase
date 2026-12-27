//! Linux: the shared library has the SONAME libricemath_fluid_twophase_capi.so, and a program
//! linked with its full path keeps only that short name in its NEEDED list.
#![cfg(target_os = "linux")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const SHORT: &str = "libricemath_fluid_twophase_capi.so";

/// The test binary is target/<profile>/deps/<name>-<hash>; the cdylib is in target/<profile>.
fn built_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    let profile_dir = exe
        .parent()
        .and_then(Path::parent)
        .expect("profile directory");
    let lib = profile_dir.join(SHORT);
    assert!(lib.is_file(), "built shared library at {}", lib.display());
    lib
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf -d");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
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
