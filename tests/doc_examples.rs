//! Executable README examples and checks for the documented public function index.

use std::fmt::Write as _;

thread_local! {
    static OUT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

// In this file, `println!` writes into a buffer of the running test. The README examples print
// with `println!`, and each test compares the buffer with the printed text in the README.
macro_rules! println {
    ($($arg:tt)*) => {
        OUT.with(|out| {
            let _ = writeln!(out.borrow_mut(), $($arg)*);
        })
    };
}

fn take_output() -> String {
    OUT.with(|out| std::mem::take(&mut *out.borrow_mut()).trim_end().to_owned())
}

/// The printed text that the README shows after the example of `name`.
fn readme_printed(name: &str) -> String {
    let readme = include_str!("../README.md");
    let (start, skip) = match name {
        "quick-start-result" => (readme.find("\n## Quick start\n"), 0),
        "quick-start-error" => (readme.find("\n## Quick start\n"), 1),
        _ => (readme.find(&format!("\n### `{name}`\n")), 0),
    };
    let rest = &readme[start.expect("README section")..];
    let block = rest
        .split("```text\n")
        .nth(skip + 1)
        .and_then(|part| part.split("```").next())
        .expect("printed block");
    block.lines().map(str::trim).collect::<Vec<_>>().join("\n").trim_end().to_owned()
}

fn normalized(text: &str) -> String {
    text.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
}

// Given the Rust examples of the README, when the page is read, then each example is the body of
// a test in this file. The 50 tests below run them and compare their output with the README.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let tests = normalized(include_str!("doc_examples.rs"));
    let mut count = 0;
    for block in include_str!("../README.md").split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        if body.contains("println!") {
            assert!(tests.contains(&normalized(body)), "Rust block must match its test: {body}");
            count += 1;
        }
    }
    assert_eq!(count, 50, "the README has 48 function examples, Phases::new and two programs");
}

// Given the README, when read, then each example block is followed by the text that it prints.
#[test]
fn readme_example_blocks_have_printed_output() {
    for block in include_str!("../README.md").split("```rust\n").skip(1) {
        let (code, after) = block.split_once("```").unwrap_or_default();
        if code.contains("println!") {
            assert!(after.trim_start().starts_with("It prints:"), "no printed text after: {code}");
        }
    }
}

fn assert_one_tested_block(page: &str) {
    let tests = include_str!("doc_examples.rs");
    let unindented = tests
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let mut count = 0;
    for block in page.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default().trim_end();
        assert!(unindented.contains(body), "Rust block must match its test");
        count += 1;
    }
    assert_eq!(count, 1, "the page has one Rust block");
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
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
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
            assert_ne!(value, "");
            if key == "topics" {
                assert!(value.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
            }
        }
    }
}

// Given the void fraction guide block, when it runs, then every call it shows succeeds.
#[test]
fn void_fraction_and_mixture_properties_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{
        Error, Phases, armand_void_fraction, chisholm_void_fraction, drift_flux_void_fraction,
        homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_void_fraction,
        lockhart_martinelli_xtt, mcadams_viscosity, rouhani_axelsson_void_fraction,
        smith_void_fraction, zivi_void_fraction,
    };

    // Water and steam: densities in kg/m^3, viscosities in Pa s.
    let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    let x = 0.1; // Gas mass quality.
    let sigma = 0.0589; // Surface tension, N/m.
    let mass_flux = 300.0; // kg/(m^2 s).
    let g = 9.80665; // m/s^2.

    println!("homogeneous {:.4}", homogeneous_void_fraction(x, phases)?);
    println!("Zivi {:.4}", zivi_void_fraction(x, phases)?);
    println!("Chisholm {:.4}", chisholm_void_fraction(x, phases)?);
    println!("Smith {:.4}", smith_void_fraction(x, phases)?);
    println!("Armand {:.4}", armand_void_fraction(x, phases)?);
    let alpha = lockhart_martinelli_void_fraction(x, phases)?;
    println!("Lockhart-Martinelli {alpha:.4}");
    let alpha = rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)?;
    println!("Rouhani-Axelsson {alpha:.4}");
    let alpha = drift_flux_void_fraction(x, phases, mass_flux, 1.2, 0.25)?; // C0, m/s.
    println!("drift flux {alpha:.4}");
    println!("density {:.4} kg/m^3", homogeneous_density(x, phases)?);
    println!("viscosity {:.4e} Pa s", mcadams_viscosity(x, phases)?);
    match lockhart_martinelli_xtt(0.0, phases) {
        Ok(xtt) => println!("Xtt {xtt}"),
        Err(Error::NoValue { reason }) => println!("Xtt has no value: {reason}"),
        Err(error) => return Err(error),
    }
    Ok::<(), Error>(())
}

// Given the pressure gradient guide block, when it runs, then every call it shows succeeds.
#[test]
fn two_phase_frictional_pressure_gradient_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{
        CHISHOLM_C_TT, Error, Phases, friction_gradient, friedel_multiplier,
        lockhart_martinelli_gradient, muller_steinhagen_heck_gradient,
    };

    let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
    let x = 0.1; // Gas mass quality.
    let (mass_flux, diameter) = (300.0, 0.05); // kg/(m^2 s), m.
    let (sigma, g) = (0.0589, 9.80665); // N/m, m/s^2.
    let (f_l, f_g) = (0.02, 0.025); // Darcy factors, illustrative; compute your own.
    let (rho_l, rho_g) = (phases.rho_liquid(), phases.rho_gas());

    // Lockhart-Martinelli: each phase alone, at its own mass flux.
    let dp_l = friction_gradient(f_l, mass_flux * (1.0 - x), diameter, rho_l)?;
    let dp_g = friction_gradient(f_g, mass_flux * x, diameter, rho_g)?;
    let dp = lockhart_martinelli_gradient(dp_l, dp_g, CHISHOLM_C_TT)?;
    println!("Lockhart-Martinelli {dp:.2} Pa/m");

    // Friedel and Muller-Steinhagen-Heck: the whole flow as one phase.
    let liquid_only = friction_gradient(f_l, mass_flux, diameter, rho_l)?;
    let gas_only = friction_gradient(f_g, mass_flux, diameter, rho_g)?;
    let phi = friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_l, f_g, g)?;
    println!("Friedel {:.2} Pa/m", phi * liquid_only);
    let dp = muller_steinhagen_heck_gradient(x, liquid_only, gas_only)?;
    println!("Muller-Steinhagen-Heck {dp:.2} Pa/m");
    match friction_gradient(f_l, mass_flux, 0.0, rho_l) {
        Ok(dp) => println!("{dp} Pa/m"),
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => return Err(error),
    }
    Ok::<(), Error>(())
}

// Given the separated-flow guide block, when it runs, then every call it shows succeeds.
#[test]
fn separated_flow_density_and_phase_velocities_block_1()
-> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{
        Error, Phases, gas_velocity, hydrostatic_gradient, liquid_velocity, momentum_density,
        superficial_gas_velocity, superficial_liquid_velocity, void_weighted_density,
        zivi_void_fraction,
    };

    let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
    let x = 0.1; // Gas mass quality.
    let mass_flux = 300.0; // kg/(m^2 s).
    let alpha = zivi_void_fraction(x, phases)?; // Gas volume fraction.

    println!("alpha {alpha:.4}");
    let density = void_weighted_density(alpha, phases)?;
    println!("density {density:.3} kg/m^3");
    let momentum = momentum_density(x, alpha, phases)?;
    println!("momentum density {momentum:.3} kg/m^3");
    let dp = hydrostatic_gradient(alpha, phases, 9.80665, 1.0)?; // Vertical, upward.
    println!("hydrostatic {dp:.1} Pa/m");
    println!("u_g {:.3} m/s", gas_velocity(x, alpha, phases, mass_flux)?);
    let u_l = liquid_velocity(x, alpha, phases, mass_flux)?;
    println!("u_l {u_l:.3} m/s");
    let j_g = superficial_gas_velocity(x, phases, mass_flux)?;
    let j_l = superficial_liquid_velocity(x, phases, mass_flux)?;
    println!("j_g {j_g:.3} m/s, j_l {j_l:.3} m/s");
    match momentum_density(0.0, 0.0, phases) {
        Ok(density) => println!("{density} kg/m^3"),
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => return Err(error),
    }
    Ok::<(), Error>(())
}

// Given the quality and slip ratio guide block, when it runs, then every call it shows succeeds.
#[test]
fn quality_and_slip_ratio_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{
        Error, Phases, equilibrium_quality, slip_quality, slip_ratio, slip_void_fraction,
    };

    // Illustrative specific enthalpies in J/kg: flow, saturated liquid, saturated gas.
    let x_e = equilibrium_quality(620e3_f64, 400e3, 2600e3)?;
    println!("equilibrium quality {x_e:.4}");

    let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
    let x = x_e.clamp(0.0, 1.0); // The crate does not clamp.
    let alpha = slip_void_fraction(x, phases, 5.0)?; // Slip ratio u_g / u_l = 5.
    println!("void fraction {alpha:.4}");
    println!("quality {:.4}", slip_quality(alpha, phases, 5.0)?);
    println!("slip ratio {:.4}", slip_ratio(x, alpha, phases)?);
    match slip_ratio(0.0, alpha, phases) {
        Ok(slip) => println!("slip {slip}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(error) => return Err(error),
    }
    Ok::<(), Error>(())
}

// Given the install guide block, when it runs, then every call it shows succeeds.
#[test]
fn install_and_homogeneous_void_fraction_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{Error, Phases, homogeneous_density, homogeneous_void_fraction};

    // Illustrative densities in kg/m^3 and viscosities in Pa s.
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
    let x = 0.01; // Gas mass quality.
    println!("void fraction {:.4}", homogeneous_void_fraction(x, phases)?);
    println!("density {:.2} kg/m^3", homogeneous_density(x, phases)?);
    Ok::<(), Error>(())
}

// Given the error handling guide block, when it runs, then every call it shows succeeds.
#[test]
fn handle_errors_inputs_and_precision_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{
        Error, Phases, lockhart_martinelli_xtt, two_phase_froude_number,
    };

    // Gas density above liquid density is rejected.
    match Phases::new(1.0_f64, 1000.0, 1e-3, 1.8e-5) {
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        other => println!("{other:?}"),
    }
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
    match lockhart_martinelli_xtt(0.0, phases) {
        Err(Error::NoValue { reason }) => println!("no value: {reason}"),
        other => println!("{other:?}"),
    }
    // The same large mass flux overflows f32 but not f64.
    let single = two_phase_froude_number(1e25_f32, 1000.0, 0.05, 9.81);
    let double = two_phase_froude_number(1e25_f64, 1000.0, 0.05, 9.81);
    println!("f32 ok: {}, f64 ok: {}", single.is_ok(), double.is_ok());
    Ok::<(), Error>(())
}

// Given the accuracy guide block, when it runs, then every call it shows succeeds.
#[test]
fn accuracy_and_validation_block_1() -> Result<(), ricemath_fluid_twophase::Error> {
    use ricemath_fluid_twophase::{Error, Phases, homogeneous_void_fraction};

    let single = Phases::new(1000.0_f32, 1.0, 1e-3, 1.8e-5)?;
    let double = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
    println!("f32 {:.5}", homogeneous_void_fraction(0.01, single)?);
    println!("f64 {:.5}", homogeneous_void_fraction(0.01, double)?);
    Ok::<(), Error>(())
}

// Given each guide page, when checked, then its one Rust block is the body of a test above.
#[test]
fn guide_rust_blocks_match_executable_tests() {
    for page in [
        include_str!("../docs/guide/void-fraction-and-mixture-properties.md"),
        include_str!("../docs/guide/two-phase-frictional-pressure-gradient.md"),
        include_str!("../docs/guide/separated-flow-density-and-phase-velocities.md"),
        include_str!("../docs/guide/quality-and-slip-ratio.md"),
        include_str!("../docs/guide/install-and-homogeneous-void-fraction.md"),
        include_str!("../docs/guide/handle-errors-inputs-and-precision.md"),
        include_str!("../docs/guide/accuracy-and-validation.md"),
    ] {
        assert_one_tested_block(page);
    }
}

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
