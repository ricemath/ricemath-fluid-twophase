//! Given/When/Then regression test: the Alpine container in release-ci.yml receives every
//! LIB_ variable that its script uses, through `docker run -e`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The workflow is in the repository only. The unpacked crate has no `.github` folder, so the
/// test returns early there (the repository run of this test still checks the workflow).
fn workflow_text() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release-ci.yml");
    if !path.exists() {
        return None;
    }
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

/// The text of the "Test in Alpine" step: from its name line to the next job or step header.
fn alpine_step(text: &str) -> &str {
    let start = text
        .find("- name: Test in Alpine")
        .expect("the workflow has a step named Test in Alpine");
    let rest = &text[start..];
    let end = rest[1..]
        .find("\n  emulated:")
        .or_else(|| rest[1..].find("\n      - name:"))
        .map(|i| i + 1)
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Names given with `-e` on the `docker run` line(s), before the `sh -eu -c` script starts.
fn container_env_names(step: &str) -> BTreeSet<String> {
    let docker = step
        .find("docker run")
        .expect("the Alpine step runs docker run");
    let header_end = step
        .find("sh -eu -c")
        .expect("the Alpine step runs sh -eu -c");
    let header = &step[docker..header_end];
    let mut names = BTreeSet::new();
    let mut words = header.split_whitespace().peekable();
    while let Some(word) = words.next() {
        if word == "-e" {
            if let Some(name) = words.peek() {
                names.insert(name.trim_matches(|c| c == '\\' || c == '"').to_string());
            }
        } else if let Some(name) = word.strip_prefix("-e") {
            if !name.is_empty() {
                names.insert(name.to_string());
            }
        }
    }
    names
}

/// The container script: the quoted text after `sh -eu -c '` up to the closing quote.
fn container_script(step: &str) -> &str {
    let start = step
        .find("sh -eu -c '")
        .expect("the Alpine step has a quoted script")
        + "sh -eu -c '".len();
    let end = step[start..]
        .find("\n            '\n")
        .expect("the script ends with a quote line");
    &step[start..start + end]
}

/// Every LIB_ variable name the script reads, as `$LIB_X` or `${LIB_X}`.
fn lib_variables_used(script: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let bytes = script.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'{' {
                j += 1;
            }
            if script[j..].starts_with("LIB_") {
                let mut k = j;
                while k < bytes.len()
                    && (bytes[k].is_ascii_uppercase()
                        || bytes[k].is_ascii_digit()
                        || bytes[k] == b'_')
                {
                    k += 1;
                }
                names.insert(script[j..k].to_string());
                i = k;
                continue;
            }
        }
        i += 1;
    }
    names
}

#[test]
fn given_alpine_script_uses_lib_variables_when_checked_then_each_is_passed_with_e() {
    let Some(text) = workflow_text() else {
        return;
    };
    let step = alpine_step(&text);
    let used = lib_variables_used(container_script(step));
    let given = container_env_names(step);
    assert!(
        !used.is_empty(),
        "the Alpine script should use at least one LIB_ variable"
    );
    let missing: Vec<&String> = used.iter().filter(|name| !given.contains(*name)).collect();
    assert!(
        missing.is_empty(),
        "the Alpine container script uses these LIB_ variables without docker run -e: {missing:?}"
    );
}

#[test]
fn given_lib_crate_used_in_alpine_script_when_checked_then_docker_run_passes_it() {
    let Some(text) = workflow_text() else {
        return;
    };
    let step = alpine_step(&text);
    assert!(
        container_env_names(step).contains("LIB_CRATE"),
        "docker run must pass -e LIB_CRATE, the script runs cargo test --exclude \"$LIB_CRATE\""
    );
}
