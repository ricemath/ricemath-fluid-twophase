//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_twophase::boiling_condensation::*;
use ricemath_fluid_twophase::critical_fittings::*;
use ricemath_fluid_twophase::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    let first = call(good);
    assert!(first.is_ok(), "{name}: the good input fails: {first:?}");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// Builds the phases from four numbers and calls `f`.
fn with<R>(p: [f64; 4], f: impl FnOnce(Phases<f64>) -> Result<R, Error>) -> Result<R, Error> {
    Phases::new(p[0], p[1], p[2], p[3]).and_then(f)
}

#[test]
fn phases_and_basic() {
    sweeps! {
        // name(argument = good value, ...) => call;
        new(a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) => Phases::new(a, b, c, d).map(|p| {
            [p.rho_liquid(), p.rho_gas(), p.mu_liquid(), p.mu_gas()]
        });
        homogeneous_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| homogeneous_void_fraction(x, p));
        homogeneous_density(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| homogeneous_density(x, p));
        mcadams_viscosity(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| mcadams_viscosity(x, p));
        lockhart_martinelli_xtt(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| lockhart_martinelli_xtt(x, p));
        slip_void_fraction(x = 0.3, s = 2.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| slip_void_fraction(x, p, s));
    }
}

#[test]
fn void_fraction_correlations() {
    sweeps! {
        zivi_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| zivi_void_fraction(x, p));
        chisholm_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| chisholm_void_fraction(x, p));
        smith_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| smith_void_fraction(x, p));
        armand_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| armand_void_fraction(x, p));
        lockhart_martinelli_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| lockhart_martinelli_void_fraction(x, p));
        fauske_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| fauske_void_fraction(x, p));
        huq_loth_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| huq_loth_void_fraction(x, p));
        baroczy_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| baroczy_void_fraction(x, p));
        gregory_scott_void_fraction(x = 0.3, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| gregory_scott_void_fraction(x, p));
    }
}

#[test]
fn drift_flux() {
    sweeps! {
        drift_flux_void_fraction(x = 0.3, g = 300.0, c0 = 1.2, v = 0.2, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| drift_flux_void_fraction(x, p, g, c0, v));
        drift_flux_quality(alpha = 0.5, g = 300.0, c0 = 1.2, v = 0.2, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| drift_flux_quality(alpha, p, g, c0, v));
        rouhani_axelsson_void_fraction(x = 0.3, s = 0.07, g = 300.0, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| rouhani_axelsson_void_fraction(x, p, s, g, grav));
        dix_void_fraction(x = 0.3, s = 0.07, g = 300.0, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| dix_void_fraction(x, p, s, g, grav));
        nicklin_wilkes_davidson_void_fraction(x = 0.3, g = 300.0, dia = 0.02, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| nicklin_wilkes_davidson_void_fraction(x, p, g, dia, grav));
        rouhani_axelsson_2_void_fraction(x = 0.3, s = 0.07, g = 300.0, dia = 0.02, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| rouhani_axelsson_2_void_fraction(x, p, s, g, dia, grav));
    }
}

#[test]
fn flow_quantities() {
    sweeps! {
        total_superficial_velocity(x = 0.3, g = 300.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| total_superficial_velocity(x, p, g));
        superficial_gas_velocity(x = 0.3, g = 300.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| superficial_gas_velocity(x, p, g));
        superficial_liquid_velocity(x = 0.3, g = 300.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| superficial_liquid_velocity(x, p, g));
        equilibrium_quality(h = 200.0, hl = 100.0, hg = 300.0) => equilibrium_quality(h, hl, hg);
        slip_quality(alpha = 0.5, s = 2.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| slip_quality(alpha, p, s));
        slip_ratio(x = 0.3, alpha = 0.5, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| slip_ratio(x, alpha, p));
    }
}

#[test]
fn separated_flow() {
    sweeps! {
        void_weighted_density(alpha = 0.5, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| void_weighted_density(alpha, p));
        momentum_density(x = 0.3, alpha = 0.5, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| momentum_density(x, alpha, p));
        hydrostatic_gradient(alpha = 0.5, grav = 9.81, sin = 0.5, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| hydrostatic_gradient(alpha, p, grav, sin));
        gas_velocity(x = 0.3, alpha = 0.5, g = 300.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| gas_velocity(x, alpha, p, g));
        liquid_velocity(x = 0.3, alpha = 0.5, g = 300.0, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| liquid_velocity(x, alpha, p, g));
        homogeneous_acceleration_pressure_change(
            g = 300.0, xi = 0.1, xo = 0.3,
            a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5,
            a2 = 990.0, b2 = 1.1, c2 = 1.0e-3, d2 = 1.8e-5) =>
            with([a, b, c, d], |pi| {
                with([a2, b2, c2, d2], |po| homogeneous_acceleration_pressure_change(g, xi, pi, xo, po))
            });
        acceleration_pressure_change(
            g = 300.0, xi = 0.1, ai = 0.4, xo = 0.3, ao = 0.6,
            a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5,
            a2 = 990.0, b2 = 1.1, c2 = 1.0e-3, d2 = 1.8e-5) =>
            with([a, b, c, d], |pi| {
                with([a2, b2, c2, d2], |po| acceleration_pressure_change(g, xi, ai, pi, xo, ao, po))
            });
    }
}

#[test]
fn friction() {
    sweeps! {
        martinelli_parameter(a = 100.0, b = 400.0) => martinelli_parameter(a, b);
        chisholm_liquid_multiplier(m = 0.5, c = 20.0) => chisholm_liquid_multiplier(m, c);
        chisholm_gas_multiplier(m = 0.5, c = 20.0) => chisholm_gas_multiplier(m, c);
        lockhart_martinelli_gradient(a = 100.0, b = 400.0, c = 20.0) => lockhart_martinelli_gradient(a, b, c);
        chisholm_b_coefficient(gamma = 10.0, g = 300.0) => chisholm_b_coefficient(gamma, g);
        chisholm_b_multiplier(x = 0.3, a = 100.0, b = 400.0, g = 300.0) => chisholm_b_multiplier(x, a, b, g);
        chisholm_b_gradient(x = 0.3, a = 100.0, b = 400.0, g = 300.0) => chisholm_b_gradient(x, a, b, g);
        friedel_multiplier(x = 0.3, s = 0.07, g = 300.0, dia = 0.02, fl = 0.05, fg = 0.02, grav = 9.81,
            a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| friedel_multiplier(x, p, s, g, dia, fl, fg, grav));
        two_phase_froude_number(g = 300.0, rho = 10.0, dia = 0.02, grav = 9.81) =>
            two_phase_froude_number(g, rho, dia, grav);
        two_phase_weber_number(g = 300.0, rho = 10.0, dia = 0.02, s = 0.07) =>
            two_phase_weber_number(g, rho, dia, s);
        friction_gradient(f = 0.02, g = 300.0, dia = 0.02, rho = 10.0) => friction_gradient(f, g, dia, rho);
        muller_steinhagen_heck_gradient(x = 0.3, a = 100.0, b = 400.0) => muller_steinhagen_heck_gradient(x, a, b);
        gronnerud_multiplier(x = 0.3, g = 300.0, dia = 0.02, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| gronnerud_multiplier(x, p, g, dia, grav));
        gronnerud_gradient(x = 0.3, dpl = 100.0, g = 300.0, dia = 0.02, grav = 9.81, a = 1000.0, b = 1.0, c = 1.0e-3, d = 1.8e-5) =>
            with([a, b, c, d], |p| gronnerud_gradient(x, p, dpl, g, dia, grav));
    }
}

#[test]
fn boiling_condensation_and_critical() {
    sweeps! {
        thom_void_fraction(x = 0.3, gamma = 5.0) => thom_void_fraction(x, gamma);
        thom_boiling_superheat(q = 1.0e5, p = 1.0e6) => thom_boiling_superheat(q, p);
        cooper_pool_boiling_htc(pr = 0.1, ra = 1.0, m = 18.0, q = 1.0e5) => cooper_pool_boiling_htc(pr, ra, m, q);
        chen_enhancement_factor(xtt = 0.5) => chen_enhancement_factor(xtt);
        chen_suppression_factor(re = 1.0e4) => chen_suppression_factor(re);
        nusselt_vertical_condensation_htc(rl = 1000.0, rg = 1.0, mu = 1.0e-3, k = 0.6, h = 2.0e6, g = 9.81, l = 1.0, dt = 10.0) =>
            nusselt_vertical_condensation_htc(rl, rg, mu, k, h, g, l, dt);
        shah_condensation_htc(h = 1000.0, x = 0.3, pr = 0.1) => shah_condensation_htc(h, x, pr);
        critical_pressure_ratio_leung(w = 5.0) => critical_pressure_ratio_leung(w);
        critical_mass_flux_leung(w = 5.0, p = 1.0e6, rho = 500.0) => critical_mass_flux_leung(w, p, rho);
        critical_slip_ratio_fauske(rl = 1000.0, rg = 1.0) => critical_slip_ratio_fauske(rl, rg);
        critical_slip_ratio_moody(rl = 1000.0, rg = 1.0) => critical_slip_ratio_moody(rl, rg);
        fitting_multiplier_homogeneous(x = 0.3, rl = 1000.0, rg = 1.0) => fitting_multiplier_homogeneous(x, rl, rg);
        fitting_multiplier_chisholm(x = 0.3, rl = 1000.0, rg = 1.0, b = 0.5) => fitting_multiplier_chisholm(x, rl, rg, b);
    }
}

#[test]
fn batch_lists_of_wrong_length_and_empty() {
    let p = Phases::new(1000.0_f64, 1.0, 1.0e-3, 1.8e-5).unwrap();
    let ok = Ok(0.0);
    for len in [0_usize, 1, 3] {
        let x = vec![0.3_f64; len];
        let slip = vec![2.0_f64; len];
        for out_len in [0_usize, 1, 2, 4] {
            let mut out = vec![ok; out_len];
            let name = "homogeneous_void_fraction_batch";
            run(name, &[], || {
                homogeneous_void_fraction_batch(&x, p, &mut out)
            });
            run("homogeneous_density_batch", &[], || {
                homogeneous_density_batch(&x, p, &mut out)
            });
            run("mcadams_viscosity_batch", &[], || {
                mcadams_viscosity_batch(&x, p, &mut out)
            });
            run("slip_void_fraction_batch", &[], || {
                slip_void_fraction_batch(&x, p, &slip, &mut out)
            });
            let mut short = vec![2.0_f64; len.saturating_add(1)];
            short.truncate(len + 1);
            run("slip_void_fraction_batch", &[], || {
                slip_void_fraction_batch(&x, p, &short, &mut out)
            });
        }
    }
}

// not here: batch_kernel: it takes no numbers and gives a text naming the kernel.
// not here: error_kind: gives a code of an Error value; it takes no number.
// not here: error_kind_name: gives the text of a code of an Error value; it takes a whole number code only.
// not here: note_text: gives the text of a note code; it takes a whole number code only.
// not here: phases_new: the C form of `Phases::new`, swept in the test of `new`.
// not here: version: gives the text of the version; it takes no argument.
