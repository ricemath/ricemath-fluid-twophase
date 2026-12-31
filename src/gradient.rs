//! The frictional pressure gradient of a single-phase flow, and the two-phase gradient of
//! Muller-Steinhagen and Heck.
//!
//! Row: `FRICTION-GRADIENT-MSH`. Spec: `spec/gradient.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! With the Darcy friction factor `f`, the mass flux `G`, the diameter `D` and the density
//! `rho`:
//!
//! ```text
//! friction:  dp/dz = f * G * (G / rho) / (2 * D)
//! MSH:       a = dp_liquid_only;  b = dp_gas_only;
//!            (a + 2 * (b - a) * x) * (1 - x).cbrt() + b * (x * x * x)
//! ```
//!
//! `cbrt` is `cbrt` (libm). The product `G * G` is not formed first, so a large mass
//! flux does not overflow in `f32`. With the whole mass flux and the liquid (gas) density,
//! the friction gradient is the liquid-only (gas-only) gradient.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;

/// Computes frictional pressure loss per unit pipe length for one fluid.
/// Use it to supply a single-phase gradient to a two-phase correlation.
///
/// The single-phase frictional pressure gradient `f G^2 / (2 D rho)`.
///
/// # Usage
///
/// Use for one phase, or to supply the liquid-only and gas-only gradients to
/// [`muller_steinhagen_heck_gradient`]. All inputs must be finite: Darcy factor
/// `darcy_f > 0`, `mass_flux >= 0` (kg/(m² s)), `diameter > 0` (m), and
/// `density > 0` (kg/m³) give a gradient in Pa/m. Use one consistent unit set.
/// Use the Darcy factor, not the Fanning factor; mass flux is not mass flow rate.
/// Zero mass flux gives zero gradient.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `darcy_f`, `mass_flux`, `diameter`, then `density` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{friction_gradient, Error};
///
/// fn main() -> Result<(), Error> {
///     let gradient = friction_gradient(0.02_f64, 1000.0, 0.02, 1000.0)?;
///     assert_eq!(gradient, 500.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`]: combines whole-flow single-phase gradients.
/// - [`crate::lockhart_martinelli_gradient`]: combines actual phase gradients.
/// - Reading: [Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/gradient.yaml`; shared relations for [friction_gradient,
/// muller_steinhagen_heck_gradient].
///
/// Formula: dp/dz = f G^2 / (2 D rho); MSH: (A + 2 (B - A) x) (1 - x)^(1/3) + B x^3 with A =
/// dp_liquid_only, B = dp_gas_only
///
/// Domain: darcy_f, diameter, density finite > 0, mass_flux finite >= 0; x finite in [0, 1],
/// dp_liquid_only and dp_gas_only finite >= 0; NoValue above the largest value of the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Muller-Steinhagen, H. and Heck, K., a simple friction pressure drop correlation for
/// two-phase flow in pipes (paper, 1986 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: muller1986
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/gradient.md#friction_gradient`.
pub fn friction_gradient<T: Float>(
    darcy_f: T,
    mass_flux: T,
    diameter: T,
    density: T,
) -> Result<T, Error> {
    check_positive("darcy_f", darcy_f)?;
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("density", density)?;
    value(darcy_f * mass_flux * (mass_flux / density) / (T::TWO * diameter))
}

/// Estimates frictional pressure loss per unit pipe length.
/// Use it to combine whole-flow liquid-only and gas-only gradients with the Muller-Steinhagen-Heck method.
///
/// The two-phase frictional pressure gradient of Muller-Steinhagen and Heck.
///
/// # Usage
///
/// Use to estimate two-phase friction from liquid-only and gas-only gradients;
/// use [`friction_gradient`] to calculate these at the whole mass flux.
/// All inputs must be finite: mass quality `x` in `[0, 1]`, and
/// `dp_liquid_only`, `dp_gas_only >= 0` (Pa/m in SI). Use matching gradient units.
/// Do not supply gradients at the individual phase mass fluxes.
/// At `x = 0` the result is liquid-only; at `x = 1` it is gas-only.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `dp_liquid_only`, then `dp_gas_only` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{muller_steinhagen_heck_gradient, Error};
///
/// fn main() -> Result<(), Error> {
///     let gradient = muller_steinhagen_heck_gradient(0.0_f64, 100.0, 2000.0)?;
///     assert_eq!(gradient, 100.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`friction_gradient`]: computes each whole-flow single-phase gradient.
/// - [`crate::lockhart_martinelli_gradient`]: uses Chisholm's coefficient and phase gradients.
/// - Reading: [Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/gradient.yaml`; shared relations for [friction_gradient,
/// muller_steinhagen_heck_gradient].
///
/// Formula: dp/dz = f G^2 / (2 D rho); MSH: (A + 2 (B - A) x) (1 - x)^(1/3) + B x^3 with A =
/// dp_liquid_only, B = dp_gas_only
///
/// Domain: darcy_f, diameter, density finite > 0, mass_flux finite >= 0; x finite in [0, 1],
/// dp_liquid_only and dp_gas_only finite >= 0; NoValue above the largest value of the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Muller-Steinhagen, H. and Heck, K., a simple friction pressure drop correlation for
/// two-phase flow in pipes (paper, 1986 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: muller1986
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/gradient.md#muller_steinhagen_heck_gradient`.
/// - formula: Muller-Steinhagen (1986), A simple friction pressure drop correlation for two-phase flow in pipes; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn muller_steinhagen_heck_gradient<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("dp_liquid_only", dp_liquid_only)?;
    check_non_negative("dp_gas_only", dp_gas_only)?;
    let a = dp_liquid_only;
    let b = dp_gas_only;
    value((a + T::TWO * (b - a) * x) * (T::ONE - x).cbrt() + b * (x * x * x))
}

/// Estimates a factor for two-phase frictional pressure loss.
/// Use it to scale a whole-flow liquid-only gradient with the Gronnerud method.
///
/// Gronnerud's two-phase friction multiplier, `phi_gd`.
/// # Usage
/// Quality `x` is in `[0, 1]`; `mass_flux`, `diameter` and `g` are finite and
/// positive. Supply checked phase properties and one consistent unit set (SI:
/// kg/(m² s), m, m/s²). No published correlation validity range is checked.
/// No source text was read; see `spec/gronnerud.yaml`.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument, checked as `x`,
/// `mass_flux`, `diameter`, then `g`. [`Error::NoValue`] means a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_twophase::{Phases, gradient::gronnerud_multiplier};
/// let p = Phases::new(1000.0, 1.0, 0.001, 0.00001)?;
/// assert_eq!(gronnerud_multiplier(0.0, p, 300.0, 0.05, 9.81)?, 1.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
/// # See also
/// [`gronnerud_gradient`] multiplies a supplied liquid-only gradient.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/gronnerud.yaml`; shared relations for [gronnerud_multiplier, gronnerud_gradient].
///
/// Formula: Fr = (G / rho_liquid)^2 / (g D); f = 1 if Fr >= 1 else Fr^0.3 + 0.0055 ln(1 / Fr)^2;
/// dpFr = f (x + 4 (x^1.8 - x^10 sqrt(f))); phi = 1 + dpFr ((rho_liquid / rho_gas) / (mu_liquid /
/// mu_gas)^0.25 - 1); gradient = phi dp_liquid_only
///
/// Domain: Quoted form; published validity range not read or checked. x finite in [0,1];
/// dp_liquid_only finite >= 0; mass_flux, diameter, g finite > 0; checked Phases. InvalidInput in
/// argument order; NoValue for nonfinite results. Extrapolates outside any published range.
///
/// Spec citations (not read; no new source claim):
/// - source: "Gronnerud (commonly quoted form; no paper read)"
/// locator: missing
/// read: none
/// work: gronnerud
/// - source: "fluids 1.3.1 (MIT), called for values only"
/// locator: "Gronnerud / one_phase_dP; source not read"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/gradient.md#gronnerud_multiplier`.
/// - formula: Gronnerud (n.d.), Gronnerud, friction multiplier (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn gronnerud_multiplier<T: Float>(
    x: T,
    phases: crate::Phases<T>,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    let velocity = mass_flux / phases.rho_liquid();
    let froude = velocity * velocity / (g * diameter);
    let factor = if froude >= T::ONE {
        T::ONE
    } else {
        let logarithm = T::from_f64(libm::log((T::ONE / froude).to_f64()));
        froude.powf(T::from_f64(0.3)) + T::from_f64(0.0055) * logarithm * logarithm
    };
    let dp_fr = factor
        * (x + T::from_f64(4.0)
            * (x.powf(T::from_f64(1.8)) - x.powf(T::from_f64(10.0)) * factor.sqrt()));
    let ratio = (phases.rho_liquid() / phases.rho_gas())
        / (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.25));
    value(T::ONE + dp_fr * (ratio - T::ONE))
}

/// Estimates frictional pressure loss per unit pipe length with the Gronnerud method.
/// Use it when a whole-flow liquid-only gradient is known.
///
/// Gronnerud's frictional gradient from the whole-flow liquid-only gradient.
/// # Usage
/// Supply finite `dp_liquid_only >= 0` and the inputs of [`gronnerud_multiplier`]
/// in a consistent unit set. The result has the units of `dp_liquid_only`.
/// No published correlation validity range is checked.
/// # Errors
/// [`Error::InvalidInput`] checks `x`, `dp_liquid_only`, `mass_flux`, `diameter`,
/// then `g`. [`Error::NoValue`] means the multiplier or product is not finite.
/// # Examples
/// ```
/// use ricemath_fluid_twophase::{Phases, gradient::gronnerud_gradient};
/// let p = Phases::new(1000.0, 1.0, 0.001, 0.00001)?;
/// assert_eq!(gronnerud_gradient(0.0, p, 100.0, 300.0, 0.05, 9.81)?, 100.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
/// # See also
/// [`friction_gradient`] can supply the liquid-only gradient.
/// - Reading: [Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/gronnerud.yaml`; shared relations for [gronnerud_multiplier, gronnerud_gradient].
///
/// Formula: Fr = (G / rho_liquid)^2 / (g D); f = 1 if Fr >= 1 else Fr^0.3 + 0.0055 ln(1 / Fr)^2;
/// dpFr = f (x + 4 (x^1.8 - x^10 sqrt(f))); phi = 1 + dpFr ((rho_liquid / rho_gas) / (mu_liquid /
/// mu_gas)^0.25 - 1); gradient = phi dp_liquid_only
///
/// Domain: Quoted form; published validity range not read or checked. x finite in [0,1];
/// dp_liquid_only finite >= 0; mass_flux, diameter, g finite > 0; checked Phases. InvalidInput in
/// argument order; NoValue for nonfinite results. Extrapolates outside any published range.
///
/// Spec citations (not read; no new source claim):
/// - source: "Gronnerud (commonly quoted form; no paper read)"
/// locator: missing
/// read: none
/// work: gronnerud
/// - source: "fluids 1.3.1 (MIT), called for values only"
/// locator: "Gronnerud / one_phase_dP; source not read"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/gradient.md#gronnerud_gradient`.
/// - formula: Gronnerud (n.d.), Gronnerud, friction multiplier (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn gronnerud_gradient<T: Float>(
    x: T,
    phases: crate::Phases<T>,
    dp_liquid_only: T,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("dp_liquid_only", dp_liquid_only)?;
    value(gronnerud_multiplier(x, phases, mass_flux, diameter, g)? * dp_liquid_only)
}

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Propagated, Unavailable, Uncertain, UncertainError, eval, flat,
    measure_all, meta_of, no_slope, run_p, run_u, std_of,
};

fn friction_gradient_partials(a: &[f64; 4]) -> [f64; 4] {
    let [f, mass_flux, diameter, density] = *a;
    let v = f * mass_flux * mass_flux / (2.0 * diameter * density);
    [
        mass_flux * mass_flux / (2.0 * diameter * density),
        f * mass_flux / (diameter * density),
        -v / diameter,
        -v / density,
    ]
}

fn friction_gradient_meta(a: &[f64; 4]) -> crate::uncertain::Meta<4> {
    meta_of(
        ["darcy_f", "mass_flux", "diameter", "density"],
        no_slope!("darcy_f", "mass_flux", "diameter", "density"),
        a,
        &[],
        &[],
        &[],
    )
}

/// `friction_gradient` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `darcy_f`, `mass_flux`, `diameter` and `density` to the gradient.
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
/// use ricemath_fluid_twophase::gradient::friction_gradient_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = friction_gradient_u(m(0.02), m(300.0), m(0.05), m(50.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friction_gradient`]: the plain call.
/// # References
/// - Same method as `friction_gradient`; see its References.
pub fn friction_gradient_u<T: Float>(
    darcy_f: Measured<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    density: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [darcy_f, mass_flux, diameter, density];
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &friction_gradient_meta(&a),
        friction_gradient::<T>(
            darcy_f.value(),
            mass_flux.value(),
            diameter.value(),
            density.value(),
        ),
        friction_gradient_partials,
    )
}

/// `friction_gradient` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input.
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
/// use ricemath_fluid_twophase::gradient::friction_gradient_propagate;
/// let p = friction_gradient_propagate(&[0.02, 300.0, 0.05, 50.0], &[2e-4, 3.0, 5e-4, 0.5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`friction_gradient`]: the plain call.
/// # References
/// - Same method as `friction_gradient`; see its References.
pub fn friction_gradient_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    run_p(
        values,
        std_devs,
        correlation,
        &friction_gradient_meta(values),
        friction_gradient::<f64>(values[0], values[1], values[2], values[3]),
        friction_gradient_partials,
    )
}

/// Exact partial derivatives of the Muller-Steinhagen and Heck gradient. At `x = 1` the slope in `x` is
/// infinite when the coefficient `a + 2 (b - a) x` is not 0 there.
fn msh_partials(v: &[f64; 3]) -> [f64; 3] {
    let [x, a, b] = *v;
    let w = 1.0 - x;
    let c = a + 2.0 * (b - a) * x;
    let cb = libm::cbrt(w);
    let tail = if w > 0.0 {
        -c / (3.0 * cb * cb)
    } else if c > 0.0 {
        f64::NEG_INFINITY
    } else if c < 0.0 {
        f64::INFINITY
    } else {
        0.0
    };
    [
        2.0 * (b - a) * cb + tail + 3.0 * b * x * x,
        (1.0 - 2.0 * x) * cb,
        2.0 * x * cb + x * x * x,
    ]
}

fn msh_meta(a: &[f64; 3]) -> crate::uncertain::Meta<3> {
    meta_of(
        ["x", "dp_liquid_only", "dp_gas_only"],
        no_slope!("x", "dp_liquid_only", "dp_gas_only"),
        a,
        &[],
        &[0],
        &[],
    )
}

/// `muller_steinhagen_heck_gradient` with an uncertainty: one [`Measured`] for each real input, in the order
/// of the plain function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `x`, `dp_liquid_only` and `dp_gas_only` to the gradient.
/// The plain call is unchanged. At `x = 1` the slope in `x` is infinite: with a standard deviation
/// on `x` the output is then unavailable. Inside the range near that edge the result is normal with
/// the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::gradient::muller_steinhagen_heck_gradient_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = muller_steinhagen_heck_gradient_u(m(0.3), m(100.0), m(200.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`]: the plain call.
/// # References
/// - Same method as `muller_steinhagen_heck_gradient`; see its References.
pub fn muller_steinhagen_heck_gradient_u<T: Float>(
    x: Measured<T>,
    dp_liquid_only: Measured<T>,
    dp_gas_only: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [x, dp_liquid_only, dp_gas_only];
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &msh_meta(&a),
        muller_steinhagen_heck_gradient::<T>(
            x.value(),
            dp_liquid_only.value(),
            dp_gas_only.value(),
        ),
        msh_partials,
    )
}

/// `muller_steinhagen_heck_gradient` with arrays of values and standard deviations and an optional
/// correlation matrix. It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite. At `x = 1` the gradient has no finite
/// slope in `x`, so the output is unavailable.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::gradient::muller_steinhagen_heck_gradient_propagate;
/// let p = muller_steinhagen_heck_gradient_propagate(&[0.3, 100.0, 200.0], &[0.003, 1.0, 2.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`]: the plain call.
/// # References
/// - Same method as `muller_steinhagen_heck_gradient`; see its References.
pub fn muller_steinhagen_heck_gradient_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    run_p(
        values,
        std_devs,
        correlation,
        &msh_meta(values),
        muller_steinhagen_heck_gradient::<f64>(values[0], values[1], values[2]),
        msh_partials,
    )
}

/// One side of the Froude = 1 seam of the Gronnerud multiplier: the factor `f` is the formula of
/// `Fr < 1` when `left`, else 1. Inputs in the order `x, rho_l, rho_g, mu_l, mu_g, G, D, g`.
/// Gives the value of the multiplier, its gradient, and `Fr`.
fn gron_side(a: &[f64; 8], left: bool) -> (f64, [f64; 8], f64) {
    let [x, rl, rg, ml, mg, gm, d, g] = *a;
    let v = gm / rl;
    let fr = v * v / (g * d);
    let (f, df) = if left {
        let ln = libm::log(fr);
        (
            libm::pow(fr, 0.3) + 0.0055 * ln * ln,
            0.3 * libm::pow(fr, -0.7) + 0.011 * ln / fr,
        )
    } else {
        (1.0, 0.0)
    };
    let sf = libm::sqrt(f);
    let p = x + 4.0 * (libm::pow(x, 1.8) - libm::pow(x, 10.0) * sf);
    let dp_fr = f * p;
    let ratio = (rl / rg) / libm::pow(ml / mg, 0.25);
    let m = 1.0 + dp_fr * (ratio - 1.0);
    let dm_dfr = (ratio - 1.0) * (p - 2.0 * libm::pow(x, 10.0) * sf) * df;
    let dm_dx = (ratio - 1.0) * f * (1.0 + 7.2 * libm::pow(x, 0.8) - 40.0 * libm::pow(x, 9.0) * sf);
    let grad = [
        dm_dx,
        dp_fr * ratio / rl - dm_dfr * 2.0 * fr / rl,
        -dp_fr * ratio / rg,
        -0.25 * dp_fr * ratio / ml,
        0.25 * dp_fr * ratio / mg,
        dm_dfr * 2.0 * fr / gm,
        -dm_dfr * fr / d,
        -dm_dfr * fr / g,
    ];
    (m, grad, fr)
}

/// The gradient of the output of the Gronnerud multiplier (`N` = 8) or gradient (`N` = 9, with
/// `dp_liquid_only` at index 5) and the seam, as `eval` wants them. The seam is where `Fr = 1`: the
/// step of the value is calculated at run time; the gradient of the side with the larger `std_dev` is used.
fn gron_partials<const N: usize>(
    a: &[f64; N],
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> Result<([f64; N], crate::uncertain::Seam), UncertainError> {
    let has_dp = N == 9;
    let src = |i: usize| if has_dp && i >= 5 { i + 1 } else { i };
    let a8: [f64; 8] = core::array::from_fn(|i| crate::uncertain::at(a, src(i)));
    let scale = if has_dp { a[5] } else { 1.0 };
    let build = |left: bool| {
        let (m, g8, fr) = gron_side(&a8, left);
        let mut g = [0.0; N];
        for (i, gi) in g8.iter().enumerate() {
            crate::uncertain::set(&mut g, src(i), gi * scale);
        }
        if has_dp {
            g[5] = m;
        }
        (g, fr)
    };
    let home_left = {
        let (_, _, fr) = gron_side(&a8, false);
        fr < 1.0
    };
    let (mut best, fr) = build(home_left);
    // gradient of Fr
    let mut gf = [0.0; N];
    crate::uncertain::set(&mut gf, src(1), -2.0 * fr / a8[1]);
    crate::uncertain::set(&mut gf, src(5), 2.0 * fr / a8[5]);
    crate::uncertain::set(&mut gf, src(6), -fr / a8[6]);
    crate::uncertain::set(&mut gf, src(7), -fr / a8[7]);
    let sd_fr = std_of(&gf, u, corr);
    if libm::fabs(fr - 1.0) > 2.0 * sd_fr {
        return Ok((best, None));
    }
    let other = build(!home_left).0;
    let (u_home, u_other) = (std_of(&best, u, corr), std_of(&other, u, corr));
    let u_best = if u_other > u_home {
        best = other;
        u_other
    } else {
        u_home
    };
    // the step of the value across the seam: both sides at Fr = 1 (the factor is 1 on both)
    let at_one = |left: bool| {
        let mut b = a8;
        b[5] = a8[1] * libm::sqrt(a8[6] * a8[7]);
        gron_side(&b, left).0
    };
    let step = libm::fabs(at_one(true) - at_one(false)) * scale;
    if step > 0.01 * u_best {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "jump of the multiplier where the Froude number is 1",
        }));
    }
    Ok((best, Some((step, "mass_flux"))))
}

fn gron_multiplier_meta(a: &[f64; 8]) -> crate::uncertain::Meta<8> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "diameter",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "diameter",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

fn gron_gradient_meta(a: &[f64; 9]) -> crate::uncertain::Meta<9> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "dp_liquid_only",
            "mass_flux",
            "diameter",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "dp_liquid_only",
            "mass_flux",
            "diameter",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// Run the Gronnerud forms with their seam (`_u` when `corr` is `None` and `strict` is false).
fn gron_run<T: Float, const N: usize>(
    m: [Measured<T>; N],
    corr: Option<&[[f64; N]; N]>,
    meta: &crate::uncertain::Meta<N>,
    plain: Result<T, Error>,
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let a: [f64; N] = m.map(|v| v.value().to_f64());
    let u: [f64; N] = m.map(|v| v.std_dev().to_f64());
    if let Err(e) = plain {
        return Err(UncertainError::Plain(e));
    }
    let (grad, seam) = gron_partials(&a, &u, corr)?;
    eval(m, corr, meta, plain, grad, seam, strict)
}

/// `gronnerud_multiplier` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the multiplier. The plain call is unchanged.
/// The formula changes where the Froude number is 1 (a corner: the value is continuous). Within 2
/// standard deviations of the Froude number from that point the result has the `near_limit` warning and
/// the standard deviation of the side with the larger one, plus the step of the value.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope, or the step at the seam is a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::gradient::gronnerud_multiplier_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = gronnerud_multiplier_u(m(0.3), ph, m(300.0), m(0.05), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gronnerud_multiplier`]: the plain call.
/// # References
/// - Same method as `gronnerud_multiplier`; see its References.
pub fn gronnerud_multiplier_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 8] = flat(&[&[x], &phases.parts(), &[mass_flux, diameter, g]]);
    let a = m.map(|v| v.value().to_f64());
    gron_run(
        m,
        None,
        &gron_multiplier_meta(&a),
        gronnerud_multiplier::<T>(
            x.value(),
            phases.phases(),
            mass_flux.value(),
            diameter.value(),
            g.value(),
        ),
        false,
    )
    .map(|p| p.output)
}

/// `gronnerud_multiplier` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::gradient::gronnerud_multiplier_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 0.05, 9.81];
/// let s = v.map(|x| x * 0.01);
/// let p = gronnerud_multiplier_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gronnerud_multiplier`]: the plain call.
/// # References
/// - Same method as `gronnerud_multiplier`; see its References.
pub fn gronnerud_multiplier_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let meta = gron_multiplier_meta(values);
    let m = measure_all(values, std_devs, &meta.names)?;
    let plain = crate::Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| gronnerud_multiplier::<f64>(values[0], ph, values[5], values[6], values[7]));
    gron_run(m, correlation, &meta, plain, true)
}

/// `gronnerud_gradient` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the gradient. The plain call is unchanged. The
/// seam where the Froude number is 1 is the one of `gronnerud_multiplier`, scaled by `dp_liquid_only`.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope, or the step at the seam is a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::gradient::gronnerud_gradient_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = gronnerud_gradient_u(m(0.3), ph, m(100.0), m(300.0), m(0.05), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gronnerud_gradient`]: the plain call.
/// # References
/// - Same method as `gronnerud_gradient`; see its References.
pub fn gronnerud_gradient_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    dp_liquid_only: Measured<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 9] = flat(&[
        &[x],
        &phases.parts(),
        &[dp_liquid_only, mass_flux, diameter, g],
    ]);
    let a = m.map(|v| v.value().to_f64());
    gron_run(
        m,
        None,
        &gron_gradient_meta(&a),
        gronnerud_gradient::<T>(
            x.value(),
            phases.phases(),
            dp_liquid_only.value(),
            mass_flux.value(),
            diameter.value(),
            g.value(),
        ),
        false,
    )
    .map(|p| p.output)
}

/// `gronnerud_gradient` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::gradient::gronnerud_gradient_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 100.0, 300.0, 0.05, 9.81];
/// let s = v.map(|x| x * 0.01);
/// let p = gronnerud_gradient_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gronnerud_gradient`]: the plain call.
/// # References
/// - Same method as `gronnerud_gradient`; see its References.
pub fn gronnerud_gradient_propagate(
    values: &[f64; 9],
    std_devs: &[f64; 9],
    correlation: Option<&[[f64; 9]; 9]>,
) -> Result<Propagated<f64, 9>, UncertainError> {
    let meta = gron_gradient_meta(values);
    let m = measure_all(values, std_devs, &meta.names)?;
    let plain = crate::Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        gronnerud_gradient::<f64>(values[0], ph, values[5], values[6], values[7], values[8])
    });
    gron_run(m, correlation, &meta, plain, true)
}

#[rustfmt::skip]
#[path = "generated/gradient.rs"]
mod forms;
pub use forms::*;
