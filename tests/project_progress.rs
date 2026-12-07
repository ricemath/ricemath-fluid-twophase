//! Checks the factory-progress block in README.md (feature: `project_progress`,
//! "README refresh uses ordinary project tasks"): given README.md, when the block
//! is refreshed, then exactly one marker pair wraps the supplied block.
use std::fs;

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

#[test]
fn readme_has_one_progress_block_between_markers() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    assert_eq!(text.matches(START).count(), 1);
    assert_eq!(text.matches(END).count(), 1);
    let s = text.find(START).unwrap();
    let e = text.find(END).unwrap();
    assert!(s < e);
    let block = &text[s..e + END.len()];
    assert!(block.contains("## Factory progress"));
    assert!(block.contains("Development branch: `dev-001`"));
    assert!(block.contains("| 104 | 3 | 0 | 1 |"));
    // Block sits after the first heading.
    assert!(text.find("# ricemath-fluid-twophase").unwrap() < s);
}
