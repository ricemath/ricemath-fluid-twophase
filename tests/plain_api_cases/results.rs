//! Makes the result lines of the plain scalar functions.

use core::fmt::Write as _;
use ricemath_fluid_twophase::boiling_condensation::*;
use ricemath_fluid_twophase::chisholm::*;
use ricemath_fluid_twophase::critical_fittings::*;
use ricemath_fluid_twophase::flow::*;
use ricemath_fluid_twophase::friedel::*;
use ricemath_fluid_twophase::gradient::*;
use ricemath_fluid_twophase::separated::*;
use ricemath_fluid_twophase::void_drift::*;
use ricemath_fluid_twophase::void_slip::*;
use ricemath_fluid_twophase::{Error, Float, Phases, basic};

struct Pt<T> {
    x: T,
    alpha: T,
    ph: Phases<T>,
    ph2: Phases<T>,
    mass_flux: T,
    slip: T,
    sigma: T,
    g: T,
    d: T,
    dp_l: T,
    dp_g: T,
}

fn point<T: Float>(i: usize) -> Pt<T> {
    let f = T::from_f64;
    let v = |a: [f64; 3]| f(a[i]);
    let ph = |a: [f64; 4]| Phases::new(f(a[0]), f(a[1]), f(a[2]), f(a[3])).unwrap();
    let phs = [
        [998.0, 1.2, 1.0e-3, 1.8e-5],
        [800.0, 20.0, 2.5e-4, 1.2e-5],
        [650.0, 55.0, 1.1e-4, 1.5e-5],
    ];
    let phs2 = [
        [990.0, 1.1, 9.0e-4, 1.8e-5],
        [790.0, 19.0, 2.4e-4, 1.2e-5],
        [640.0, 54.0, 1.0e-4, 1.5e-5],
    ];
    Pt {
        x: v([0.1, 0.35, 0.6]),
        alpha: v([0.3, 0.55, 0.8]),
        ph: ph(phs[i]),
        ph2: ph(phs2[i]),
        mass_flux: v([300.0, 600.0, 1200.0]),
        slip: v([1.5, 2.5, 4.0]),
        sigma: v([0.072, 0.02, 0.008]),
        g: f(9.80665),
        d: v([0.02, 0.05, 0.1]),
        dp_l: v([1500.0, 4200.0, 9000.0]),
        dp_g: v([800.0, 2600.0, 12000.0]),
    }
}

fn row<T: Float>(out: &mut String, ty: &str, name: &str, i: usize, r: Result<T, Error>) {
    match r {
        Ok(v) => writeln!(out, "res {ty} {name} {i} {:#x}", v.to_bits_u64()).unwrap(),
        Err(Error::InvalidInput { name: n, .. }) => {
            writeln!(out, "res {ty} {name} {i} err:{n}").unwrap();
        }
        Err(e) => writeln!(out, "res {ty} {name} {i} err:{e:?}").unwrap(),
    }
}

macro_rules! c {
    ($out:expr, $ty:expr, $i:expr, $n:literal, $e:expr) => {
        row($out, $ty, $n, $i, $e)
    };
}

#[rustfmt::skip]
fn group_0<T: Float>(ty: &str, out: &mut String, i: usize, p: &Pt<T>) {
    let f = T::from_f64;
    let t = |a: [f64; 3]| f(a[i]);
    let (ph, x) = (p.ph, p.x);
        c!(out, ty, i, 
            "slip_void_fraction",
            basic::slip_void_fraction(x, ph, p.slip)
        );
        c!(out, ty, i, 
            "homogeneous_void_fraction",
            basic::homogeneous_void_fraction(x, ph)
        );
        c!(out, ty, i, "homogeneous_density", basic::homogeneous_density(x, ph));
        c!(out, ty, i, "mcadams_viscosity", basic::mcadams_viscosity(x, ph));
        c!(out, ty, i, 
            "lockhart_martinelli_xtt",
            basic::lockhart_martinelli_xtt(x, ph)
        );
        c!(out, ty, i, 
            "thom_void_fraction",
            thom_void_fraction(x, t([0.9, 0.8, 0.7]))
        );
        c!(out, ty, i, 
            "thom_boiling_superheat",
            thom_boiling_superheat(t([2.0e5, 5.0e5, 8.0e5]), t([3.0e6, 7.0e6, 1.2e7]))
        );
        c!(out, ty, i, 
            "cooper_pool_boiling_htc",
            cooper_pool_boiling_htc(
                t([0.05, 0.2, 0.5]),
                t([0.5, 1.0, 2.0]),
                t([18.0, 44.0, 100.0]),
                t([1.0e4, 3.0e4, 6.0e4])
            )
        );
        c!(out, ty, i, 
            "chen_enhancement_factor",
            chen_enhancement_factor(t([0.5, 2.0, 8.0]))
        );
        c!(out, ty, i, 
            "chen_suppression_factor",
            chen_suppression_factor(t([5.0e4, 2.0e5, 8.0e5]))
        );
        c!(out, ty, i, 
            "nusselt_vertical_condensation_htc",
            nusselt_vertical_condensation_htc(
                p.ph.rho_liquid(),
                p.ph.rho_gas(),
                p.ph.mu_liquid(),
                t([0.6, 0.12, 0.09]),
                t([2.2e6, 3.5e5, 2.0e5]),
                p.g,
                t([0.5, 1.0, 2.0]),
                t([5.0, 10.0, 20.0])
            )
        );
        c!(out, ty, i, 
            "shah_condensation_htc",
            shah_condensation_htc(t([800.0, 1500.0, 3000.0]), x, t([0.1, 0.3, 0.6]))
        );
}

#[rustfmt::skip]
fn group_1<T: Float>(ty: &str, out: &mut String, i: usize, p: &Pt<T>) {
    let f = T::from_f64;
    let t = |a: [f64; 3]| f(a[i]);
    let (ph, x) = (p.ph, p.x);
        c!(out, ty, i, "martinelli_parameter", martinelli_parameter(p.dp_l, p.dp_g));
        c!(out, ty, i, 
            "chisholm_liquid_multiplier",
            chisholm_liquid_multiplier(t([0.5, 1.5, 4.0]), t([5.0, 12.0, 20.0]))
        );
        c!(out, ty, i, 
            "chisholm_gas_multiplier",
            chisholm_gas_multiplier(t([0.5, 1.5, 4.0]), t([5.0, 12.0, 20.0]))
        );
        c!(out, ty, i, 
            "lockhart_martinelli_gradient",
            lockhart_martinelli_gradient(p.dp_l, p.dp_g, t([5.0, 12.0, 20.0]))
        );
        c!(out, ty, i, 
            "chisholm_b_coefficient",
            chisholm_b_coefficient(t([10.0, 40.0, 150.0]), p.mass_flux)
        );
        c!(out, ty, i, 
            "chisholm_b_multiplier",
            chisholm_b_multiplier(x, p.dp_l, p.dp_g, p.mass_flux)
        );
        c!(out, ty, i, 
            "chisholm_b_gradient",
            chisholm_b_gradient(x, p.dp_l, p.dp_g, p.mass_flux)
        );
        c!(out, ty, i, 
            "critical_pressure_ratio_leung",
            critical_pressure_ratio_leung(t([1.5, 5.0, 20.0]))
        );
        c!(out, ty, i, 
            "critical_mass_flux_leung",
            critical_mass_flux_leung(
                t([1.5, 5.0, 20.0]),
                t([1.0e6, 4.0e6, 9.0e6]),
                t([500.0, 300.0, 100.0])
            )
        );
        c!(out, ty, i, 
            "critical_slip_ratio_fauske",
            critical_slip_ratio_fauske(ph.rho_liquid(), ph.rho_gas())
        );
        c!(out, ty, i, 
            "critical_slip_ratio_moody",
            critical_slip_ratio_moody(ph.rho_liquid(), ph.rho_gas())
        );
        c!(out, ty, i, 
            "fitting_multiplier_homogeneous",
            fitting_multiplier_homogeneous(x, ph.rho_liquid(), ph.rho_gas())
        );
}

#[rustfmt::skip]
fn group_2<T: Float>(ty: &str, out: &mut String, i: usize, p: &Pt<T>) {
    let f = T::from_f64;
    let t = |a: [f64; 3]| f(a[i]);
    let (ph, x) = (p.ph, p.x);
        c!(out, ty, i, 
            "fitting_multiplier_chisholm",
            fitting_multiplier_chisholm(x, ph.rho_liquid(), ph.rho_gas(), t([1.0, 1.5, 2.0]))
        );
        c!(out, ty, i, 
            "drift_flux_quality",
            drift_flux_quality(
                p.alpha,
                ph,
                p.mass_flux,
                t([1.1, 1.2, 1.15]),
                t([0.1, 0.2, 0.3])
            )
        );
        c!(out, ty, i, 
            "total_superficial_velocity",
            total_superficial_velocity(x, ph, p.mass_flux)
        );
        c!(out, ty, i, 
            "superficial_gas_velocity",
            superficial_gas_velocity(x, ph, p.mass_flux)
        );
        c!(out, ty, i, 
            "superficial_liquid_velocity",
            superficial_liquid_velocity(x, ph, p.mass_flux)
        );
        c!(out, ty, i, 
            "equilibrium_quality",
            equilibrium_quality(
                t([1.2e6, 1.8e6, 2.4e6]),
                t([1.0e6, 1.0e6, 1.0e6]),
                t([2.7e6, 2.8e6, 2.9e6])
            )
        );
        c!(out, ty, i, "slip_quality", slip_quality(p.alpha, ph, p.slip));
        c!(out, ty, i, "slip_ratio", slip_ratio(x, p.alpha, ph));
        c!(out, ty, i, 
            "friedel_multiplier",
            friedel_multiplier(
                x,
                ph,
                p.sigma,
                p.mass_flux,
                p.d,
                t([0.02, 0.025, 0.03]),
                t([0.03, 0.035, 0.04]),
                p.g
            )
        );
        c!(out, ty, i, 
            "two_phase_froude_number",
            two_phase_froude_number(p.mass_flux, ph.rho_liquid(), p.d, p.g)
        );
        c!(out, ty, i, 
            "two_phase_weber_number",
            two_phase_weber_number(p.mass_flux, ph.rho_liquid(), p.d, p.sigma)
        );
        c!(out, ty, i, 
            "friction_gradient",
            friction_gradient(t([0.02, 0.025, 0.03]), p.mass_flux, p.d, ph.rho_liquid())
        );
}

#[rustfmt::skip]
fn group_3<T: Float>(ty: &str, out: &mut String, i: usize, p: &Pt<T>) {
    let f = T::from_f64;
    let t = |a: [f64; 3]| f(a[i]);
    let (ph, x) = (p.ph, p.x);
        c!(out, ty, i, 
            "muller_steinhagen_heck_gradient",
            muller_steinhagen_heck_gradient(x, p.dp_l, p.dp_g)
        );
        c!(out, ty, i, 
            "gronnerud_multiplier",
            gronnerud_multiplier(x, ph, p.mass_flux, p.d, p.g)
        );
        c!(out, ty, i, 
            "gronnerud_gradient",
            gronnerud_gradient(x, ph, p.dp_l, p.mass_flux, p.d, p.g)
        );
        c!(out, ty, i, "void_weighted_density", void_weighted_density(p.alpha, ph));
        c!(out, ty, i, "momentum_density", momentum_density(x, p.alpha, ph));
        c!(out, ty, i, 
            "acceleration_pressure_change",
            acceleration_pressure_change(
                p.mass_flux,
                x,
                p.alpha,
                ph,
                t([0.2, 0.5, 0.7]),
                t([0.5, 0.7, 0.9]),
                p.ph2
            )
        );
        c!(out, ty, i, 
            "homogeneous_acceleration_pressure_change",
            homogeneous_acceleration_pressure_change(p.mass_flux, x, ph, t([0.2, 0.5, 0.7]), p.ph2)
        );
        c!(out, ty, i, 
            "hydrostatic_gradient",
            hydrostatic_gradient(p.alpha, ph, p.g, t([1.0, 0.5, 0.0]))
        );
        c!(out, ty, i, "gas_velocity", gas_velocity(x, p.alpha, ph, p.mass_flux));
        c!(out, ty, i, 
            "liquid_velocity",
            liquid_velocity(x, p.alpha, ph, p.mass_flux)
        );
        c!(out, ty, i, 
            "drift_flux_void_fraction",
            drift_flux_void_fraction(x, ph, p.mass_flux, t([1.1, 1.2, 1.15]), t([0.1, 0.2, 0.3]))
        );
        c!(out, ty, i, 
            "rouhani_axelsson_void_fraction",
            rouhani_axelsson_void_fraction(x, ph, p.sigma, p.mass_flux, p.g)
        );
}

#[rustfmt::skip]
fn group_4<T: Float>(ty: &str, out: &mut String, i: usize, p: &Pt<T>) {
    let (ph, x) = (p.ph, p.x);
        c!(out, ty, i, 
            "gregory_scott_void_fraction",
            gregory_scott_void_fraction(x, ph)
        );
        c!(out, ty, i, 
            "nicklin_wilkes_davidson_void_fraction",
            nicklin_wilkes_davidson_void_fraction(x, ph, p.mass_flux, p.d, p.g)
        );
        c!(out, ty, i, 
            "dix_void_fraction",
            dix_void_fraction(x, ph, p.sigma, p.mass_flux, p.g)
        );
        c!(out, ty, i, 
            "rouhani_axelsson_2_void_fraction",
            rouhani_axelsson_2_void_fraction(x, ph, p.sigma, p.mass_flux, p.d, p.g)
        );
        c!(out, ty, i, "zivi_void_fraction", zivi_void_fraction(x, ph));
        c!(out, ty, i, "chisholm_void_fraction", chisholm_void_fraction(x, ph));
        c!(out, ty, i, "smith_void_fraction", smith_void_fraction(x, ph));
        c!(out, ty, i, "armand_void_fraction", armand_void_fraction(x, ph));
        c!(out, ty, i, 
            "lockhart_martinelli_void_fraction",
            lockhart_martinelli_void_fraction(x, ph)
        );
        c!(out, ty, i, "fauske_void_fraction", fauske_void_fraction(x, ph));
        c!(out, ty, i, "huq_loth_void_fraction", huq_loth_void_fraction(x, ph));
        c!(out, ty, i, "baroczy_void_fraction", baroczy_void_fraction(x, ph));
}

fn lines<T: Float>(ty: &str, out: &mut String) {
    for i in 0..3 {
        let p = point::<T>(i);
        let ph = p.ph;
        group_0(ty, out, i, &p);
        group_1(ty, out, i, &p);
        group_2(ty, out, i, &p);
        group_3(ty, out, i, &p);
        group_4(ty, out, i, &p);
        // Phases accessors are plain scalar functions too.
        row::<T>(out, ty, "Phases::rho_liquid", i, Ok(ph.rho_liquid()));
        row::<T>(out, ty, "Phases::rho_gas", i, Ok(ph.rho_gas()));
        row::<T>(out, ty, "Phases::mu_liquid", i, Ok(ph.mu_liquid()));
        row::<T>(out, ty, "Phases::mu_gas", i, Ok(ph.mu_gas()));
    }
}

/// The result lines of all plain scalar functions, f64 first, then f32.
pub(crate) fn result_lines() -> Vec<String> {
    let mut s = String::new();
    lines::<f64>("f64", &mut s);
    lines::<f32>("f32", &mut s);
    s.lines().map(str::to_owned).collect()
}
