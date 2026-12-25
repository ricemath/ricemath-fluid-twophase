//! Checks of the overview page: banned Wikipedia links and the drawings.

use std::fs;

const PAGE: &str = "docs/pages/functions.md";

#[test]
fn no_link_to_titles_without_a_matching_article() {
    let page = fs::read_to_string(PAGE).expect("page");
    for bad in [
        "wiki/Drift_flux",
        "wiki/Homogeneous_flow_model",
        "wiki/Void_fraction",
    ] {
        assert!(!page.contains(bad), "link {bad} must not appear");
    }
}

#[test]
fn drawings_are_small_safe_and_referenced() {
    let page = fs::read_to_string(PAGE).expect("page");
    let mut count = 0;
    for entry in fs::read_dir("docs/images").expect("dir") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("svg") {
            continue;
        }
        count += 1;
        let text = fs::read_to_string(&path).expect("svg");
        assert!(text.len() <= 40 * 1024);
        assert!(text.contains("<title") && text.contains("<desc"));
        for banned in [
            "<script",
            "href=\"http",
            "@font-face",
            "<image",
            " onload=",
            " onclick=",
        ] {
            assert!(!text.contains(banned), "{banned} in {}", path.display());
        }
        let name = path.file_name().and_then(|n| n.to_str()).expect("name");
        assert!(page.contains(&format!("](../images/{name})")));
    }
    assert!((1..=4).contains(&count));
}
