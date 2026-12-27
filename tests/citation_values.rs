//! Numeric checks of the derivations and definitions in `docs/methods/`: each test calculates the
//! value from the starting equations of the derivation with plain `f64` arithmetic, not from a
//! fixture and not through the code under test.

use ricemath_fluid_twophase::boiling_condensation::nusselt_vertical_condensation_htc;
use ricemath_fluid_twophase::chisholm::{
    chisholm_gas_multiplier, chisholm_liquid_multiplier, lockhart_martinelli_gradient,
};
use ricemath_fluid_twophase::critical_fittings::{
    critical_mass_flux_leung, critical_pressure_ratio_leung, critical_slip_ratio_fauske,
    critical_slip_ratio_moody,
};
use ricemath_fluid_twophase::void_drift::drift_flux_void_fraction;
use ricemath_fluid_twophase::void_slip::{
    SMITH_K, fauske_void_fraction, smith_void_fraction, zivi_void_fraction,
};
use ricemath_fluid_twophase::{Phases, mcadams_viscosity};

const RHO_LIQUID: f64 = 800.0;
const RHO_GAS: f64 = 5.0;
const MU_LIQUID: f64 = 2.0e-4;
const MU_GAS: f64 = 1.0e-5;

fn phases() -> Phases<f64> {
    Phases::new(RHO_LIQUID, RHO_GAS, MU_LIQUID, MU_GAS).expect("valid phases")
}

fn close(a: f64, b: f64, rel: f64) {
    assert!(
        (a - b).abs() <= rel * b.abs(),
        "{a} differs from {b} by more than {rel} relative"
    );
}

/// Momentum flux factor `v_m(S)` of the Fauske derivation.
fn v_m(x: f64, s: f64) -> f64 {
    let (vg, vl) = (1.0 / RHO_GAS, 1.0 / RHO_LIQUID);
    (1.0 / s) * (1.0 + x * (s - 1.0)) * (x * vg + (1.0 - x) * s * vl)
}

/// Kinetic energy factor `v_e^2(S)` of the Moody derivation.
fn v_e2(x: f64, s: f64) -> f64 {
    let (vg, vl) = (1.0 / RHO_GAS, 1.0 / RHO_LIQUID);
    (x * vg + (1.0 - x) * s * vl).powi(2) * (x + (1.0 - x) / (s * s))
}

fn slip_alpha(x: f64, s: f64) -> f64 {
    let (vg, vl) = (1.0 / RHO_GAS, 1.0 / RHO_LIQUID);
    x * vg / (x * vg + (1.0 - x) * s * vl)
}

#[test]
fn fauske_slip_is_stationary_point_of_momentum_flux() {
    let s = critical_slip_ratio_fauske(RHO_LIQUID, RHO_GAS).unwrap();
    close(s, (RHO_LIQUID / RHO_GAS).sqrt(), 1e-14);
    for x in [0.05, 0.3, 0.8] {
        let h = 1e-5 * s;
        let d = (v_m(x, s + h) - v_m(x, s - h)) / (2.0 * h);
        // scale: the derivative far from the minimum
        let scale = (v_m(x, 2.0 * s) - v_m(x, s)) / s;
        assert!(d.abs() < 1e-6 * scale.abs(), "x={x}: derivative {d}");
        assert!(v_m(x, 1.1 * s) > v_m(x, s) && v_m(x, 0.9 * s) > v_m(x, s));
        close(
            fauske_void_fraction(x, phases()).unwrap(),
            slip_alpha(x, s),
            1e-12,
        );
    }
}

#[test]
fn moody_slip_is_stationary_point_of_energy_flux() {
    let s = critical_slip_ratio_moody(RHO_LIQUID, RHO_GAS).unwrap();
    close(s, (RHO_LIQUID / RHO_GAS).powf(1.0 / 3.0), 1e-13);
    for x in [0.05, 0.3, 0.8] {
        let h = 1e-5 * s;
        let d = (v_e2(x, s + h) - v_e2(x, s - h)) / (2.0 * h);
        let scale = (v_e2(x, 2.0 * s) - v_e2(x, s)) / s;
        assert!(d.abs() < 1e-6 * scale.abs(), "x={x}: derivative {d}");
        assert!(v_e2(x, 1.1 * s) > v_e2(x, s) && v_e2(x, 0.9 * s) > v_e2(x, s));
        close(
            zivi_void_fraction(x, phases()).unwrap(),
            slip_alpha(x, s),
            1e-12,
        );
    }
}

#[test]
fn smith_void_fraction_from_core_areas() {
    let k = SMITH_K;
    for x in [0.1, 0.5, 0.9] {
        let q = k * (1.0 - x);
        let r = RHO_LIQUID / RHO_GAS;
        let rho_m = (x + q) / (x / RHO_GAS + q / RHO_LIQUID);
        let ratio = (RHO_LIQUID / rho_m).sqrt(); // u_m / u_l from equal dynamic pressure
        let u_l = 1.0;
        let u_m = ratio * u_l;
        let gas = x / (RHO_GAS * u_m);
        let liquid = q / (RHO_LIQUID * u_m) + (1.0 - x - q) / (RHO_LIQUID * u_l);
        let alpha = gas / (gas + liquid);
        close(ratio, ((x * r + q) / (x + q)).sqrt(), 1e-13);
        close(smith_void_fraction(x, phases()).unwrap(), alpha, 1e-12);
    }
}

#[test]
fn drift_flux_void_fraction_from_definition() {
    let (x, g, c0, vgj) = (0.2, 300.0, 1.13, 0.25);
    let j = g * (x / RHO_GAS + (1.0 - x) / RHO_LIQUID);
    let jg = g * x / RHO_GAS;
    let alpha = jg / (c0 * j + vgj);
    close(
        drift_flux_void_fraction(x, phases(), g, c0, vgj).unwrap(),
        alpha,
        1e-12,
    );
}

#[test]
fn leung_root_satisfies_energy_and_choking_equations() {
    for w in [0.3_f64, 1.0, 2.5, 8.0] {
        let r = critical_pressure_ratio_leung(w).unwrap();
        assert!(r > 0.0 && r < 1.0);
        // energy equation divided by p0 v0, times 2 w
        let lhs = (w + (1.0 - w) * r).powi(2);
        let rhs = 2.0 * w * ((1.0 - w) * (1.0 - r) - w * r.ln());
        close(lhs, rhs, 1e-9);
        let (p0, rho0) = (2.0e6, 400.0);
        let g = critical_mass_flux_leung(w, p0, rho0).unwrap();
        close(g, r * (p0 * rho0 / w).sqrt(), 1e-13);
        // G^2 = -dp/dv at the choke, with v/v0 = w (p0/p - 1) + 1
        let v0 = 1.0 / rho0;
        let v = |p: f64| v0 * (w * (p0 / p - 1.0) + 1.0);
        let p = r * p0;
        let h = 1e-6 * p;
        let dp_dv = (2.0 * h) / (v(p + h) - v(p - h));
        close(g * g, -dp_dv, 1e-6);
    }
}

#[test]
fn nusselt_mean_coefficient_from_film_thickness() {
    let (rl, rg, mu, k, hfg, g, len, dt): (f64, f64, f64, f64, f64, f64, f64, f64) =
        (950.0, 0.6, 2.8e-4, 0.68, 2.257e6, 9.80665, 0.5, 12.0);
    let d = (4.0 * mu * k * dt * len / (rl * (rl - rg) * g * hfg)).powf(0.25);
    let mean = 4.0 / 3.0 * k / d;
    let h = nusselt_vertical_condensation_htc(rl, rg, mu, k, hfg, g, len, dt).unwrap();
    // the code uses 0.943 for (4/3)/4^(1/4) = 0.94281
    close(h, mean, 3e-4);
}

#[test]
fn chisholm_family_and_mixing_rule() {
    let (dpl, dpg, c) = (1200.0_f64, 300.0_f64, 12.0_f64);
    let dp = dpl + c * (dpl * dpg).sqrt() + dpg;
    let x = (dpl / dpg).sqrt();
    close(
        lockhart_martinelli_gradient(dpl, dpg, c).unwrap(),
        dp,
        1e-13,
    );
    close(chisholm_liquid_multiplier(x, c).unwrap(), dp / dpl, 1e-13);
    close(chisholm_gas_multiplier(x, c).unwrap(), dp / dpg, 1e-13);
    close(
        lockhart_martinelli_gradient(dpl, dpg, 0.0).unwrap(),
        dpl + dpg,
        1e-14,
    );

    let xq = 0.35;
    let inv = xq / MU_GAS + (1.0 - xq) / MU_LIQUID;
    close(mcadams_viscosity(xq, phases()).unwrap(), 1.0 / inv, 1e-13);
    close(mcadams_viscosity(0.0, phases()).unwrap(), MU_LIQUID, 1e-13);
    close(mcadams_viscosity(1.0, phases()).unwrap(), MU_GAS, 1e-13);
}
