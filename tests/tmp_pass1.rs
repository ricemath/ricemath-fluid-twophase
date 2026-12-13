//! Scratch.
use std::fmt::Write as _;
thread_local! { static OUT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
macro_rules! println { ($($a:tt)*) => { OUT.with(|o| { let _ = writeln!(o.borrow_mut(), $($a)*); }) }; }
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
    dump("zivi_void_fraction");
}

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
    dump("chisholm_void_fraction");
}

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
    dump("smith_void_fraction");
}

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
    dump("armand_void_fraction");
}

#[test]
fn readme_example_lockhart_martinelli_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, lockhart_martinelli_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = lockhart_martinelli_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("lockhart_martinelli_void_fraction");
}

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
    dump("fauske_void_fraction");
}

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
    dump("huq_loth_void_fraction");
}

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
    dump("baroczy_void_fraction");
}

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
    dump("void_weighted_density");
}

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
    dump("momentum_density");
}

#[test]
fn readme_example_acceleration_pressure_change() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, acceleration_pressure_change};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = acceleration_pressure_change(500.0, 0.05, 0.4, phases, 0.2, 0.7, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("acceleration_pressure_change");
}

#[test]
fn readme_example_homogeneous_acceleration_pressure_change() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, homogeneous_acceleration_pressure_change};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = homogeneous_acceleration_pressure_change(500.0, 0.05, phases, 0.2, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("homogeneous_acceleration_pressure_change");
}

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
    dump("hydrostatic_gradient");
}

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
    dump("gas_velocity");
}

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
    dump("liquid_velocity");
}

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
    dump("drift_flux_quality");
}

#[test]
fn readme_example_total_superficial_velocity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, total_superficial_velocity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = total_superficial_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("total_superficial_velocity");
}

#[test]
fn readme_example_superficial_gas_velocity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, superficial_gas_velocity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = superficial_gas_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("superficial_gas_velocity");
}

#[test]
fn readme_example_superficial_liquid_velocity() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, superficial_liquid_velocity};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = superficial_liquid_velocity(0.1, phases, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("superficial_liquid_velocity");
}

#[test]
fn readme_example_equilibrium_quality() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, equilibrium_quality};

        let result = equilibrium_quality(1.0e6_f64, 4.0e5, 2.7e6)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("equilibrium_quality");
}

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
    dump("slip_quality");
}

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
    dump("slip_ratio");
}

#[test]
fn readme_example_drift_flux_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, drift_flux_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = drift_flux_void_fraction(0.1, phases, 500.0, 1.2, 0.2)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("drift_flux_void_fraction");
}

#[test]
fn readme_example_rouhani_axelsson_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, rouhani_axelsson_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = rouhani_axelsson_void_fraction(0.1, phases, 0.07, 500.0, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("rouhani_axelsson_void_fraction");
}

#[test]
fn readme_example_gregory_scott_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, gregory_scott_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gregory_scott_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("gregory_scott_void_fraction");
}

#[test]
fn readme_example_nicklin_wilkes_davidson_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, nicklin_wilkes_davidson_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = nicklin_wilkes_davidson_void_fraction(0.1, phases, 500.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("nicklin_wilkes_davidson_void_fraction");
}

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
    dump("dix_void_fraction");
}

#[test]
fn readme_example_rouhani_axelsson_2_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, rouhani_axelsson_2_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = rouhani_axelsson_2_void_fraction(0.1, phases, 0.07, 500.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("rouhani_axelsson_2_void_fraction");
}

#[test]
fn readme_example_martinelli_parameter() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, martinelli_parameter};

        let result = martinelli_parameter(1000.0_f64, 400.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("martinelli_parameter");
}

#[test]
fn readme_example_chisholm_liquid_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_liquid_multiplier};

        let result = chisholm_liquid_multiplier(1.5_f64, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("chisholm_liquid_multiplier");
}

#[test]
fn readme_example_chisholm_gas_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_gas_multiplier};

        let result = chisholm_gas_multiplier(1.5_f64, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("chisholm_gas_multiplier");
}

#[test]
fn readme_example_lockhart_martinelli_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, lockhart_martinelli_gradient};

        let result = lockhart_martinelli_gradient(1000.0_f64, 400.0, 20.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("lockhart_martinelli_gradient");
}

#[test]
fn readme_example_chisholm_b_coefficient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_coefficient};

        let result = chisholm_b_coefficient(5.0_f64, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("chisholm_b_coefficient");
}

#[test]
fn readme_example_chisholm_b_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_multiplier};

        let result = chisholm_b_multiplier(0.1_f64, 2000.0, 800.0, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("chisholm_b_multiplier");
}

#[test]
fn readme_example_chisholm_b_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, chisholm_b_gradient};

        let result = chisholm_b_gradient(0.1_f64, 2000.0, 800.0, 500.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("chisholm_b_gradient");
}

#[test]
fn readme_example_friedel_multiplier() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, friedel_multiplier};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = friedel_multiplier(0.1, phases, 0.07, 500.0, 0.05, 0.02, 0.03, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("friedel_multiplier");
}

#[test]
fn readme_example_two_phase_froude_number() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, two_phase_froude_number};

        let result = two_phase_froude_number(500.0_f64, 50.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("two_phase_froude_number");
}

#[test]
fn readme_example_two_phase_weber_number() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, two_phase_weber_number};

        let result = two_phase_weber_number(500.0_f64, 50.0, 0.05, 0.07)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("two_phase_weber_number");
}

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
    dump("slip_void_fraction");
}

#[test]
fn readme_example_homogeneous_void_fraction() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, homogeneous_void_fraction};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = homogeneous_void_fraction(0.1, phases)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("homogeneous_void_fraction");
}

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
    dump("homogeneous_density");
}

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
    dump("mcadams_viscosity");
}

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
    dump("lockhart_martinelli_xtt");
}

#[test]
fn readme_example_friction_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, friction_gradient};

        let result = friction_gradient(0.02_f64, 500.0, 0.05, 50.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("friction_gradient");
}

#[test]
fn readme_example_muller_steinhagen_heck_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, muller_steinhagen_heck_gradient};

        let result = muller_steinhagen_heck_gradient(0.1_f64, 2000.0, 800.0)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("muller_steinhagen_heck_gradient");
}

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
    dump("gronnerud_multiplier");
}

#[test]
fn readme_example_gronnerud_gradient() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases, gronnerud_gradient};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let result = gronnerud_gradient(0.1, phases, 2000.0, 500.0, 0.05, 9.81)?;
        println!("{result}");
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("gronnerud_gradient");
}

#[test]
fn readme_example_phases__new() {
    fn example() -> Result<(), ricemath_fluid_twophase::Error> {
        use ricemath_fluid_twophase::{Error, Phases};

        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        println!("{} {}", phases.rho_liquid(), phases.rho_gas());
        println!("{} {}", phases.mu_liquid(), phases.mu_gas());
        Ok::<(), Error>(())
    }
    example().unwrap();
    dump("Phases::new");
}

#[test]
fn readme_example_quick_start_result() {
    use ricemath_fluid_twophase::{Error, Phases, homogeneous_density, homogeneous_void_fraction};

    fn main() -> Result<(), Error> {
        // Phase properties in SI units: kg/m^3 and Pa s.
        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
        let x = 0.01; // Gas mass fraction, no unit.
        let alpha = homogeneous_void_fraction(x, phases)?; // Gas volume fraction, no unit.
        let density = homogeneous_density(x, phases)?; // Mixture density in kg/m^3.
        println!("void fraction {alpha:.4}");
        println!("density {density:.3} kg/m^3");
        Ok(())
    }
    main().unwrap();
    dump("quick-start-result");
}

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
    dump("quick-start-error");
}

fn dump(name: &str) {
    let text = OUT.with(|o| o.borrow().clone());
    let dir = std::path::Path::new("/tmp/twoph2rust/out");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(name.replace(':', "_")), text).unwrap();
}
