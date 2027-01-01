//! Given the language APIs, their final constructor and version gaps must be closed.
use std::path::Path;
use std::process::Command;

#[test]
fn last_language_functions_are_covered() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        println!("language coverage check requires the repository tools; skipped");
        return;
    }
    for (language, names) in [
        ("ada", &["phases_new"][..]),
        ("cobol", &["phases_new", "version"][..]),
        ("excel", &["phases_new"][..]),
        ("excel-xll", &["phases_new", "version"][..]),
        ("perl", &["phases_new"][..]),
    ] {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let gaps = if path.is_file() {
            std::fs::read_to_string(path).unwrap()
        } else {
            String::new()
        };
        for name in names {
            assert!(
                !gaps.lines().any(|line| line == *name),
                "{language}: {name}"
            );
        }
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
