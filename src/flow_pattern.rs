//! Flow-pattern maps: Taitel and Dukler (horizontal pipe) and the coordinates of Baker.
//!
//! The forms are the commonly quoted ones; no paper was read (`read: none`, locator
//! missing). The region boundaries of Baker's chart are not here: see
//! `docs/expansion/x39-flow-pattern-maps-taitel-duk.md`.

use core::f64::consts::PI;

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::phases::Phases;

/// A regime of the Taitel-Dukler map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FlowPattern {
    /// Stratified flow with a smooth interface.
    StratifiedSmooth,
    /// Stratified flow with a wavy interface.
    StratifiedWavy,
    /// Slug or plug flow.
    Intermittent,
    /// Annular flow (with dispersed liquid).
    Annular,
    /// Dispersed bubble flow.
    DispersedBubble,
}

/// The inputs of [`taitel_dukler_flow_pattern`], in one consistent set of units (SI: m/s,
/// m, m/s^2). The pipe is horizontal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaitelDuklerInput<T> {
    /// Densities and dynamic viscosities of the phases.
    pub phases: Phases<T>,
    /// Superficial liquid velocity, m/s, greater than 0.
    pub u_liquid: T,
    /// Superficial gas velocity, m/s, greater than 0.
    pub u_gas: T,
    /// Inner pipe diameter, m, greater than 0.
    pub diameter: T,
    /// Gravitational acceleration, m/s^2, greater than 0.
    pub gravity: T,
}

/// The coordinates of a point on Baker's chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakerPoint<T> {
    /// The gas-property factor `sqrt((rho_gas / 1.2) (rho_liquid / 1000))`, no unit.
    pub lambda: T,
    /// The liquid-property factor
    /// `(0.073 / sigma) ((mu_liquid / 0.001) (1000 / rho_liquid)^2)^(1/3)`, no unit.
    pub psi: T,
    /// `mass_flux_liquid lambda psi / mass_flux_gas`, no unit.
    pub abscissa: T,
    /// `mass_flux_gas / lambda`, in the unit of the mass flux.
    pub ordinate: T,
}

/// The stratified geometry at the liquid level `h` = height / diameter, lengths in units of
/// the diameter.
struct Level {
    area_liquid: f64,
    area_gas: f64,
    wall_liquid: f64,
    wall_gas: f64,
    interface: f64,
    velocity_liquid: f64,
    velocity_gas: f64,
    diameter_liquid: f64,
    diameter_gas: f64,
}

impl Level {
    fn new(h: f64) -> Self {
        let c = 2.0 * h - 1.0;
        let angle = libm::acos(c);
        let interface = libm::sqrt(1.0 - c * c);
        let area_liquid = 0.25 * (PI - angle + c * interface);
        let area_gas = 0.25 * (angle - c * interface);
        let wall_liquid = PI - angle;
        Self {
            area_liquid,
            area_gas,
            wall_liquid,
            wall_gas: angle,
            interface,
            velocity_liquid: 0.25 * PI / area_liquid,
            velocity_gas: 0.25 * PI / area_gas,
            diameter_liquid: 4.0 * area_liquid / wall_liquid,
            diameter_gas: 4.0 * area_gas / (angle + interface),
        }
    }
}

/// The friction law `f = c Re^-n` (Fanning): the pair `(c, n)`, laminar below `Re = 2000`.
fn friction_law(reynolds: f64) -> (f64, f64) {
    if reynolds < 2000.0 {
        (16.0, 1.0)
    } else {
        (0.046, 0.2)
    }
}

/// The single-phase frictional gradient of one phase flowing alone, and the exponent `n`.
fn alone(rho: f64, mu: f64, u: f64, diameter: f64) -> (f64, f64) {
    let reynolds = rho * u * diameter / mu;
    let (c, n) = friction_law(reynolds);
    let fanning = c * libm::pow(reynolds, -n);
    (2.0 * fanning * rho * u * u / diameter, n)
}

/// Solves the momentum balance of stratified flow for the level, by bisection. The ratio of
/// the gas side to the liquid side rises with the level.
fn equilibrium_level(x_squared: f64, n: f64, m: f64) -> f64 {
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    for _ in 0..60 {
        let h = 0.5 * (low + high);
        let s = Level::new(h);
        let liquid = libm::pow(s.velocity_liquid * s.diameter_liquid, -n)
            * s.velocity_liquid
            * s.velocity_liquid
            * s.wall_liquid
            / s.area_liquid;
        let gas = libm::pow(s.velocity_gas * s.diameter_gas, -m)
            * s.velocity_gas
            * s.velocity_gas
            * (s.wall_gas / s.area_gas
                + s.interface / s.area_liquid
                + s.interface / s.area_gas);
        if x_squared * liquid > gas {
            low = h;
        } else {
            high = h;
        }
    }
    0.5 * (low + high)
}

/// The flow regime of a horizontal gas-liquid pipe flow by Taitel and Dukler.
///
/// The liquid level of equilibrium stratified flow is found first (friction factors `16/Re`
/// below `Re = 2000`, else `0.046 Re^-0.2`; the interface factor equals the gas factor).
/// Then the transitions are applied: the Kelvin-Helmholtz criterion, the level 0.5 between
/// intermittent and annular flow, the dispersed-bubble criterion, and the wave criterion
/// with the sheltering coefficient 0.01.
///
/// # Usage
///
/// Units: SI, or another consistent set (see [`TaitelDuklerInput`]). Valid range: a
/// horizontal pipe, all inputs finite and greater than 0. The published range of the data
/// was not read; no further range is checked. Citation: Taitel, Y. and Dukler, A. E., a
/// model for predicting flow regime transitions in horizontal and near horizontal
/// gas-liquid flow (1976, as commonly cited; `read: none`, locator missing).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first of `u_liquid`, `u_gas`, `diameter`, `gravity`
/// that is not finite and greater than 0. [`Error::NoValue`] when a dimensionless group is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow_pattern::{
///     FlowPattern, TaitelDuklerInput, taitel_dukler_flow_pattern,
/// };
///
/// let input = TaitelDuklerInput {
///     phases: Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap(),
///     u_liquid: 0.01,
///     u_gas: 30.0,
///     diameter: 0.05,
///     gravity: 9.81,
/// };
/// assert_eq!(taitel_dukler_flow_pattern(input), Ok(FlowPattern::Annular));
/// ```
///
/// # See also
///
/// - [`baker_coordinates`]: the coordinates of Baker's chart.
pub fn taitel_dukler_flow_pattern<T: Float>(
    input: TaitelDuklerInput<T>,
) -> Result<FlowPattern, Error> {
    check_positive("u_liquid", input.u_liquid)?;
    check_positive("u_gas", input.u_gas)?;
    check_positive("diameter", input.diameter)?;
    check_positive("gravity", input.gravity)?;
    let rho_liquid = input.phases.rho_liquid().to_f64();
    let rho_gas = input.phases.rho_gas().to_f64();
    let mu_liquid = input.phases.mu_liquid().to_f64();
    let mu_gas = input.phases.mu_gas().to_f64();
    let u_liquid = input.u_liquid.to_f64();
    let u_gas = input.u_gas.to_f64();
    let diameter = input.diameter.to_f64();
    let gravity = input.gravity.to_f64();

    let (gradient_liquid, n) = alone(rho_liquid, mu_liquid, u_liquid, diameter);
    let (gradient_gas, m) = alone(rho_gas, mu_gas, u_gas, diameter);
    let buoyancy = (rho_liquid - rho_gas) * gravity;
    let x_squared = value(gradient_liquid / gradient_gas)?;
    // The Froude number F, the dispersion number T^2 and the wave number K.
    let froude =
        value(libm::sqrt(rho_gas / (rho_liquid - rho_gas)) * u_gas / libm::sqrt(diameter * gravity))?;
    let dispersion = value(gradient_liquid / buoyancy)?;
    let wave = value(froude * libm::sqrt(rho_liquid * u_liquid * diameter / mu_liquid))?;

    let h = equilibrium_level(x_squared, n, m);
    if h <= 0.0 || h >= 1.0 {
        return Err(Error::NoValue {
            reason: "the liquid level is not inside the pipe in this precision",
        });
    }
    let s = Level::new(h);
    let gap = 1.0 - h;
    let instability = froude * froude * s.velocity_gas * s.velocity_gas * s.interface
        / (gap * gap * s.area_gas);
    Ok(if instability < 1.0 {
        let limit = 2.0 / (libm::sqrt(s.velocity_liquid * 0.01) * s.velocity_gas);
        if wave < limit {
            FlowPattern::StratifiedSmooth
        } else {
            FlowPattern::StratifiedWavy
        }
    } else if h < 0.5 {
        FlowPattern::Annular
    } else {
        let friction = libm::pow(s.velocity_liquid * s.diameter_liquid, -n);
        let limit = 8.0 * s.area_gas
            / (s.interface * s.velocity_liquid * s.velocity_liquid * friction);
        if dispersion < limit {
            FlowPattern::Intermittent
        } else {
            FlowPattern::DispersedBubble
        }
    })
}

/// The coordinates of a flow on Baker's chart, from the mass fluxes of the two phases, the
/// phase properties and the surface tension.
///
/// The function does not name a regime: the boundaries of the chart are hand-drawn curves
/// that were not read.
///
/// # Usage
///
/// Units: SI only, because the reference values of air and water are built in: mass fluxes
/// in kg/(m^2 s), densities in kg/m^3, viscosities in Pa s, `sigma` in N/m. Valid range:
/// all inputs finite and greater than 0. Citation: Baker, O., simultaneous flow of oil and
/// gas (1954, as commonly cited; `read: none`, locator missing).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first of `mass_flux_liquid`, `mass_flux_gas`, `sigma`
/// that is not finite and greater than 0. [`Error::NoValue`] when a coordinate is not
/// finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow_pattern::baker_coordinates;
///
/// let phases = Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap();
/// let point = baker_coordinates(2.0, 500.0, phases, 0.073).unwrap();
/// assert!((point.ordinate - 2.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`taitel_dukler_flow_pattern`]: a map that names the regime.
pub fn baker_coordinates<T: Float>(
    mass_flux_gas: T,
    mass_flux_liquid: T,
    phases: Phases<T>,
    sigma: T,
) -> Result<BakerPoint<T>, Error> {
    check_positive("mass_flux_gas", mass_flux_gas)?;
    check_positive("mass_flux_liquid", mass_flux_liquid)?;
    check_positive("sigma", sigma)?;
    let rho_liquid = phases.rho_liquid().to_f64();
    let lambda = libm::sqrt((phases.rho_gas().to_f64() / 1.2) * (rho_liquid / 1000.0));
    let ratio = 1000.0 / rho_liquid;
    let psi = (0.073 / sigma.to_f64())
        * libm::cbrt(phases.mu_liquid().to_f64() / 0.001 * ratio * ratio);
    let gas = mass_flux_gas.to_f64();
    let abscissa = mass_flux_liquid.to_f64() / gas * lambda * psi;
    Ok(BakerPoint {
        lambda: value(T::from_f64(lambda))?,
        psi: value(T::from_f64(psi))?,
        abscissa: value(T::from_f64(abscissa))?,
        ordinate: value(T::from_f64(gas / lambda))?,
    })
}
