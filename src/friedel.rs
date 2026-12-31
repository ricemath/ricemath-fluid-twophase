//! Friedel's two-phase multiplier of the liquid-only frictional gradient, and the Froude and
//! Weber numbers of the homogeneous mixture that it uses.
//!
//! Row `FRIEDEL-MULTIPLIER`. Spec: `spec/friedel.yaml`; tests: `tests/friedel.rs`.
//!
//! Public signatures (the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn friedel_multiplier<T: Float>(x: T, phases: Phases<T>, sigma: T, mass_flux: T, diameter: T, f_liquid_only: T, f_gas_only: T, g: T) -> Result<T, Error>
//! pub fn two_phase_froude_number<T: Float>(mass_flux: T, density: T, diameter: T, g: T) -> Result<T, Error>
//! pub fn two_phase_weber_number<T: Float>(mass_flux: T, density: T, diameter: T, sigma: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `f_liquid_only` and `f_gas_only` are the friction factors of the whole flow as liquid and as gas (both
//! Darcy or both Fanning: only their ratio is used; the caller computes them, for example
//! with a friction factor crate). The two-phase gradient is `phi_lo^2 * dp_liquid_only`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `friedel_multiplier`:
//! `check_fraction("x", x, false)`, then `check_positive` of `"sigma"`, `"mass_flux"`,
//! `"diameter"`, `"f_liquid_only"`, `"f_gas_only"`, `"g"`; the Froude and Weber numbers:
//! `check_non_negative("mass_flux", ..)`, then `check_positive` of the other three. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`, `r = rho_l / rho_g` and
//! `rho_h = crate::basic::homogeneous_density(x, phases)?`:
//!
//! ```text
//! E   = w * w + x * x * (r * (f_gas_only / f_liquid_only))
//! F   = x.powf(0.78) * w.powf(0.224)
//! H   = r.powf(0.91) * (mu_g / mu_l).powf(0.19) * ((mu_l - mu_g) / mu_l).powf(0.7)
//! Fr  = v * v / (g * diameter)        with v = mass_flux / density   (density = rho_h)
//! We  = mass_flux * (mass_flux / density) * diameter / sigma         (density = rho_h)
//! phi_lo^2 = E + 3.24 * F * H / (Fr.powf(0.045) * We.powf(0.035))
//! ```
//!
//! The factor `1 - mu_g / mu_l` of the published form is computed as `(mu_l - mu_g) / mu_l`
//! (exact subtraction when the viscosities are near; `tests/replay_guard.rs` proves that the
//! fixture rows reject the published form). `Phases` has `mu_g <= mu_l`, so `H >= 0`. The
//! coefficients are the commonly quoted ones; `fluids` 1.3.1 gives values about 0.3 % away
//! for its `Friedel` function (its source was not read; `PLAN.md` design point C8): route X of
//! this module is numpy of the form above.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::phases::Phases;

/// Estimates a factor for two-phase frictional pressure loss.
/// Use it to scale a liquid-only gradient for the whole mass flow with the Friedel method.
///
/// Friedel's liquid-only multiplier: `E + 3.24 F H / (Fr^0.045 We^0.035)`,
/// with `E`, `F`, `H` and the homogeneous mixture numbers defined in the module doc.
/// Friction factors must use the same convention (Darcy or Fanning).
///
/// `x` must be finite in `[0, 1]`; all scalar arguments after `phases` must be
/// finite and positive. Phase properties are checked by [`Phases::new`].
///
/// # Usage
///
/// Use it to scale the liquid-only gradient (whole flow as liquid):
/// `dp = phi_lo^2 * dp_liquid_only`. For phase-alone gradients use `lockhart_martinelli_gradient`.
/// Inputs: `x` in `[0, 1]`; all others finite and `> 0`, in one unit set: `sigma` (N/m),
/// `mass_flux` (kg/(m^2 s)), `diameter` (m), `g` (m/s^2); friction factors have no unit.
/// No correlation range is checked. A result too large for `f32` gives `NoValue`.
/// Common mistakes: one Darcy and one Fanning factor, or `sigma` in mN/m.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when it is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"sigma"`, `"mass_flux"`, `"diameter"`, `"f_liquid_only"`,
/// `"f_gas_only"` or `"g"` when it is not finite or is not greater than 0 (the first
/// invalid input in argument order is named);
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::friedel_multiplier;
/// let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
/// let result = friedel_multiplier(
///     0.0, phases, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665,
/// ).unwrap();
/// assert_eq!(result, 1.0);
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`](crate::muller_steinhagen_heck_gradient): another method with whole-flow gradients.
/// - [`lockhart_martinelli_gradient`](crate::lockhart_martinelli_gradient): uses phase-alone gradients.
/// - [`two_phase_froude_number`]: the Froude number it uses.
/// - [`two_phase_weber_number`]: the Weber number it uses.
/// - [`friction_gradient`](crate::friction_gradient): a single-phase gradient from a Darcy factor.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/friedel.yaml`; shared relations for [friedel_multiplier, two_phase_froude_number,
/// two_phase_weber_number].
///
/// Formula: phi_lo^2 = E + 3.24 F H / (Fr^0.045 We^0.035); E = (1 - x)^2 + x^2 rho_l f_gas_only /
/// (rho_g f_liquid_only); F = x^0.78 (1 - x)^0.224; H = (rho_l / rho_g)^0.91 (mu_g / mu_l)^0.19 (1
/// - mu_g / mu_l)^0.7; Fr = G^2 / (g D rho_h^2); We = G^2 D / (sigma rho_h)
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g finite > 0
/// (Friedel); mass_flux finite >= 0 and the others > 0 (Fr, We); Phases rules; NoValue above the
/// largest value of the type; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Friedel, L., improved friction pressure drop correlations for horizontal and vertical
/// two-phase pipe flow (paper, 1979 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: friedel1979
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/friedel.md#friedel_multiplier`.
/// - formula: Friedel (1979), Improved friction pressure drop correlations for horizontal and vertical two-phase pipe flow; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn friedel_multiplier<T: Float>(
    x: T,
    phases: Phases<T>,
    sigma: T,
    mass_flux: T,
    diameter: T,
    f_liquid_only: T,
    f_gas_only: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("sigma", sigma)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("f_liquid_only", f_liquid_only)?;
    check_positive("f_gas_only", f_gas_only)?;
    check_positive("g", g)?;

    let rho_h = crate::basic::homogeneous_density(x, phases)?;
    let w = T::ONE - x;
    let r = phases.rho_liquid() / phases.rho_gas();
    let mu_liquid = phases.mu_liquid();
    let mu_gas = phases.mu_gas();
    let e = w * w + x * x * (r * (f_gas_only / f_liquid_only));
    let f = x.powf(T::from_f64(0.78)) * w.powf(T::from_f64(0.224));
    let h = r.powf(T::from_f64(0.91))
        * (mu_gas / mu_liquid).powf(T::from_f64(0.19))
        * ((mu_liquid - mu_gas) / mu_liquid).powf(T::from_f64(0.7));
    let froude = froude_unchecked(mass_flux, rho_h, diameter, g);
    let weber = weber_unchecked(mass_flux, rho_h, diameter, sigma);
    value(
        e + T::from_f64(3.24) * f * h
            / (froude.powf(T::from_f64(0.045)) * weber.powf(T::from_f64(0.035))),
    )
}

/// Compares mixture inertia with gravity through the Froude number.
/// Use it as an input to the Friedel pressure-loss method.
///
/// The homogeneous mixture Froude number, `G^2 / (g D rho^2)`.
///
/// `mass_flux` must be finite and nonnegative; `density`, `diameter`, and `g`
/// must be finite and positive. Computed as `v * v / (g * diameter)`,
/// where `v = mass_flux / density`.
///
/// # Usage
///
/// Use it for the Froude number of a homogeneous mixture.
/// For the Weber number use `two_phase_weber_number`.
/// Inputs: `mass_flux >= 0` (kg/(m^2 s)); `density` (kg/m^3, usually from
/// `homogeneous_density`), `diameter` (m) and `g` (m/s^2) `> 0`; all finite.
/// In `f32`, a very large `mass_flux` (for example `1e20`) gives `NoValue`; use `f64`.
/// Common mistakes: a velocity instead of the mass flux, or the liquid density.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::InvalidInput`] `"density"`, `"diameter"` or `"g"` when it is not finite or is
/// not greater than 0;
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::two_phase_froude_number;
/// assert_eq!(two_phase_froude_number(4.0_f64, 2.0, 1.0, 2.0), Ok(2.0));
/// ```
///
/// # See also
///
/// - [`two_phase_weber_number`]: the Weber number of the mixture.
/// - [`friedel_multiplier`]: uses this number.
/// - [`homogeneous_density`](crate::homogeneous_density): gives the `density` input.
/// - Reading: [Froude number](https://en.wikipedia.org/wiki/Froude_number), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/friedel.yaml`; shared relations for [friedel_multiplier, two_phase_froude_number,
/// two_phase_weber_number].
///
/// Formula: phi_lo^2 = E + 3.24 F H / (Fr^0.045 We^0.035); E = (1 - x)^2 + x^2 rho_l f_gas_only /
/// (rho_g f_liquid_only); F = x^0.78 (1 - x)^0.224; H = (rho_l / rho_g)^0.91 (mu_g / mu_l)^0.19 (1
/// - mu_g / mu_l)^0.7; Fr = G^2 / (g D rho_h^2); We = G^2 D / (sigma rho_h)
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g finite > 0
/// (Friedel); mass_flux finite >= 0 and the others > 0 (Fr, We); Phases rules; NoValue above the
/// largest value of the type; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Friedel, L., improved friction pressure drop correlations for horizontal and vertical
/// two-phase pipe flow (paper, 1979 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: friedel1979
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: definition. Method: `docs/methods/friedel.md#two_phase_froude_number`.
pub fn two_phase_froude_number<T: Float>(
    mass_flux: T,
    density: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("density", density)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    value(froude_unchecked(mass_flux, density, diameter, g))
}

/// Compares mixture inertia with surface tension through the Weber number.
/// Use it as an input to the Friedel pressure-loss method.
///
/// The homogeneous mixture Weber number, `G^2 D / (sigma rho)`.
///
/// `mass_flux` must be finite and nonnegative; `density`, `diameter`, and `sigma`
/// must be finite and positive. Computed as
/// `mass_flux * (mass_flux / density) * diameter / sigma`.
///
/// # Usage
///
/// Use it for the Weber number of a homogeneous mixture.
/// For the Froude number use `two_phase_froude_number`.
/// Inputs: `mass_flux >= 0` (kg/(m^2 s)); `density` (kg/m^3, usually from
/// `homogeneous_density`), `diameter` (m) and `sigma` (N/m) `> 0`; all finite.
/// In `f32`, a very large `mass_flux` (for example `1e20`) gives `NoValue`; use `f64`.
/// Common mistakes: a velocity instead of the mass flux, or the liquid density.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::InvalidInput`] `"density"`, `"diameter"` or `"sigma"` when it is not finite or is
/// not greater than 0;
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::two_phase_weber_number;
/// assert_eq!(two_phase_weber_number(4.0_f64, 2.0, 1.0, 2.0), Ok(4.0));
/// ```
///
/// # See also
///
/// - [`two_phase_froude_number`]: the Froude number of the mixture.
/// - [`friedel_multiplier`]: uses this number.
/// - [`homogeneous_density`](crate::homogeneous_density): gives the `density` input.
/// - Reading: [Weber number](https://en.wikipedia.org/wiki/Weber_number), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/friedel.yaml`; shared relations for [friedel_multiplier, two_phase_froude_number,
/// two_phase_weber_number].
///
/// Formula: phi_lo^2 = E + 3.24 F H / (Fr^0.045 We^0.035); E = (1 - x)^2 + x^2 rho_l f_gas_only /
/// (rho_g f_liquid_only); F = x^0.78 (1 - x)^0.224; H = (rho_l / rho_g)^0.91 (mu_g / mu_l)^0.19 (1
/// - mu_g / mu_l)^0.7; Fr = G^2 / (g D rho_h^2); We = G^2 D / (sigma rho_h)
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g finite > 0
/// (Friedel); mass_flux finite >= 0 and the others > 0 (Fr, We); Phases rules; NoValue above the
/// largest value of the type; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Friedel, L., improved friction pressure drop correlations for horizontal and vertical
/// two-phase pipe flow (paper, 1979 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: friedel1979
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: definition. Method: `docs/methods/friedel.md#two_phase_weber_number`.
pub fn two_phase_weber_number<T: Float>(
    mass_flux: T,
    density: T,
    diameter: T,
    sigma: T,
) -> Result<T, Error> {
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("density", density)?;
    check_positive("diameter", diameter)?;
    check_positive("sigma", sigma)?;
    value(weber_unchecked(mass_flux, density, diameter, sigma))
}

fn froude_unchecked<T: Float>(mass_flux: T, density: T, diameter: T, g: T) -> T {
    let v = mass_flux / density;
    v * v / (g * diameter)
}

fn weber_unchecked<T: Float>(mass_flux: T, density: T, diameter: T, sigma: T) -> T {
    mass_flux * (mass_flux / density) * diameter / sigma
}

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, no_slope, run_p, run_u,
};

/// Exact partial derivatives of `friedel_multiplier` in `f64`. The term `c F H Fr^-0.045 We^-0.035` has
/// an infinite slope for `x` where `F` is 0 (`x` at 0 or 1) and `H` is not 0, and for the viscosities where `H` is 0
/// (`mu_gas = mu_liquid`) and `F` is not 0; each other input has slope 0 there, as the term is 0.
fn friedel_gradient(a: &[f64; 11]) -> [f64; 11] {
    let [
        x,
        rho_liquid,
        rho_gas,
        mu_liquid,
        mu_gas,
        sigma,
        mass_flux,
        diameter,
        f_liquid_only,
        f_gas_only,
        g,
    ] = *a;
    let w = 1.0 - x;
    let r = rho_liquid / rho_gas;
    let ratio = f_gas_only / f_liquid_only;
    // derivatives of E = w^2 + x^2 r (f_gas_only / f_liquid_only)
    let mut out = [
        -2.0 * w + 2.0 * x * r * ratio,
        x * x * ratio / rho_gas,
        -x * x * r * ratio / rho_gas,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        -x * x * r * ratio / f_liquid_only,
        x * x * r / f_liquid_only,
        0.0,
    ];
    let f = libm::pow(x, 0.78) * libm::pow(w, 0.224);
    let dmu = mu_liquid - mu_gas;
    let h =
        libm::pow(r, 0.91) * libm::pow(mu_gas / mu_liquid, 0.19) * libm::pow(dmu / mu_liquid, 0.7);
    if f == 0.0 || h == 0.0 {
        if f == 0.0 && h > 0.0 {
            out[0] = if x == 0.0 {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            };
        }
        if h == 0.0 && f > 0.0 {
            out[3] = f64::INFINITY;
            out[4] = f64::NEG_INFINITY;
        }
        return out;
    }
    // rho_h = rho_gas / s, the homogeneous density
    let s = x + w * rho_gas / rho_liquid;
    let rho_h = rho_gas / s;
    let fr = mass_flux * mass_flux / (rho_h * rho_h * g * diameter);
    let we = mass_flux * mass_flux * diameter / (rho_h * sigma);
    let term = 3.24 * f * h / (libm::pow(fr, 0.045) * libm::pow(we, 0.035));
    // logarithmic derivatives of rho_h
    let lh_x = -(1.0 - rho_gas / rho_liquid) / s;
    let lh_liquid = (w * rho_gas / (rho_liquid * rho_liquid)) / s;
    let lh_gas = 1.0 / rho_gas - (w / rho_liquid) / s;
    // ln term = ln F + ln H + 0.125 ln rho_h - 0.16 ln G + 0.01 ln D + 0.045 ln g + 0.035 ln sigma + const
    let l = [
        0.78 / x - 0.224 / w + 0.125 * lh_x,
        0.91 / rho_liquid + 0.125 * lh_liquid,
        -0.91 / rho_gas + 0.125 * lh_gas,
        -0.19 / mu_liquid + 0.7 * (1.0 / dmu - 1.0 / mu_liquid),
        0.19 / mu_gas - 0.7 / dmu,
        0.035 / sigma,
        -0.16 / mass_flux,
        0.01 / diameter,
        0.0,
        0.0,
        0.045 / g,
    ];
    for (o, li) in out.iter_mut().zip(l) {
        *o += term * li;
    }
    out
}

const FRIEDEL_MULTIPLIER_NAMES: [&str; 11] = [
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "sigma",
    "mass_flux",
    "diameter",
    "f_liquid_only",
    "f_gas_only",
    "g",
];

const FRIEDEL_MULTIPLIER_REASONS: [&str; 11] = no_slope!(
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "sigma",
    "mass_flux",
    "diameter",
    "f_liquid_only",
    "f_gas_only",
    "g"
);

fn friedel_multiplier_meta(a: &[f64; 11]) -> Meta<11> {
    let _ = a;
    Meta {
        names: FRIEDEL_MULTIPLIER_NAMES,
        reasons: FRIEDEL_MULTIPLIER_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        hi: [
            1.0,
            f64::INFINITY,
            a[1],
            f64::INFINITY,
            a[3],
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ],
    }
}

fn friedel_multiplier_gradient(a: &[f64; 11]) -> [f64; 11] {
    friedel_gradient(a)
}

/// `friedel_multiplier` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Friedel two-phase multiplier.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `friedel_multiplier`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `phases`, `sigma`, `mass_flux`, `diameter`, `f_liquid_only`, `f_gas_only`, `g`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::friedel::friedel_multiplier_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = friedel_multiplier_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(0.07),
///     m(300.0),
///     m(0.05),
///     m(0.02),
///     m(0.02),
///     m(9.81)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friedel_multiplier`]: the plain call.
/// # References
/// - Same method as `friedel_multiplier`; see its References.
pub fn friedel_multiplier_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    sigma: Measured<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    f_liquid_only: Measured<T>,
    f_gas_only: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [
        x,
        ph[0],
        ph[1],
        ph[2],
        ph[3],
        sigma,
        mass_flux,
        diameter,
        f_liquid_only,
        f_gas_only,
        g,
    ];
    let a: [f64; 11] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &friedel_multiplier_meta(&a),
        friedel_multiplier::<T>(
            x.value(),
            phases.phases(),
            sigma.value(),
            mass_flux.value(),
            diameter.value(),
            f_liquid_only.value(),
            f_gas_only.value(),
            g.value(),
        ),
        friedel_multiplier_gradient,
    )
}

/// `friedel_multiplier` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::friedel::friedel_multiplier_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 0.07 * 0.01, 300.0 * 0.01, 0.05 * 0.01, 0.02 * 0.01, 0.02 * 0.01, 9.81 * 0.01];
/// let p = friedel_multiplier_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friedel_multiplier`]: the plain call.
/// # References
/// - Same method as `friedel_multiplier`; see its References.
pub fn friedel_multiplier_propagate(
    values: &[f64; 11],
    std_devs: &[f64; 11],
    correlation: Option<&[[f64; 11]; 11]>,
) -> Result<Propagated<f64, 11>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        friedel_multiplier::<f64>(
            values[0], ph, values[5], values[6], values[7], values[8], values[9], values[10],
        )
    });
    run_p(
        values,
        std_devs,
        correlation,
        &friedel_multiplier_meta(values),
        plain,
        friedel_multiplier_gradient,
    )
}

// ---- Froude and Weber numbers with an uncertainty ----

use crate::uncertain::meta_of;

const FROUDE_NAMES: [&str; 4] = ["mass_flux", "density", "diameter", "g"];
const WEBER_NAMES: [&str; 4] = ["mass_flux", "density", "diameter", "sigma"];

/// Exact partial derivatives of the Froude number `(G / rho)^2 / (g D)`.
fn froude_gradient(a: &[f64; 4]) -> [f64; 4] {
    let [mass_flux, density, diameter, g] = *a;
    let f = froude_unchecked(mass_flux, density, diameter, g);
    [
        2.0 * mass_flux / (density * density * g * diameter),
        -2.0 * f / density,
        -f / diameter,
        -f / g,
    ]
}

/// Exact partial derivatives of the Weber number `G^2 D / (sigma rho)`.
fn weber_gradient(a: &[f64; 4]) -> [f64; 4] {
    let [mass_flux, density, diameter, sigma] = *a;
    let w = weber_unchecked(mass_flux, density, diameter, sigma);
    [
        2.0 * mass_flux * diameter / (sigma * density),
        -w / density,
        w / diameter,
        -w / sigma,
    ]
}

/// `two_phase_froude_number` with an uncertainty: one [`Measured`] for each real input, in the order of the
/// plain function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `mass_flux`, `density`, `diameter` and `g` to the Froude number.
/// The plain call is unchanged. A standard deviation has the unit of its input. A nominal value within
/// 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::friedel::two_phase_froude_number_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = two_phase_froude_number_u(m(4.0), m(2.0), m(1.0), m(2.0)).unwrap();
/// assert_eq!(r.value, 2.0);
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`two_phase_froude_number`]: the plain call.
/// # References
/// - Same method as `two_phase_froude_number`; see its References.
pub fn two_phase_froude_number_u<T: Float>(
    mass_flux: Measured<T>,
    density: Measured<T>,
    diameter: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [mass_flux, density, diameter, g];
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &froude_meta(&a),
        two_phase_froude_number::<T>(
            mass_flux.value(),
            density.value(),
            diameter.value(),
            g.value(),
        ),
        froude_gradient,
    )
}

fn froude_meta(a: &[f64; 4]) -> Meta<4> {
    meta_of(
        FROUDE_NAMES,
        no_slope!("mass_flux", "density", "diameter", "g"),
        a,
        &[],
        &[],
        &[],
    )
}

fn weber_meta(a: &[f64; 4]) -> Meta<4> {
    meta_of(
        WEBER_NAMES,
        no_slope!("mass_flux", "density", "diameter", "sigma"),
        a,
        &[],
        &[],
        &[],
    )
}

/// `two_phase_froude_number` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::friedel::two_phase_froude_number_propagate;
/// let p = two_phase_froude_number_propagate(&[4.0, 2.0, 1.0, 2.0], &[0.04, 0.02, 0.01, 0.02], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`two_phase_froude_number`]: the plain call.
/// # References
/// - Same method as `two_phase_froude_number`; see its References.
pub fn two_phase_froude_number_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    run_p(
        values,
        std_devs,
        correlation,
        &froude_meta(values),
        two_phase_froude_number::<f64>(values[0], values[1], values[2], values[3]),
        froude_gradient,
    )
}

/// `two_phase_weber_number` with an uncertainty: one [`Measured`] for each real input, in the order of the
/// plain function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `mass_flux`, `density`, `diameter` and `sigma` to the Weber number.
/// The plain call is unchanged. A standard deviation has the unit of its input. A nominal value within
/// 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::friedel::two_phase_weber_number_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = two_phase_weber_number_u(m(4.0), m(2.0), m(1.0), m(2.0)).unwrap();
/// assert_eq!(r.value, 4.0);
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`two_phase_weber_number`]: the plain call.
/// # References
/// - Same method as `two_phase_weber_number`; see its References.
pub fn two_phase_weber_number_u<T: Float>(
    mass_flux: Measured<T>,
    density: Measured<T>,
    diameter: Measured<T>,
    sigma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [mass_flux, density, diameter, sigma];
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &weber_meta(&a),
        two_phase_weber_number::<T>(
            mass_flux.value(),
            density.value(),
            diameter.value(),
            sigma.value(),
        ),
        weber_gradient,
    )
}

/// `two_phase_weber_number` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::friedel::two_phase_weber_number_propagate;
/// let p = two_phase_weber_number_propagate(&[4.0, 2.0, 1.0, 2.0], &[0.04, 0.02, 0.01, 0.02], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`two_phase_weber_number`]: the plain call.
/// # References
/// - Same method as `two_phase_weber_number`; see its References.
pub fn two_phase_weber_number_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    run_p(
        values,
        std_devs,
        correlation,
        &weber_meta(values),
        two_phase_weber_number::<f64>(values[0], values[1], values[2], values[3]),
        weber_gradient,
    )
}

#[rustfmt::skip]
#[path = "generated/friedel.rs"]
mod forms;
pub use forms::*;
