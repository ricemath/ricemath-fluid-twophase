#![cfg(unix)]

//! Tests of `tools/lint.sh` in a temporary git repository with a false linter on its own small PATH.
//! The unpacked crate file has no `tools/` folder: then the tests print a message and pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Root of the repository, or `None` when `tools/` is not there (unpacked crate file).
fn script_source() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("tools/ is not here (unpacked crate file): test skipped");
        return None;
    }
    let script = root.join("tools/lint.sh");
    assert!(script.is_file(), "tools/lint.sh is missing");
    Some(script)
}

fn find_in_path(name: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("PATH is set");
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| panic!("system tool {name} not found"))
}

struct Sandbox {
    dir: PathBuf,
    bin: PathBuf,
}

impl Sandbox {
    fn new(tag: &str, script: &Path) -> Self {
        let dir = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let repo = dir.join("repo");
        let bin = dir.join("bin");
        fs::create_dir_all(repo.join("tools")).unwrap();
        fs::create_dir_all(repo.join("capi")).unwrap();
        fs::create_dir_all(repo.join("cobol")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(dir.join("home")).unwrap();
        fs::copy(script, repo.join("tools/lint.sh")).unwrap();
        fs::write(repo.join("capi/a.c"), "int a;\n").unwrap();
        fs::write(repo.join("cobol/a.cbl"), "x\n").unwrap();
        for tool in [
            "git", "python3", "sh", "dirname", "mktemp", "grep", "sort", "cut", "rm", "touch",
            "cat", "sed", "tee",
        ] {
            // Launch at the original path so scripts can find their adjacent support files.
            let original = find_in_path(tool)
                .display()
                .to_string()
                .replace('\'', "'\\''");
            let path = bin.join(tool);
            fs::write(&path, format!("#!/bin/sh\nexec '{original}' \"$@\"\n")).unwrap();
            let mut perm = fs::metadata(&path).unwrap().permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut perm, 0o755);
            fs::set_permissions(&path, perm).unwrap();
        }
        // The false linters fail when the file named by FAKE_FAIL exists.
        for tool in ["cc", "c++", "cobc"] {
            let path = bin.join(tool);
            fs::write(&path, "#!/bin/sh\ntest ! -e \"$FAKE_FAIL\"\n").unwrap();
            let mut perm = fs::metadata(&path).unwrap().permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut perm, 0o755);
            fs::set_permissions(&path, perm).unwrap();
        }
        let sandbox = Self { dir, bin };
        sandbox.git(&["init", "-q"]);
        sandbox.git(&["add", "-A"]);
        sandbox.git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-qm",
            "base",
        ]);
        sandbox.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        sandbox
    }

    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new(find_in_path("git"))
            .args(args)
            .current_dir(self.repo())
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(find_in_path("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(self.repo())
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", self.dir.join("home"))
            .env("FAKE_FAIL", self.dir.join("fail"))
            .output()
            .unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some(script) = script_source() else {
        return;
    };
    let sb = Sandbox::new("clean", &script);
    let out = sb.run(&[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("is done"), "{}", text(&out));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(script) = script_source() else {
        return;
    };
    let sb = Sandbox::new("new", &script);
    fs::write(sb.repo().join("cobol/b.cbl"), "y\n").unwrap();
    let out = sb.run(&[]);
    let all = text(&out);
    assert!(out.status.success(), "{all}");
    assert!(all.contains("lint: cobol is done"), "{all}");
    assert!(!all.contains("capi"), "{all}");
}

#[test]
fn finding_exits_1_and_names_language() {
    let Some(script) = script_source() else {
        return;
    };
    let sb = Sandbox::new("finding", &script);
    fs::write(sb.repo().join("capi/b.c"), "int b;\n").unwrap();
    fs::write(sb.dir.join("fail"), "").unwrap();
    let out = sb.run(&[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: capi has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn missing_tool_fails() {
    let Some(script) = script_source() else {
        return;
    };
    let sb = Sandbox::new("missing", &script);
    fs::remove_file(sb.bin.join("cobc")).unwrap();
    let out = sb.run(&["cobol"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("MISSING TOOL: cobc"), "{}", text(&out));
}
