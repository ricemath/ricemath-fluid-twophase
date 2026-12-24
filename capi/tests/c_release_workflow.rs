//! Offline contract checks for C release archives and documentation.

use std::{fs, path::Path};

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn read_repo(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

fn pins_are_valid(workflow: &str) -> bool {
    let mut count = 0;
    for line in workflow.lines() {
        if let Some(action) = line.trim().strip_prefix("- uses:") {
            count += 1;
            let Some((_, reference)) = action.trim().split_once('@') else {
                return false;
            };
            let Some(pin) = reference.split_whitespace().next() else {
                return false;
            };
            if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count > 0
}

fn release_is_guarded(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let Some((settings, _)) = release.split_once("    steps:\n") else {
        return false;
    };
    let guards: Vec<_> = settings
        .lines()
        .filter(|line| line.trim().starts_with("if:"))
        .collect();
    guards == [RELEASE_GUARD]
        && settings.contains("    needs: build\n")
        && settings.contains("      contents: write\n")
        && !build.contains("gh release")
        && !release
            .lines()
            .any(|line| line.starts_with("  ") && !line.starts_with("    "))
}

#[test]
fn workflow_builds_five_targets_and_publishes_only_tag_pushes()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(pins_are_valid(&workflow));
    assert!(release_is_guarded(&workflow));
    for target in TARGETS {
        assert!(workflow.contains(target), "missing target {target}");
    }
    for required in [
        "--locked --release --target",
        "ricemath_fluidtwophase.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum -c SHA256SUMS.txt",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn workflow_check_rejects_manual_release_and_unpinned_actions()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(release_is_guarded(&workflow));
    assert!(!release_is_guarded(
        &workflow.replace(RELEASE_GUARD, "    if: always()")
    ));
    assert!(!release_is_guarded(
        &workflow.replace("github.event_name == 'push' && ", "")
    ));
    assert!(!release_is_guarded(&workflow.replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'"
    )));
    assert!(!release_is_guarded(&workflow.replace(RELEASE_GUARD, "")));
    assert!(pins_are_valid(&workflow));
    assert!(!pins_are_valid(
        &workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")
    ));
    assert!(!pins_are_valid(
        &workflow.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "")
    ));
    Ok(())
}

#[test]
fn prebuilt_documentation_names_archives_targets_and_verification()
-> Result<(), Box<dyn core::error::Error>> {
    let docs = read_repo("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-twophase/releases",
        "ricemath-fluid-twophase-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(docs.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn workflow_has_ten_entries_level_flags_and_count() -> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let (build, release) = workflow
        .split_once("\n  release:\n")
        .ok_or("no release job")?;
    assert_eq!(build.matches("          - target: ").count(), 10);
    assert_eq!(build.matches("            level: baseline\n").count(), 6);
    assert_eq!(build.matches("            level: x86-64-v3\n").count(), 2);
    assert_eq!(build.matches("            level: x86-64-v4\n").count(), 2);
    assert!(build.contains("            os: windows-11-arm\n"));
    assert!(build.contains("-C target-cpu=${LEVEL} -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("VC.Tools.ARM64"));
    assert!(build.contains("built and not run"));
    assert!(release.contains("-eq 10"));
    assert!(!release.contains("-eq 5"));
    let docs = read_repo("docs/c-api.md")?;
    let normal = docs
        .find("-x86_64-unknown-linux-gnu` (normal")
        .ok_or("no normal row")?;
    let level = docs.find("x86-64-v3` | `.tar.gz`").ok_or("no level row")?;
    assert!(normal < level);
    Ok(())
}
