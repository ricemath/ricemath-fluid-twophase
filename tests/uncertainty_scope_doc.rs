//! `docs/uncertainty-scope.md` lists each public function of `src/` with "yes" or "no" and a reason.
#[path = "plain_api_cases/sigs.rs"]
mod sigs;

#[test]
fn every_public_function_is_in_the_scope_table() {
    // Given the public functions of src/, when the table is read, then each has a row with
    // in scope (yes) and its limits, or not in scope (no) and a reason.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let mut missing = Vec::new();
    let mut count = 0;
    for sig in sigs::source_signatures() {
        let Some(rest) = sig.strip_prefix("sig ") else {
            continue;
        };
        let (key, text) = rest.split_once(' ').unwrap();
        if !text.starts_with("pub fn ") {
            continue;
        }
        // The uncertain forms and the `uncertain` module are not plain functions.
        if key.starts_with("uncertain::")
            || key.ends_with("_u")
            || key.ends_with("_u_f32")
            || key.ends_with("_propagate")
        {
            continue;
        }
        count += 1;
        let prefix = format!("| `{key}` | ");
        let ok = doc.lines().any(|l| {
            l.strip_prefix(&prefix).is_some_and(|r| {
                let cells: Vec<_> = r.split(" | ").collect();
                cells.len() >= 3
                    && matches!(cells[0], "yes" | "no")
                    && !cells[1].trim().is_empty()
                    && (cells[0] == "no" || !cells[2].trim_end_matches(" |").is_empty())
            })
        });
        if !ok {
            missing.push(key.to_owned());
        }
    }
    assert!(count >= 60, "{count}");
    assert!(
        missing.is_empty(),
        "not in docs/uncertainty-scope.md: {missing:?}"
    );
}

#[test]
fn seam_table_names_only_table_functions() {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let seams = doc.split("## Seams").nth(1).unwrap();
    let rows = seams.lines().filter(|l| l.starts_with("| `")).count();
    assert!(rows >= 5, "{rows}");
    for l in seams.lines().filter(|l| l.starts_with("| `")) {
        let name = l.split('`').nth(1).unwrap();
        assert!(
            doc.contains(&format!("| `{}::{name}` | yes", name_module(&doc, name))),
            "{name}"
        );
    }
}

fn name_module(doc: &str, name: &str) -> String {
    let needle = format!("::{name}` | yes");
    let line = doc.lines().find(|l| l.contains(&needle)).unwrap_or("");
    line.trim_start_matches("| `")
        .split("::")
        .next()
        .unwrap_or("")
        .to_owned()
}
