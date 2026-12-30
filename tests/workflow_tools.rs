//! Given/When/Then: the workflows install what they call. Skips when `.github` is absent (unpacked crate).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.exists() {
        eprintln!("no .github/workflows folder here; skipped");
        return None;
    }
    let mut out = Vec::new();
    for e in fs::read_dir(&dir).expect("read workflows folder") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "yml") {
            let t = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            out.push((p.file_name().unwrap().to_string_lossy().into_owned(), t));
        }
    }
    Some(out)
}

/// Split into (job name, text) at two-space-indented keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let Some(start) = text.find("\njobs:\n") else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text[start + 6..].lines() {
        let is_job =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let before_ok = s == 0 || !(b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_');
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        if before_ok && e > s + 4 {
            set.insert(text[s..e].to_string());
        }
        i = e.max(s + 4);
    }
    set
}

fn defined_lib_names(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for line in text.lines() {
        let t = line.trim_start();
        if let Some((k, _)) = t.split_once(':') {
            if k.starts_with("LIB_")
                && k.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            {
                set.insert(k.to_string());
            }
        }
    }
    set
}

#[test]
fn every_used_lib_name_is_defined() {
    let Some(ws) = workflows() else { return };
    for (name, text) in ws {
        let defined = defined_lib_names(&text);
        for used in lib_names(&text) {
            assert!(
                defined.contains(&used),
                "{name}: {used} is used but not defined"
            );
        }
    }
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    let Some(ws) = workflows() else { return };
    for (name, text) in ws {
        for (job, body) in jobs(&text) {
            if let Some(first) = body.find("cpanm --") {
                let before = &body[..first];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{name}/{job}: cpanm is not installed first"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{name}/{job}: PERL5LIB not in GITHUB_ENV"
                );
                assert!(
                    before.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                    "{name}/{job}: perl5/bin not in GITHUB_PATH"
                );
            }
            let mut from = 0;
            while let Some(p) = body[from..].find("-m pytest") {
                let at = from + p;
                assert!(
                    body[..at].contains("pip install") && body[..at].contains("pytest"),
                    "{name}/{job}: pytest not installed first"
                );
                from = at + 9;
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    let Some(ws) = workflows() else { return };
    for (name, text) in ws {
        for (job, body) in jobs(&text) {
            let uses_java = body.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with("run: mvn")
                    || t.contains("javac ")
                    || t.contains("java/check-jar.sh")
                    || t.contains(" mvn ")
            });
            if uses_java {
                let first = body
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{name}/{job}: no setup-java step"));
                let use_at = body
                    .find("mvn ")
                    .into_iter()
                    .chain(body.find("check-jar.sh"))
                    .min()
                    .unwrap();
                assert!(
                    first < use_at,
                    "{name}/{job}: setup-java comes after first Java use"
                );
            }
        }
    }
    for (name, text) in workflows().unwrap_or_default() {
        assert!(
            !text.contains("JAVA_HOME_") && !text.contains("runner-jdk"),
            "{name}: searches for a runner JDK"
        );
    }
}
