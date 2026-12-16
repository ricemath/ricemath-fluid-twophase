//! The correlation of Beggs and Brill: liquid holdup and pressure gradient of gas-liquid
//! flow in a pipe at any inclination, in the original form (`beggs_brill_*`) and with the
//! holdup corrections of Payne and others (`beggs_brill_payne_*`).
//!
//! The forms are the commonly quoted ones; no paper was read (`read: none`, locator
//! missing). The no-slip friction factor is an input, as for the other methods of this crate.

use core::f64::consts::FRAC_PI_2;

use crate::error::{Error, check_between, check_positive, value};
use crate::float::Float;
use crate::phases::Phases;

/// The horizontal flow regime of Beggs and Brill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BeggsBrillRegime {
    /// Segregated flow.
    Segregated,
    /// Between segregated and intermittent flow.
    Transition,
    /// Intermittent flow.
    Intermittent,
    /// Distributed flow.
    Distributed,
}

/// The flow of one Beggs-Brill call, in SI or another consistent set of units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeggsBrillInput<T> {
    /// Densities and dynamic viscosities of the phases.
    pub phases: Phases<T>,
    /// Surface tension, N/m, greater than 0.
    pub sigma: T,
    /// Superficial liquid velocity, m/s, greater than 0.
    pub u_liquid: T,
    /// Superficial gas velocity, m/s, greater than 0.
    pub u_gas: T,
    /// Inner pipe diameter, m, greater than 0.
    pub diameter: T,
    /// Angle from the horizontal, radians, in `[-pi/2, pi/2]`, positive upward.
    pub inclination: T,
    /// Gravitational acceleration, m/s^2, greater than 0.
    pub gravity: T,
}

/// The regime and the liquid holdup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeggsBrillHoldup<T> {
    /// The horizontal regime.
    pub regime: BeggsBrillRegime,
    /// The liquid volume fraction in the pipe, in `[0, 1]`.
    pub holdup: T,
}

/// The pressure gradients, Pa/m, positive for a pressure that falls along the flow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeggsBrillGradient<T> {
    /// Frictional part.
    pub friction: T,
    /// Gravitational part (negative downhill).
    pub gravity: T,
    /// `(friction + gravity) / (1 - E_k)` with `E_k = u_mixture u_gas rho_slip / pressure`.
    pub total: T,
}

/// The values the two results share, in `f64`.
struct State {
    regime: BeggsBrillRegime,
    holdup: f64,
    lambda: f64,
    mixture: f64,
}

/// The inclined holdup of one of the three base regimes.
fn inclined(
    regime: BeggsBrillRegime,
    lambda: f64,
    froude: f64,
    velocity_number: f64,
    inclination: f64,
) -> f64 {
    let (a, b, c) = match regime {
        BeggsBrillRegime::Segregated => (0.98, 0.4846, 0.0868),
        BeggsBrillRegime::Distributed => (1.065, 0.5824, 0.0609),
        BeggsBrillRegime::Intermittent | BeggsBrillRegime::Transition => (0.845, 0.5351, 0.0173),
    };
    let flat = (a * libm::pow(lambda, b) / libm::pow(froude, c)).max(lambda);
    let terms = if inclination < 0.0 {
        Some((4.70, -0.3692, 0.1244, -0.5056))
    } else {
        match regime {
            BeggsBrillRegime::Segregated => Some((0.011, -3.768, 3.539, -1.614)),
            BeggsBrillRegime::Distributed => None,
            BeggsBrillRegime::Intermittent | BeggsBrillRegime::Transition => {
                Some((2.96, 0.305, -0.4473, 0.0978))
            }
        }
    };
    let coefficient = terms.map_or(0.0, |(d, e, f, g)| {
        let argument = d
            * libm::pow(lambda, e)
            * libm::pow(velocity_number, f)
            * libm::pow(froude, g);
        ((1.0 - lambda) * libm::log(argument)).max(0.0)
    });
    let s = libm::sin(1.8 * inclination);
    flat * (1.0 + coefficient * (s - 0.333 * s * s * s))
}

/// Checks the input, then finds the regime and the holdup. `payne` applies the factors 0.924
/// (uphill) and 0.685 (downhill).
fn state<T: Float>(input: BeggsBrillInput<T>, payne: bool) -> Result<State, Error> {
    check_positive("sigma", input.sigma)?;
    check_positive("u_liquid", input.u_liquid)?;
    check_positive("u_gas", input.u_gas)?;
    check_positive("diameter", input.diameter)?;
    check_between("inclination", input.inclination, -FRAC_PI_2, FRAC_PI_2)?;
    check_positive("gravity", input.gravity)?;
    let u_liquid = input.u_liquid.to_f64();
    let gravity = input.gravity.to_f64();
    let inclination = input.inclination.to_f64();
    let mixture = u_liquid + input.u_gas.to_f64();
    let lambda = u_liquid / mixture;
    let froude = value(mixture * mixture / (gravity * input.diameter.to_f64()))?;
    let velocity_number = value(
        u_liquid
            * libm::sqrt(libm::sqrt(
                input.phases.rho_liquid().to_f64() / (gravity * input.sigma.to_f64()),
            )),
    )?;

    let l1 = 316.0 * libm::pow(lambda, 0.302);
    let l2 = 0.000_925_2 * libm::pow(lambda, -2.4684);
    let l3 = 0.10 * libm::pow(lambda, -1.4516);
    let l4 = 0.5 * libm::pow(lambda, -6.738);
    let regime = if (lambda < 0.01 && froude < l1) || (lambda >= 0.01 && froude < l2) {
        BeggsBrillRegime::Segregated
    } else if lambda >= 0.01 && froude <= l3 {
        BeggsBrillRegime::Transition
    } else if (lambda < 0.4 && froude < l1) || (lambda >= 0.4 && froude <= l4) {
        BeggsBrillRegime::Intermittent
    } else {
        BeggsBrillRegime::Distributed
    };

    let of = |r| inclined(r, lambda, froude, velocity_number, inclination);
    let plain = if regime == BeggsBrillRegime::Transition {
        let weight = (l3 - froude) / (l3 - l2);
        weight * of(BeggsBrillRegime::Segregated)
            + (1.0 - weight) * of(BeggsBrillRegime::Intermittent)
    } else {
        of(regime)
    };
    let factor = match (payne, inclination) {
        (true, a) if a > 0.0 => 0.924,
        (true, a) if a < 0.0 => 0.685,
        _ => 1.0,
    };
    Ok(State {
        regime,
        holdup: value(factor * plain)?.clamp(0.0, 1.0),
        lambda,
        mixture,
    })
}

fn holdup<T: Float>(
    input: BeggsBrillInput<T>,
    payne: bool,
) -> Result<BeggsBrillHoldup<T>, Error> {
    let s = state(input, payne)?;
    Ok(BeggsBrillHoldup {
        regime: s.regime,
        holdup: T::from_f64(s.holdup),
    })
}

fn gradient<T: Float>(
    input: BeggsBrillInput<T>,
    darcy_f: T,
    pressure: T,
    payne: bool,
) -> Result<BeggsBrillGradient<T>, Error> {
    let s = state(input, payne)?;
    check_positive("darcy_f", darcy_f)?;
    check_positive("pressure", pressure)?;
    let rho_liquid = input.phases.rho_liquid().to_f64();
    let rho_gas = input.phases.rho_gas().to_f64();
    let rho_no_slip = rho_liquid * s.lambda + rho_gas * (1.0 - s.lambda);
    let rho_slip = rho_liquid * s.holdup + rho_gas * (1.0 - s.holdup);
    let y = s.lambda / (s.holdup * s.holdup);
    let exponent = if y > 1.0 && y < 1.2 {
        libm::log(2.2 * y - 1.2)
    } else {
        let l = libm::log(y);
        let square = l * l;
        l / (-0.0523 + 3.182 * l - 0.8725 * square + 0.01853 * square * square)
    };
    let friction = darcy_f.to_f64() * libm::exp(exponent) * rho_no_slip * s.mixture * s.mixture
        / (2.0 * input.diameter.to_f64());
    let gravity = rho_slip * input.gravity.to_f64() * libm::sin(input.inclination.to_f64());
    let kinetic = s.mixture * input.u_gas.to_f64() * rho_slip / pressure.to_f64();
    if kinetic >= 1.0 {
        return Err(Error::NoValue {
            reason: "the acceleration term is not less than 1",
        });
    }
    Ok(BeggsBrillGradient {
        friction: value(T::from_f64(friction))?,
        gravity: value(T::from_f64(gravity))?,
        total: value(T::from_f64((friction + gravity) / (1.0 - kinetic)))?,
    })
}

/// The regime and liquid holdup of the original Beggs-Brill correlation.
///
/// # Usage
///
/// Units: SI or another consistent set (see [`BeggsBrillInput`]); the holdup has no unit.
/// Valid range: velocities, diameter, `sigma` and gravity finite and greater than 0,
/// inclination in `[-pi/2, pi/2]`. The range of the test data was not read and is not
/// checked. Citation: Beggs, H. D. and Brill, J. P., a study of two-phase flow in inclined
/// pipes (1973, as commonly cited; `read: none`, locator missing).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first of `sigma`, `u_liquid`, `u_gas`, `diameter`,
/// `inclination`, `gravity` outside its range. [`Error::NoValue`] when a value is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::beggs_brill::{BeggsBrillInput, beggs_brill_holdup};
///
/// let input = BeggsBrillInput {
///     phases: Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap(),
///     sigma: 0.072,
///     u_liquid: 0.5,
///     u_gas: 1.5,
///     diameter: 0.05,
///     inclination: 0.0,
///     gravity: 9.81,
/// };
/// let result = beggs_brill_holdup(input).unwrap();
/// assert!(result.holdup > 0.25 && result.holdup < 1.0);
/// ```
///
/// # See also
///
/// - [`beggs_brill_payne_holdup`]: with the Payne corrections.
/// - [`beggs_brill_gradient`]: the pressure gradient.
pub fn beggs_brill_holdup<T: Float>(
    input: BeggsBrillInput<T>,
) -> Result<BeggsBrillHoldup<T>, Error> {
    holdup(input, false)
}

/// The regime and liquid holdup of Beggs-Brill with the corrections of Payne and others.
///
/// # Usage
///
/// Units and valid range as [`beggs_brill_holdup`]. The holdup is multiplied by 0.924
/// uphill and 0.685 downhill (unchanged when horizontal) and kept in `[0, 1]`. Citation:
/// Payne, G. A. and others, evaluation of inclined-pipe two-phase liquid holdup and
/// pressure-loss correlations using experimental data (1979, as commonly cited;
/// `read: none`, locator missing).
///
/// # Errors
///
/// As [`beggs_brill_holdup`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::beggs_brill::{BeggsBrillInput, beggs_brill_payne_holdup};
///
/// let input = BeggsBrillInput {
///     phases: Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap(),
///     sigma: 0.072,
///     u_liquid: 0.5,
///     u_gas: 1.5,
///     diameter: 0.05,
///     inclination: 0.3,
///     gravity: 9.81,
/// };
/// assert!(beggs_brill_payne_holdup(input).unwrap().holdup < 1.0);
/// ```
///
/// # See also
///
/// - [`beggs_brill_holdup`]: the original form.
pub fn beggs_brill_payne_holdup<T: Float>(
    input: BeggsBrillInput<T>,
) -> Result<BeggsBrillHoldup<T>, Error> {
    holdup(input, true)
}

/// The pressure gradient of the original Beggs-Brill correlation.
///
/// # Usage
///
/// `darcy_f` is the Darcy friction factor at the no-slip mixture Reynolds number;
/// `pressure` is the absolute local pressure, Pa. Both finite and greater than 0. Gradients
/// are in Pa/m. The flow and its range are those of [`beggs_brill_holdup`]. Citation:
/// Beggs, H. D. and Brill, J. P. (1973, as commonly cited; `read: none`, locator missing).
///
/// # Errors
///
/// As [`beggs_brill_holdup`], then [`Error::InvalidInput`] for `darcy_f` or `pressure`, and
/// [`Error::NoValue`] when the acceleration term is not less than 1.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::beggs_brill::{BeggsBrillInput, beggs_brill_gradient};
///
/// let input = BeggsBrillInput {
///     phases: Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap(),
///     sigma: 0.072,
///     u_liquid: 0.5,
///     u_gas: 1.5,
///     diameter: 0.05,
///     inclination: 0.0,
///     gravity: 9.81,
/// };
/// let result = beggs_brill_gradient(input, 0.02, 5e5).unwrap();
/// assert_eq!(result.gravity, 0.0);
/// assert!(result.total > result.friction);
/// ```
///
/// # See also
///
/// - [`beggs_brill_payne_gradient`]: with the Payne corrections.
pub fn beggs_brill_gradient<T: Float>(
    input: BeggsBrillInput<T>,
    darcy_f: T,
    pressure: T,
) -> Result<BeggsBrillGradient<T>, Error> {
    gradient(input, darcy_f, pressure, false)
}

/// The pressure gradient of Beggs-Brill with the holdup corrections of Payne and others.
///
/// # Usage
///
/// Arguments, units and range as [`beggs_brill_gradient`]; the holdup is that of
/// [`beggs_brill_payne_holdup`]. Payne's friction-factor recommendation enters only through
/// the `darcy_f` that the caller gives. Citation: Payne, G. A. and others (1979, as
/// commonly cited; `read: none`, locator missing).
///
/// # Errors
///
/// As [`beggs_brill_gradient`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::beggs_brill::{BeggsBrillInput, beggs_brill_payne_gradient};
///
/// let input = BeggsBrillInput {
///     phases: Phases::new(1000.0_f64, 1.2, 1e-3, 1.8e-5).unwrap(),
///     sigma: 0.072,
///     u_liquid: 0.5,
///     u_gas: 1.5,
///     diameter: 0.05,
///     inclination: 0.3,
///     gravity: 9.81,
/// };
/// assert!(beggs_brill_payne_gradient(input, 0.02, 5e5).unwrap().gravity > 0.0);
/// ```
///
/// # See also
///
/// - [`beggs_brill_gradient`]: the original form.
pub fn beggs_brill_payne_gradient<T: Float>(
    input: BeggsBrillInput<T>,
    darcy_f: T,
    pressure: T,
) -> Result<BeggsBrillGradient<T>, Error> {
    gradient(input, darcy_f, pressure, true)
}
