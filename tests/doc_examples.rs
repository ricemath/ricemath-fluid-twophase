//! Executable README examples and checks for the documented public function index.

// Given the README quick start, when it runs, then it computes a finite void fraction and density.
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{Error, Phases, homogeneous_density, homogeneous_void_fraction};

    // Supply phase properties in one consistent unit system.
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
    let x = 0.01; // Gas mass fraction; phase densities in kg/m^3, viscosities in Pa s.
    let alpha = homogeneous_void_fraction(x, phases)?; // Gas volume fraction, unitless.
    let density = homogeneous_density(x, phases)?; // Mixture density in kg/m^3.
    assert!((0.0..=1.0).contains(&alpha));
    assert!((phases.rho_gas()..=phases.rho_liquid()).contains(&density));
    Ok::<(), Error>(())
}

// Given a README Rust block, when checked, then its complete body is in its own test above.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let unindented = tests
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default().trim_end();
        assert!(unindented.contains(body), "Rust block must match its test");
        count += 1;
    }
    assert_eq!(count, 1, "README has one quick start Rust block");
}

// Given root function re-exports, when indexed, then every function has a README row.
#[test]
fn readme_indexes_all_root_functions() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let Some((_, names)) = declaration.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing function index entry: {name}"
                );
            }
        }
    }
}

// Given discovery metadata, when checked, then package and repository fields fit their limits.
#[test]
fn package_and_repository_metadata_fit_discovery_limits() {
    assert!((1..=200).contains(&env!("CARGO_PKG_DESCRIPTION").len()));
    let package = include_str!("../Cargo.toml");
    let keywords = metadata_array(package, "keywords");
    assert!((1..=5).contains(&keywords.len()));
    for keyword in keywords {
        assert!(keyword.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }
    for category in metadata_array(package, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata
        .lines()
        .find_map(|line| line.strip_prefix("description = \""))
        .unwrap_or_default()
        .trim_end_matches('"');
    assert!((1..=350).contains(&description.len()));
    for (key, bounds) in [("topics", 1..=20), ("search_phrases", 10..=20)] {
        let values = metadata_array(metadata, key);
        assert!(bounds.contains(&values.len()), "invalid {key} count");
        for value in values {
            assert!(!value.is_empty());
            if key == "topics" {
                assert!(value.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
            }
        }
    }
}

fn metadata_array<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    source
        .split_once(&format!("{key} = ["))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(entries, _)| entries)
        .split('"')
        .skip(1)
        .step_by(2)
        .collect()
}
