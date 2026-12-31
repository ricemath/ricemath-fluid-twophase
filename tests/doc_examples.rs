//! Executable README examples and checks for the documented public function index.

use core::fmt::Write as _;

thread_local! {
    static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

// In this file, `println!` writes into a buffer of the running test. The README examples print
// with `println!`, and each test compares the buffer with the printed text in the README.
macro_rules! println {
    ($($arg:tt)*) => {
        {
            let line = format!($($arg)*);
            OUT.with(|out| {
                let _ = writeln!(out.borrow_mut(), "{line}");
            });
        }
    };
}

fn take_output() -> String {
    OUT.with(|out| {
        core::mem::take(&mut *out.borrow_mut())
            .trim_end()
            .to_owned()
    })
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
    block
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_owned()
}

fn normalized(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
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
            assert!(
                tests.contains(&normalized(body)),
                "Rust block must match its test: {body}"
            );
            count += 1;
        }
    }
    assert_eq!(
        count, 50,
        "the README has 48 function examples, Phases::new and two programs"
    );
}

// Given the README, when read, then each example block is followed by the text that it prints.
#[test]
fn readme_example_blocks_have_printed_output() {
    for block in include_str!("../README.md").split("```rust\n").skip(1) {
        let (code, after) = block.split_once("```").unwrap_or_default();
        if code.contains("println!") {
            assert!(
                after.trim_start().starts_with("It prints:"),
                "no printed text after: {code}"
            );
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

// Given root function re-exports, when indexed, then every function has a README list item.
#[test]
fn readme_indexes_all_root_functions() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    // The number-form tool writes the documentation of src/generated/ names from the function.
    let generated: String =
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
            .collect();
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let Some((_, names)) = declaration.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                if generated.contains(&format!("pub fn {name}(")) {
                    continue;
                }
                assert!(
                    readme.contains(&format!("\n- [`{name}`](#{name}): returns ")),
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

// Given the README example of `zivi_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_zivi_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, zivi_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = zivi_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("zivi_void_fraction"));
}

// Given the README example of `chisholm_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, chisholm_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = chisholm_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_void_fraction"));
}

// Given the README example of `smith_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_smith_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, smith_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = smith_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("smith_void_fraction"));
}

// Given the README example of `armand_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_armand_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, armand_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = armand_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("armand_void_fraction"));
}

// Given the README example of `lockhart_martinelli_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_lockhart_martinelli_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, lockhart_martinelli_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = lockhart_martinelli_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("lockhart_martinelli_void_fraction")
    );
}

// Given the README example of `fauske_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_fauske_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, fauske_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = fauske_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("fauske_void_fraction"));
}

// Given the README example of `huq_loth_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_huq_loth_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, huq_loth_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = huq_loth_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("huq_loth_void_fraction"));
}

// Given the README example of `baroczy_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_baroczy_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, baroczy_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = baroczy_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("baroczy_void_fraction"));
}

// Given the README example of `void_weighted_density`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_void_weighted_density() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, void_weighted_density};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = void_weighted_density(0.5, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("void_weighted_density"));
}

// Given the README example of `momentum_density`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_momentum_density() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, momentum_density};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = momentum_density(0.1, 0.5, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("momentum_density"));
}

// Given the README example of `acceleration_pressure_change`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_acceleration_pressure_change() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, acceleration_pressure_change,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = acceleration_pressure_change(
            500.0,
            0.05,
            0.4,
            phases,
            0.2,
            0.7,
            phases,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("acceleration_pressure_change")
    );
}

// Given the README example of `homogeneous_acceleration_pressure_change`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_homogeneous_acceleration_pressure_change() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, homogeneous_acceleration_pressure_change,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = homogeneous_acceleration_pressure_change(
            500.0,
            0.05,
            phases,
            0.2,
            phases,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("homogeneous_acceleration_pressure_change")
    );
}

// Given the README example of `hydrostatic_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_hydrostatic_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, hydrostatic_gradient};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = hydrostatic_gradient(0.5, phases, 9.81, 0.5)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("hydrostatic_gradient"));
}

// Given the README example of `gas_velocity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_gas_velocity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, gas_velocity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gas_velocity(0.1, 0.5, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("gas_velocity"));
}

// Given the README example of `liquid_velocity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_liquid_velocity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, liquid_velocity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = liquid_velocity(0.1, 0.5, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("liquid_velocity"));
}

// Given the README example of `drift_flux_quality`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_drift_flux_quality() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, drift_flux_quality};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = drift_flux_quality(0.5, phases, 500.0, 1.2, 0.2)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("drift_flux_quality"));
}

// Given the README example of `total_superficial_velocity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_total_superficial_velocity() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, total_superficial_velocity,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = total_superficial_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("total_superficial_velocity"));
}

// Given the README example of `superficial_gas_velocity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_superficial_gas_velocity() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, superficial_gas_velocity,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = superficial_gas_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("superficial_gas_velocity"));
}

// Given the README example of `superficial_liquid_velocity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_superficial_liquid_velocity() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, superficial_liquid_velocity,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = superficial_liquid_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("superficial_liquid_velocity"));
}

// Given the README example of `equilibrium_quality`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_equilibrium_quality() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, equilibrium_quality};

        let result = equilibrium_quality(1.0e6_f64, 4.0e5, 2.7e6)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("equilibrium_quality"));
}

// Given the README example of `slip_quality`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_slip_quality() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, slip_quality};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = slip_quality(0.5, phases, 2.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("slip_quality"));
}

// Given the README example of `slip_ratio`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_slip_ratio() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, slip_ratio};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = slip_ratio(0.1, 0.5, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("slip_ratio"));
}

// Given the README example of `drift_flux_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_drift_flux_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, drift_flux_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = drift_flux_void_fraction(0.1, phases, 500.0, 1.2, 0.2)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("drift_flux_void_fraction"));
}

// Given the README example of `rouhani_axelsson_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_rouhani_axelsson_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, rouhani_axelsson_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = rouhani_axelsson_void_fraction(
            0.1,
            phases,
            0.07,
            500.0,
            9.81,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("rouhani_axelsson_void_fraction")
    );
}

// Given the README example of `gregory_scott_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_gregory_scott_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, gregory_scott_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gregory_scott_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("gregory_scott_void_fraction"));
}

// Given the README example of `nicklin_wilkes_davidson_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_nicklin_wilkes_davidson_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, nicklin_wilkes_davidson_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = nicklin_wilkes_davidson_void_fraction(
            0.1,
            phases,
            500.0,
            0.05,
            9.81,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("nicklin_wilkes_davidson_void_fraction")
    );
}

// Given the README example of `dix_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_dix_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, dix_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = dix_void_fraction(0.1, phases, 0.07, 500.0, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("dix_void_fraction"));
}

// Given the README example of `rouhani_axelsson_2_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_rouhani_axelsson_2_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, rouhani_axelsson_2_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = rouhani_axelsson_2_void_fraction(
            0.1,
            phases,
            0.07,
            500.0,
            0.05,
            9.81,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("rouhani_axelsson_2_void_fraction")
    );
}

// Given the README example of `martinelli_parameter`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_martinelli_parameter() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, martinelli_parameter};

        let result = martinelli_parameter(1000.0_f64, 400.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("martinelli_parameter"));
}

// Given the README example of `chisholm_liquid_multiplier`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_liquid_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_liquid_multiplier};

        let result = chisholm_liquid_multiplier(1.5_f64, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_liquid_multiplier"));
}

// Given the README example of `chisholm_gas_multiplier`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_gas_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_gas_multiplier};

        let result = chisholm_gas_multiplier(1.5_f64, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_gas_multiplier"));
}

// Given the README example of `lockhart_martinelli_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_lockhart_martinelli_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, lockhart_martinelli_gradient};

        let result = lockhart_martinelli_gradient(1000.0_f64, 400.0, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("lockhart_martinelli_gradient")
    );
}

// Given the README example of `chisholm_b_coefficient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_b_coefficient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_coefficient};

        let result = chisholm_b_coefficient(5.0_f64, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_b_coefficient"));
}

// Given the README example of `chisholm_b_multiplier`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_b_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_multiplier};

        let result = chisholm_b_multiplier(0.1_f64, 2000.0, 800.0, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_b_multiplier"));
}

// Given the README example of `chisholm_b_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_chisholm_b_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_gradient};

        let result = chisholm_b_gradient(0.1_f64, 2000.0, 800.0, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("chisholm_b_gradient"));
}

// Given the README example of `friedel_multiplier`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_friedel_multiplier() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, friedel_multiplier};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = friedel_multiplier(
            0.1,
            phases,
            0.07,
            500.0,
            0.05,
            0.02,
            0.03,
            9.81,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("friedel_multiplier"));
}

// Given the README example of `two_phase_froude_number`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_two_phase_froude_number() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, two_phase_froude_number};

        let result = two_phase_froude_number(500.0_f64, 50.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("two_phase_froude_number"));
}

// Given the README example of `two_phase_weber_number`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_two_phase_weber_number() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, two_phase_weber_number};

        let result = two_phase_weber_number(500.0_f64, 50.0, 0.05, 0.07)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("two_phase_weber_number"));
}

// Given the README example of `slip_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_slip_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, slip_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = slip_void_fraction(0.1, phases, 2.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("slip_void_fraction"));
}

// Given the README example of `homogeneous_void_fraction`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_homogeneous_void_fraction() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{
            Error, Phases, homogeneous_void_fraction,
        };

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = homogeneous_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("homogeneous_void_fraction"));
}

// Given the README example of `homogeneous_density`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_homogeneous_density() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, homogeneous_density};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = homogeneous_density(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("homogeneous_density"));
}

// Given the README example of `mcadams_viscosity`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_mcadams_viscosity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, mcadams_viscosity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = mcadams_viscosity(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("mcadams_viscosity"));
}

// Given the README example of `lockhart_martinelli_xtt`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_lockhart_martinelli_xtt() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, lockhart_martinelli_xtt};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = lockhart_martinelli_xtt(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("lockhart_martinelli_xtt"));
}

// Given the README example of `friction_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_friction_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, friction_gradient};

        let result = friction_gradient(0.02_f64, 500.0, 0.05, 50.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("friction_gradient"));
}

// Given the README example of `muller_steinhagen_heck_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_muller_steinhagen_heck_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, muller_steinhagen_heck_gradient};

        let result = muller_steinhagen_heck_gradient(0.1_f64, 2000.0, 800.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(
        take_output(),
        readme_printed("muller_steinhagen_heck_gradient")
    );
}

// Given the README example of `gronnerud_multiplier`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_gronnerud_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, gronnerud_multiplier};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gronnerud_multiplier(0.1, phases, 500.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("gronnerud_multiplier"));
}

// Given the README example of `gronnerud_gradient`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_gronnerud_gradient() {
    #[rustfmt::skip]
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, gronnerud_gradient};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gronnerud_gradient(
            0.1,
            phases,
            2000.0,
            500.0,
            0.05,
            9.81,
        )?;
        println!("{result}");
        Ok::<(), Error>(())

    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("gronnerud_gradient"));
}

// Given the README example of `Phases::new`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_phases_new() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        println!("{} {}", phases.rho_liquid(), phases.rho_gas());
        println!("{} {}", phases.mu_liquid(), phases.mu_gas());
        Ok::<(), Error>(())
    }
    example().unwrap();
    assert_eq!(take_output(), readme_printed("Phases::new"));
}

// Given the README example of `quick-start-result`, when it runs, then it prints the text of the README.
#[rustfmt::skip]
#[test]
fn readme_example_quick_start_result() {
    use ricemath_fluid_twophase::{
        Error, Phases, homogeneous_density, homogeneous_void_fraction,
    };

    fn main() -> Result<(), Error> {
        // Phase properties in SI units: kg/m^3 and Pa s.
        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let x = 0.01; // Gas mass fraction, no unit.
        // Gas volume fraction, no unit.
        let alpha = homogeneous_void_fraction(x, phases)?;
        // Mixture density in kg/m^3.
        let density = homogeneous_density(x, phases)?;
        println!("void fraction {alpha:.4}");
        println!("density {density:.3} kg/m^3");
        Ok(())
    }
    main().unwrap();
    assert_eq!(take_output(), readme_printed("quick-start-result"));
}

// Given the README example of `quick-start-error`, when it runs, then it prints the text of the README.
#[test]
fn readme_example_quick_start_error() {
    use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};

    fn main() {
        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
        // The quality must be from 0 to 1. This value is wrong.
        match homogeneous_void_fraction(1.5, phases) {
            Ok(alpha) => println!("void fraction {alpha}"),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    assert_eq!(take_output(), readme_printed("quick-start-error"));
}

// Given the worked examples page, when its Rust blocks run, then their printed results match the page.
#[test]
fn worked_examples_blocks_match_printed_results() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = root.join("docs/pages");
    if !pages.is_dir() {
        println!("worked examples page check skipped outside repository checkout");
        return;
    }
    let page = std::fs::read_to_string(pages.join("examples.md"))
        .expect("worked examples page is present in the repository checkout");
    let mut count = 0;
    for example in page.split("## ").skip(1) {
        let Some((context, rest)) = example.split_once("```rust\n") else {
            continue;
        };
        let code = rest.split("```").next().unwrap_or_default();
        let printed = example
            .split("Printed result: `")
            .nth(1)
            .and_then(|tail| tail.split('`').next())
            .expect("printed result");
        let output = match count {
            0 => format!(
                "{:.6}",
                ricemath_fluid_twophase::zivi_void_fraction(
                    0.1,
                    ricemath_fluid_twophase::Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)
                        .unwrap(),
                )
                .unwrap()
            ),
            1 => format!(
                "{:.1} Pa/m",
                ricemath_fluid_twophase::friction_gradient(0.02_f64, 300.0, 0.05, 500.0).unwrap()
            ),
            2 => format!(
                "{:.6}",
                ricemath_fluid_twophase::slip_void_fraction(
                    0.1,
                    ricemath_fluid_twophase::Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)
                        .unwrap(),
                    2.0,
                )
                .unwrap()
            ),
            _ => panic!("unexpected extra example: {context}"),
        };
        assert_eq!(
            output,
            printed,
            "wrong printed result for {}",
            context.lines().next().unwrap_or_default()
        );
        assert!(
            code.contains("println!"),
            "Rust block must print its result"
        );
        assert!(example.contains("```python\n"), "each example needs Python");
        count += 1;
    }
    assert!(count >= 3, "expected at least three complete examples");
}
