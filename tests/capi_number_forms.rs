//! The C number forms are generated from the shared index.
use std::path::Path;
use std::process::Command;

#[test]
fn c_number_forms_match_index() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The Rust package omits the C bindings and their repository-only generator.
    if !root.join("capi").is_dir() {
        return;
    }
    assert!(
        Command::new("python3")
            .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
            .current_dir(root)
            .status()
            .expect("run C number-form coverage")
            .success()
    );
}
