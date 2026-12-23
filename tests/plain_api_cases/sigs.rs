//! Reads the public signatures from `src/` and the functions of the C header.

/// Whitespace and trailing commas normalised.
fn squash(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace(", )", ")").replace("( ", "(")
}

/// One line per public function of `src/*.rs`: `sig <file>::<name> <text up to the body>`.
pub(crate) fn source_signatures() -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir("src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let module = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let t = line.trim_start();
            let is_item = t.starts_with("pub fn ")
                || t.starts_with("pub const fn ")
                || t.starts_with("pub const ")
                || t.starts_with("pub enum ")
                || t.starts_with("pub struct ");
            if !is_item || t.starts_with("//") {
                continue;
            }
            let mut sig = String::new();
            for l in text.lines().skip(i) {
                let end = l.find(['{', ';']);
                sig.push_str(&l[..end.unwrap_or(l.len())]);
                sig.push(' ');
                if end.is_some() {
                    break;
                }
            }
            let sig = squash(&sig);
            let name = sig
                .split(['<', '(', ':', ' '])
                .find(|w| !matches!(*w, "pub" | "fn" | "const" | "enum" | "struct" | ""))
                .unwrap_or("");
            out.push(format!("sig {module}::{name} {sig}"));
        }
    }
    out
}
