//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fluid_twophase::boiling_condensation::*;
use ricemath_fluid_twophase::critical_fittings::*;
use ricemath_fluid_twophase::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Phases with a liquid 100 to 1000 times denser than the gas.
const PHASES: [(f64, f64); 4] = [
    (500.0, 1000.0),
    (1.0, 5.0),
    (1.0e-4, 1.0e-3),
    (1.0e-5, 5.0e-5),
];

fn phases(a: [f64; 4]) -> Phases<f64> {
    Phases::new(a[0], a[1], a[2], a[3]).unwrap()
}

#[test]
fn basic_density_is_the_void_weighted_mean() {
    // Identity: density = alpha rho_gas + (1 - alpha) rho_liquid, with the homogeneous void fraction.
    law(
        1,
        [(0.01, 0.99), PHASES[0], PHASES[1], PHASES[2], PHASES[3]],
        |[x, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            let alpha = homogeneous_void_fraction(x, p).unwrap();
            let mixed = void_weighted_density(alpha, p).unwrap();
            close("density", mixed, homogeneous_density(x, p).unwrap(), 1e-12);
            // A slip of 1 is the homogeneous model.
            close(
                "slip 1",
                slip_void_fraction(x, p, 1.0).unwrap(),
                alpha,
                1e-12,
            );
        },
    );
}

#[test]
fn slip_void_fraction_and_slip_quality_are_inverse_functions() {
    law(
        2,
        [
            (0.01, 0.99),
            (1.0, 8.0),
            PHASES[0],
            PHASES[1],
            PHASES[2],
            PHASES[3],
        ],
        |[x, s, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            let alpha = slip_void_fraction(x, p, s).unwrap();
            close("quality", slip_quality(alpha, p, s).unwrap(), x, 1e-9);
            close("slip", slip_ratio(x, alpha, p).unwrap(), s, 1e-9);
        },
    );
}

#[test]
fn void_fraction_correlations_stay_in_range_and_rise_with_quality() {
    law(
        3,
        [(0.02, 0.5), PHASES[0], PHASES[1], PHASES[2], PHASES[3]],
        |[x, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            let higher = x + 0.4;
            for f in [
                zivi_void_fraction,
                chisholm_void_fraction,
                smith_void_fraction,
                armand_void_fraction,
                lockhart_martinelli_void_fraction,
                fauske_void_fraction,
                huq_loth_void_fraction,
                baroczy_void_fraction,
                gregory_scott_void_fraction,
            ] {
                let low = f(x, p).unwrap();
                let high = f(higher, p).unwrap();
                assert!(
                    (0.0..=1.0).contains(&low) && (0.0..=1.0).contains(&high),
                    "range {low} {high}"
                );
                assert!(low <= high, "order: {low} > {high} at x = {x}");
            }
        },
    );
}

#[test]
fn drift_flux_quality_inverts_the_void_fraction() {
    law(
        4,
        [
            (0.05, 0.9),
            (100.0, 600.0),
            (1.0, 1.4),
            (0.0, 0.5),
            PHASES[0],
            PHASES[1],
            PHASES[2],
            PHASES[3],
        ],
        |[x, g, c0, v, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            let alpha = drift_flux_void_fraction(x, p, g, c0, v).unwrap();
            close(
                "quality",
                drift_flux_quality(alpha, p, g, c0, v).unwrap(),
                x,
                1e-9,
            );
        },
    );
}

#[test]
fn superficial_velocities_add_up_and_phase_velocities_carry_the_mass() {
    law(
        5,
        [
            (0.01, 0.99),
            (0.05, 0.95),
            (50.0, 800.0),
            PHASES[0],
            PHASES[1],
            PHASES[2],
            PHASES[3],
        ],
        |[x, alpha, g, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            let total = total_superficial_velocity(x, p, g).unwrap();
            let sum = superficial_gas_velocity(x, p, g).unwrap()
                + superficial_liquid_velocity(x, p, g).unwrap();
            close("total", total, sum, 1e-12);
            // Mass flow of the gas: x G = alpha rho_gas u_gas.
            close(
                "gas",
                alpha * b * gas_velocity(x, alpha, p, g).unwrap(),
                x * g,
                1e-12,
            );
            close(
                "liquid",
                (1.0 - alpha) * a * liquid_velocity(x, alpha, p, g).unwrap(),
                (1.0 - x) * g,
                1e-12,
            );
        },
    );
}

#[test]
fn separated_flow_has_the_scale_and_symmetry_laws() {
    law(
        6,
        [
            (0.01, 0.4),
            (0.5, 0.9),
            (50.0, 800.0),
            PHASES[0],
            PHASES[1],
            PHASES[2],
            PHASES[3],
        ],
        |[x, y, g, a, b, c, d]| {
            let p = phases([a, b, c, d]);
            // The pressure change is quadratic in the mass flux and changes its sign with the direction.
            let up = homogeneous_acceleration_pressure_change(g, x, p, y, p).unwrap();
            let double = homogeneous_acceleration_pressure_change(2.0 * g, x, p, y, p).unwrap();
            close("scale", double, 4.0 * up, 1e-12);
            let down = homogeneous_acceleration_pressure_change(g, y, p, x, p).unwrap();
            close("symmetry", down, -up, 1e-12);
            // A vertical pipe with all liquid: the hydrostatic gradient is rho g.
            close(
                "hydrostatic",
                hydrostatic_gradient(0.0, p, 9.81, 1.0).unwrap(),
                a * 9.81,
                1e-12,
            );
        },
    );
}

#[test]
fn chisholm_multipliers_obey_the_martinelli_identity() {
    // phi_g^2 = X^2 phi_l^2 for the same constant C, and the gradient is dp_l phi_l^2.
    law(
        7,
        [(1.0, 1.0e3), (1.0, 1.0e3), (5.0, 20.0)],
        |[dl, dg, cc]| {
            let m = martinelli_parameter(dl, dg).unwrap();
            close("martinelli", m * m, dl / dg, 1e-12);
            let pl = chisholm_liquid_multiplier(m, cc).unwrap();
            let pg = chisholm_gas_multiplier(m, cc).unwrap();
            close("identity", pg, m * m * pl, 1e-11);
            close(
                "gradient",
                lockhart_martinelli_gradient(dl, dg, cc).unwrap(),
                dl * pl,
                1e-11,
            );
            assert!(pl >= 1.0, "the liquid multiplier is below 1: {pl}");
        },
    );
}

#[test]
fn friedel_numbers_and_friction_follow_the_scale_law() {
    law(
        8,
        [
            (50.0, 800.0),
            (1.0, 100.0),
            (0.005, 0.1),
            (0.005, 0.05),
            (0.01, 0.1),
        ],
        |[g, rho, dia, sigma, f]| {
            close(
                "froude",
                two_phase_froude_number(2.0 * g, rho, dia, 9.81).unwrap(),
                4.0 * two_phase_froude_number(g, rho, dia, 9.81).unwrap(),
                1e-12,
            );
            close(
                "weber",
                two_phase_weber_number(2.0 * g, rho, dia, sigma).unwrap(),
                4.0 * two_phase_weber_number(g, rho, dia, sigma).unwrap(),
                1e-12,
            );
            close(
                "friction",
                friction_gradient(f, 2.0 * g, dia, rho).unwrap(),
                4.0 * friction_gradient(f, g, dia, rho).unwrap(),
                1e-12,
            );
        },
    );
}

#[test]
fn muller_steinhagen_heck_has_the_end_values_and_the_scale_law() {
    // The gas-only gradient is the larger one (dg = ratio dl), where the correlation is positive.
    law(
        9,
        [(0.0, 1.0), (1.0, 1.0e3), (1.0, 100.0), (0.5, 20.0)],
        |[x, dl, ratio, k]| {
            let dg = dl * ratio;
            close(
                "liquid end",
                muller_steinhagen_heck_gradient(0.0, dl, dg).unwrap(),
                dl,
                1e-12,
            );
            close(
                "gas end",
                muller_steinhagen_heck_gradient(1.0, dl, dg).unwrap(),
                dg,
                1e-12,
            );
            let base = muller_steinhagen_heck_gradient(x, dl, dg).unwrap();
            close(
                "scale",
                muller_steinhagen_heck_gradient(x, k * dl, k * dg).unwrap(),
                k * base,
                1e-12,
            );
        },
    );
}

#[test]
fn boiling_and_condensation_stay_in_range_and_rise_with_the_flux() {
    law(
        10,
        [(0.01, 0.9), (1.0, 20.0), (1.0e4, 1.0e6), (1.0e5, 1.0e7)],
        |[x, gamma, q, p]| {
            let alpha = thom_void_fraction(x, gamma).unwrap();
            assert!((0.0..=1.0).contains(&alpha), "void fraction {alpha}");
            let low = thom_boiling_superheat(q, p).unwrap();
            let high = thom_boiling_superheat(2.0 * q, p).unwrap();
            assert!(low < high, "superheat: {low} >= {high}");
            let h1 = cooper_pool_boiling_htc(0.1, 1.0, 18.0, q).unwrap();
            let h2 = cooper_pool_boiling_htc(0.1, 1.0, 18.0, 2.0 * q).unwrap();
            assert!(h1 < h2, "cooper: {h1} >= {h2}");
            let s1 = chen_suppression_factor(1.0e4).unwrap();
            let s2 = chen_suppression_factor(1.0e5).unwrap();
            assert!(s2 < s1 && s1 <= 1.0, "suppression: {s1} {s2}");
        },
    );
}

#[test]
fn critical_flow_fittings_have_ordered_ratios() {
    law(
        11,
        [(0.0, 1.0), (500.0, 1000.0), (1.0, 5.0), (1.0, 20.0)],
        |[x, rl, rg, w]| {
            let ratio = critical_pressure_ratio_leung(w).unwrap();
            assert!(ratio > 0.0 && ratio < 1.0, "pressure ratio {ratio}");
            let moody = critical_slip_ratio_moody(rl, rg).unwrap();
            let fauske = critical_slip_ratio_fauske(rl, rg).unwrap();
            assert!(
                moody >= 1.0 && fauske >= moody,
                "slip ratios {moody} {fauske}"
            );
            close(
                "homogeneous end",
                fitting_multiplier_homogeneous(0.0, rl, rg).unwrap(),
                1.0,
                1e-12,
            );
            let _ = x;
        },
    );
}
