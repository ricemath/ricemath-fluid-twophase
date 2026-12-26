//! Repository test: the links of the README and the guide pages. It reads files outside the package,
//! so Cargo.toml leaves it out and tools/gate.sh runs it from the repository.

// Given README and the guide pages, when their links are followed, then each names a repository
// file, and the guide index links every other guide page.
#[test]
fn readme_and_guide_links_resolve() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = root.join("docs/guide");
    let index = std::fs::read_to_string(guide.join("index.md"))?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(&guide)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(
            name == "index.md" || index.contains(&format!("]({name})")),
            "not indexed: {name}"
        );
        pages.push(entry.path());
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let target = link.split([')', '#']).next().unwrap_or_default();
            if !target.is_empty() && !target.starts_with("https://") {
                let path = page.parent().unwrap_or(root).join(target);
                assert!(
                    path.is_file(),
                    "broken link in {}: {target}",
                    page.display()
                );
            }
        }
    }
    Ok(())
}
