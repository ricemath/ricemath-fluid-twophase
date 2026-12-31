//! The Python keep list must resolve every C export through a public Rust path.
#[path = "../../python/pyo3/src/keep.rs"]
mod keep;

#[test]
fn python_keep_list_resolves_public_c_exports() {
    assert!(keep::COUNT > 0);
    assert_eq!(keep::KEEP.len(), keep::COUNT);
    assert!(keep::KEEP.iter().all(|pointer| {
        !pointer
            .load(core::sync::atomic::Ordering::Relaxed)
            .is_null()
    }));
}
