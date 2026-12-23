//! Reads the function declarations of the C header.

/// Whitespace and trailing commas normalised.
fn squash(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace(", )", ")").replace("( ", "(")
}

/// One line per function of the C header: `capi <declaration>`.
pub(crate) fn header_functions() -> Vec<String> {
    let text = std::fs::read_to_string("capi/include/ricemath_fluidtwophase.h").unwrap();
    let mut out = Vec::new();
    for stmt in text.split(';') {
        let tail = stmt.rsplit("*/").next().unwrap_or("");
        let s = squash(tail);
        if s.contains("rm_fluidtwophase_")
            && s.contains('(')
            && !s.starts_with("typedef")
            && !s.starts_with('*')
        {
            out.push(format!("capi {s}"));
        }
    }
    out
}
