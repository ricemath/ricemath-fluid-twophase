//! Shared by `plain_api_unchanged.rs` and `plain_api_write.rs`: reads the public signatures from
//! the sources, and makes the result lines of the plain scalar functions.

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
use std::fmt::Write as _;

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

/// One line per function of the C header: `capi <declaration>`.
pub(crate) fn header_functions() -> Vec<String> {
    let text = std::fs::read_to_string("capi/include/ricemath_fluidtwophase.h").unwrap();
    let mut out = Vec::new();
    for stmt in text.split(';') {
        let tail = stmt.rsplit("*/").next().unwrap_or("");
        let s = squash(tail);
        if s.contains("rm_fluidtwophase_") && s.contains('(') && !s.starts_with("typedef") && !s.starts_with('*') {
            out.push(format!("capi {s}"));
        }
    }
    out
}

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

fn lines<T: Float>(ty: &str, out: &mut String) {
    let f = T::from_f64;
    for i in 0..3 {
        let p = point::<T>(i);
        let (ph, x) = (p.ph, p.x);
        let t = |a: [f64; 3]| f(a[i]);
        macro_rules! c {
            ($n:literal, $e:expr) => {
                row(out, ty, $n, i, $e)
            };
        }
        c!("slip_void_fraction", basic::slip_void_fraction(x, ph, p.slip));
        c!("homogeneous_void_fraction", basic::homogeneous_void_fraction(x, ph));
        c!("homogeneous_density", basic::homogeneous_density(x, ph));
        c!("mcadams_viscosity", basic::mcadams_viscosity(x, ph));
        c!("lockhart_martinelli_xtt", basic::lockhart_martinelli_xtt(x, ph));
        c!("thom_void_fraction", thom_void_fraction(x, t([0.9, 0.8, 0.7])));
        c!("thom_boiling_superheat", thom_boiling_superheat(t([2.0e5, 5.0e5, 8.0e5]), t([3.0e6, 7.0e6, 1.2e7])));
        c!("cooper_pool_boiling_htc", cooper_pool_boiling_htc(t([0.05, 0.2, 0.5]), t([0.5, 1.0, 2.0]), t([18.0, 44.0, 100.0]), t([1.0e4, 3.0e4, 6.0e4])));
        c!("chen_enhancement_factor", chen_enhancement_factor(t([0.5, 2.0, 8.0])));
        c!("chen_suppression_factor", chen_suppression_factor(t([5.0e4, 2.0e5, 8.0e5])));
        c!("nusselt_vertical_condensation_htc", nusselt_vertical_condensation_htc(p.ph.rho_liquid(), p.ph.rho_gas(), p.ph.mu_liquid(), t([0.6, 0.12, 0.09]), t([2.2e6, 3.5e5, 2.0e5]), p.g, t([0.5, 1.0, 2.0]), t([5.0, 10.0, 20.0])));
        c!("shah_condensation_htc", shah_condensation_htc(t([800.0, 1500.0, 3000.0]), x, t([0.1, 0.3, 0.6])));
        c!("martinelli_parameter", martinelli_parameter(p.dp_l, p.dp_g));
        c!("chisholm_liquid_multiplier", chisholm_liquid_multiplier(t([0.5, 1.5, 4.0]), t([5.0, 12.0, 20.0])));
        c!("chisholm_gas_multiplier", chisholm_gas_multiplier(t([0.5, 1.5, 4.0]), t([5.0, 12.0, 20.0])));
        c!("lockhart_martinelli_gradient", lockhart_martinelli_gradient(p.dp_l, p.dp_g, t([5.0, 12.0, 20.0])));
        c!("chisholm_b_coefficient", chisholm_b_coefficient(t([10.0, 40.0, 150.0]), p.mass_flux));
        c!("chisholm_b_multiplier", chisholm_b_multiplier(x, p.dp_l, p.dp_g, p.mass_flux));
        c!("chisholm_b_gradient", chisholm_b_gradient(x, p.dp_l, p.dp_g, p.mass_flux));
        c!("critical_pressure_ratio_leung", critical_pressure_ratio_leung(t([1.5, 5.0, 20.0])));
        c!("critical_mass_flux_leung", critical_mass_flux_leung(t([1.5, 5.0, 20.0]), t([1.0e6, 4.0e6, 9.0e6]), t([500.0, 300.0, 100.0])));
        c!("critical_slip_ratio_fauske", critical_slip_ratio_fauske(ph.rho_liquid(), ph.rho_gas()));
        c!("critical_slip_ratio_moody", critical_slip_ratio_moody(ph.rho_liquid(), ph.rho_gas()));
        c!("fitting_multiplier_homogeneous", fitting_multiplier_homogeneous(x, ph.rho_liquid(), ph.rho_gas()));
        c!("fitting_multiplier_chisholm", fitting_multiplier_chisholm(x, ph.rho_liquid(), ph.rho_gas(), t([1.0, 1.5, 2.0])));
        c!("drift_flux_quality", drift_flux_quality(p.alpha, ph, p.mass_flux, t([1.1, 1.2, 1.15]), t([0.1, 0.2, 0.3])));
        c!("total_superficial_velocity", total_superficial_velocity(x, ph, p.mass_flux));
        c!("superficial_gas_velocity", superficial_gas_velocity(x, ph, p.mass_flux));
        c!("superficial_liquid_velocity", superficial_liquid_velocity(x, ph, p.mass_flux));
        c!("equilibrium_quality", equilibrium_quality(t([1.2e6, 1.8e6, 2.4e6]), t([1.0e6, 1.0e6, 1.0e6]), t([2.7e6, 2.8e6, 2.9e6])));
        c!("slip_quality", slip_quality(p.alpha, ph, p.slip));
        c!("slip_ratio", slip_ratio(x, p.alpha, ph));
        c!("friedel_multiplier", friedel_multiplier(x, ph, p.sigma, p.mass_flux, p.d, t([0.02, 0.025, 0.03]), t([0.03, 0.035, 0.04]), p.g));
        c!("two_phase_froude_number", two_phase_froude_number(p.mass_flux, ph.rho_liquid(), p.d, p.g));
        c!("two_phase_weber_number", two_phase_weber_number(p.mass_flux, ph.rho_liquid(), p.d, p.sigma));
        c!("friction_gradient", friction_gradient(t([0.02, 0.025, 0.03]), p.mass_flux, p.d, ph.rho_liquid()));
        c!("muller_steinhagen_heck_gradient", muller_steinhagen_heck_gradient(x, p.dp_l, p.dp_g));
        c!("gronnerud_multiplier", gronnerud_multiplier(x, ph, p.mass_flux, p.d, p.g));
        c!("gronnerud_gradient", gronnerud_gradient(x, ph, p.dp_l, p.mass_flux, p.d, p.g));
        c!("void_weighted_density", void_weighted_density(p.alpha, ph));
        c!("momentum_density", momentum_density(x, p.alpha, ph));
        c!("acceleration_pressure_change", acceleration_pressure_change(p.mass_flux, x, p.alpha, ph, t([0.2, 0.5, 0.7]), t([0.5, 0.7, 0.9]), p.ph2));
        c!("homogeneous_acceleration_pressure_change", homogeneous_acceleration_pressure_change(p.mass_flux, x, ph, t([0.2, 0.5, 0.7]), p.ph2));
        c!("hydrostatic_gradient", hydrostatic_gradient(p.alpha, ph, p.g, t([1.0, 0.5, 0.0])));
        c!("gas_velocity", gas_velocity(x, p.alpha, ph, p.mass_flux));
        c!("liquid_velocity", liquid_velocity(x, p.alpha, ph, p.mass_flux));
        c!("drift_flux_void_fraction", drift_flux_void_fraction(x, ph, p.mass_flux, t([1.1, 1.2, 1.15]), t([0.1, 0.2, 0.3])));
        c!("rouhani_axelsson_void_fraction", rouhani_axelsson_void_fraction(x, ph, p.sigma, p.mass_flux, p.g));
        c!("gregory_scott_void_fraction", gregory_scott_void_fraction(x, ph));
        c!("nicklin_wilkes_davidson_void_fraction", nicklin_wilkes_davidson_void_fraction(x, ph, p.mass_flux, p.d, p.g));
        c!("dix_void_fraction", dix_void_fraction(x, ph, p.sigma, p.mass_flux, p.g));
        c!("rouhani_axelsson_2_void_fraction", rouhani_axelsson_2_void_fraction(x, ph, p.sigma, p.mass_flux, p.d, p.g));
        c!("zivi_void_fraction", zivi_void_fraction(x, ph));
        c!("chisholm_void_fraction", chisholm_void_fraction(x, ph));
        c!("smith_void_fraction", smith_void_fraction(x, ph));
        c!("armand_void_fraction", armand_void_fraction(x, ph));
        c!("lockhart_martinelli_void_fraction", lockhart_martinelli_void_fraction(x, ph));
        c!("fauske_void_fraction", fauske_void_fraction(x, ph));
        c!("huq_loth_void_fraction", huq_loth_void_fraction(x, ph));
        c!("baroczy_void_fraction", baroczy_void_fraction(x, ph));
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
