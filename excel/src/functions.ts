import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { call, engine } from "./engine.ts";

/**
 * Return the gas void fraction from quality and slip ratio.
 * @customfunction SLIP_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive;
 * gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @param slip Gas velocity over liquid velocity (unitless), finite and greater than zero.
 * @returns Gas area fraction (unitless).
 */
export function slip_void_fraction(x: number, phases: Phases, slip: number): number {
  return call((): number => engine().f64.slipVoidFraction(x, phases, slip));
}

/**
 * Return the homogeneous gas void fraction at equal phase velocities.
 * @customfunction HOMOGENEOUS_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive;
 * gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @returns Gas area fraction (unitless).
 */
export function homogeneous_void_fraction(x: number, phases: Phases): number {
  return call((): number => engine().f64.homogeneousVoidFraction(x, phases));
}

/**
 * Return the density of the homogeneous mixture.
 * @customfunction HOMOGENEOUS_DENSITY
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive;
 * gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @returns Mixture density (kg/m^3, or the input density unit).
 */
export function homogeneous_density(x: number, phases: Phases): number {
  return call((): number => engine().f64.homogeneousDensity(x, phases));
}

/**
 * Return the McAdams dynamic viscosity of the homogeneous mixture.
 * @customfunction MCADAMS_VISCOSITY
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive;
 * gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @returns Dynamic viscosity (Pa s, or the input viscosity unit).
 */
export function mcadams_viscosity(x: number, phases: Phases): number {
  return call((): number => engine().f64.mcadamsViscosity(x, phases));
}

/** Return the turbulent-turbulent Lockhart-Martinelli parameter.
 * @customfunction LOCKHART_MARTINELLI_XTT
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Value (unitless). */
export function lockhart_martinelli_xtt(x: number, phases: Phases): number {
  return call((): number => engine().f64.lockhartMartinelliXtt(x, phases));
}
/** Return the Martinelli parameter from phase-alone gradients.
 * @customfunction MARTINELLI_PARAMETER
 * @param dp_liquid Liquid phase gradient (Pa/m), finite >= 0.
 * @param dp_gas Gas phase gradient (Pa/m), finite > 0.
 * @returns Value (unitless). */
export function martinelli_parameter(dp_liquid: number, dp_gas: number): number {
  return call((): number => engine().f64.martinelliParameter(dp_liquid, dp_gas));
}
/** Return Chisholm’s liquid phase multiplier.
 * @customfunction CHISHOLM_LIQUID_MULTIPLIER
 * @param martinelli Martinelli parameter (unitless), finite > 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @returns Value (unitless). */
export function chisholm_liquid_multiplier(martinelli: number, c: number): number {
  return call((): number => engine().f64.chisholmLiquidMultiplier(martinelli, c));
}
/** Return Chisholm’s gas phase multiplier.
 * @customfunction CHISHOLM_GAS_MULTIPLIER
 * @param martinelli Martinelli parameter (unitless), finite >= 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @returns Value (unitless). */
export function chisholm_gas_multiplier(martinelli: number, c: number): number {
  return call((): number => engine().f64.chisholmGasMultiplier(martinelli, c));
}
/** Return the Lockhart-Martinelli frictional gradient.
 * @customfunction LOCKHART_MARTINELLI_GRADIENT
 * @param dp_liquid Liquid phase gradient (Pa/m), finite >= 0.
 * @param dp_gas Gas phase gradient (Pa/m), finite >= 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @returns Gradient (Pa/m). */
export function lockhart_martinelli_gradient(dp_liquid: number, dp_gas: number, c: number): number {
  return call((): number => engine().f64.lockhartMartinelliGradient(dp_liquid, dp_gas, c));
}
/** Return Chisholm’s piecewise B coefficient.
 * @customfunction CHISHOLM_B_COEFFICIENT
 * @param gamma Square-root gas-only/liquid-only gradient ratio (unitless), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @returns Value (unitless). */
export function chisholm_b_coefficient(gamma: number, mass_flux: number): number {
  return call((): number => engine().f64.chisholmBCoefficient(gamma, mass_flux));
}
/** Return Chisholm’s B-method liquid-only multiplier.
 * @customfunction CHISHOLM_B_MULTIPLIER
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite > 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @returns Value (unitless). */
export function chisholm_b_multiplier(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
  mass_flux: number,
): number {
  return call((): number =>
    engine().f64.chisholmBMultiplier(x, dp_liquid_only, dp_gas_only, mass_flux),
  );
}
/** Return Chisholm’s B-method frictional gradient.
 * @customfunction CHISHOLM_B_GRADIENT
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite > 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @returns Gradient (Pa/m). */
export function chisholm_b_gradient(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
  mass_flux: number,
): number {
  return call((): number =>
    engine().f64.chisholmBGradient(x, dp_liquid_only, dp_gas_only, mass_flux),
  );
}
/** Return quality from the drift-flux void fraction.
 * @customfunction DRIFT_FLUX_QUALITY
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param c0 Distribution parameter (unitless), finite >= 1.
 * @param drift_velocity Drift velocity (m/s), finite >= 0.
 * @returns Value (unitless). */
export function drift_flux_quality(
  alpha: number,
  phases: Phases,
  mass_flux: number,
  c0: number,
  drift_velocity: number,
): number {
  return call((): number =>
    engine().f64.driftFluxQuality(alpha, phases, mass_flux, c0, drift_velocity),
  );
}
/** Return the sum of phase superficial velocities.
 * @customfunction TOTAL_SUPERFICIAL_VELOCITY
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @returns Velocity (m/s). */
export function total_superficial_velocity(x: number, phases: Phases, mass_flux: number): number {
  return call((): number => engine().f64.totalSuperficialVelocity(x, phases, mass_flux));
}
/** Return the superficial gas velocity.
 * @customfunction SUPERFICIAL_GAS_VELOCITY
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @returns Velocity (m/s). */
export function superficial_gas_velocity(x: number, phases: Phases, mass_flux: number): number {
  return call((): number => engine().f64.superficialGasVelocity(x, phases, mass_flux));
}
/** Return the superficial liquid velocity.
 * @customfunction SUPERFICIAL_LIQUID_VELOCITY
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @returns Velocity (m/s). */
export function superficial_liquid_velocity(x: number, phases: Phases, mass_flux: number): number {
  return call((): number => engine().f64.superficialLiquidVelocity(x, phases, mass_flux));
}
/** Return equilibrium quality without clamping to [0, 1].
 * @customfunction EQUILIBRIUM_QUALITY
 * @param enthalpy Mixture specific enthalpy (J/kg), finite.
 * @param h_liquid Saturated liquid specific enthalpy (J/kg), finite.
 * @param h_gas Saturated gas specific enthalpy (J/kg), finite > h_liquid.
 * @returns Value (unitless). */
export function equilibrium_quality(enthalpy: number, h_liquid: number, h_gas: number): number {
  return call((): number => engine().f64.equilibriumQuality(enthalpy, h_liquid, h_gas));
}
/** Return quality from void fraction and slip.
 * @customfunction SLIP_QUALITY
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param slip Gas/liquid velocity ratio (unitless), finite > 0.
 * @returns Value (unitless). */
export function slip_quality(alpha: number, phases: Phases, slip: number): number {
  return call((): number => engine().f64.slipQuality(alpha, phases, slip));
}
/** Return the gas-to-liquid velocity ratio.
 * @customfunction SLIP_RATIO
 * @param x Mass fraction (unitless), finite in (0, 1).
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Value (unitless). */
export function slip_ratio(x: number, alpha: number, phases: Phases): number {
  return call((): number => engine().f64.slipRatio(x, alpha, phases));
}
/** Return Friedel’s liquid-only multiplier.
 * @customfunction FRIEDEL_MULTIPLIER
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param f_liquid_only Whole-flow liquid friction factor (unitless), finite > 0; same convention as gas.
 * @param f_gas_only Whole-flow gas friction factor (unitless), finite > 0; same convention as liquid.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Value (unitless). */
export function friedel_multiplier(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  diameter: number,
  f_liquid_only: number,
  f_gas_only: number,
  g: number,
): number {
  return call((): number =>
    engine().f64.friedelMultiplier(
      x,
      phases,
      sigma,
      mass_flux,
      diameter,
      f_liquid_only,
      f_gas_only,
      g,
    ),
  );
}
/** Return the two-phase Froude number.
 * @customfunction TWO_PHASE_FROUDE_NUMBER
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param density Density (kg/m^3), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Value (unitless). */
export function two_phase_froude_number(
  mass_flux: number,
  density: number,
  diameter: number,
  g: number,
): number {
  return call((): number => engine().f64.twoPhaseFroudeNumber(mass_flux, density, diameter, g));
}
/** Return the two-phase Weber number.
 * @customfunction TWO_PHASE_WEBER_NUMBER
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param density Density (kg/m^3), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param sigma Surface tension (N/m), finite > 0.
 * @returns Value (unitless). */
export function two_phase_weber_number(
  mass_flux: number,
  density: number,
  diameter: number,
  sigma: number,
): number {
  return call((): number => engine().f64.twoPhaseWeberNumber(mass_flux, density, diameter, sigma));
}
/** Return the single-phase frictional gradient.
 * @customfunction FRICTION_GRADIENT
 * @param darcy_f Darcy friction factor (unitless), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param density Density (kg/m^3), finite > 0.
 * @returns Gradient (Pa/m). */
export function friction_gradient(
  darcy_f: number,
  mass_flux: number,
  diameter: number,
  density: number,
): number {
  return call((): number => engine().f64.frictionGradient(darcy_f, mass_flux, diameter, density));
}
/** Return the Muller-Steinhagen-Heck frictional gradient.
 * @customfunction MULLER_STEINHAGEN_HECK_GRADIENT
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite >= 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite >= 0.
 * @returns Gradient (Pa/m). */
export function muller_steinhagen_heck_gradient(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
): number {
  return call((): number =>
    engine().f64.mullerSteinhagenHeckGradient(x, dp_liquid_only, dp_gas_only),
  );
}
/** Return Gronnerud’s friction multiplier.
 * @customfunction GRONNERUD_MULTIPLIER
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Value (unitless). */
export function gronnerud_multiplier(
  x: number,
  phases: Phases,
  mass_flux: number,
  diameter: number,
  g: number,
): number {
  return call((): number => engine().f64.gronnerudMultiplier(x, phases, mass_flux, diameter, g));
}
/** Return Gronnerud’s frictional gradient.
 * @customfunction GRONNERUD_GRADIENT
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite >= 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Gradient (Pa/m). */
export function gronnerud_gradient(
  x: number,
  phases: Phases,
  dp_liquid_only: number,
  mass_flux: number,
  diameter: number,
  g: number,
): number {
  return call((): number =>
    engine().f64.gronnerudGradient(x, phases, dp_liquid_only, mass_flux, diameter, g),
  );
}
/** Return the void-weighted mixture density.
 * @customfunction VOID_WEIGHTED_DENSITY
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Density (kg/m^3). */
export function void_weighted_density(alpha: number, phases: Phases): number {
  return call(() => engine().f64.voidWeightedDensity(alpha, phases));
}
/** Return the effective density for momentum transport.
 * @customfunction MOMENTUM_DENSITY
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Density (kg/m^3). */
export function momentum_density(x: number, alpha: number, phases: Phases): number {
  return call(() => engine().f64.momentumDensity(x, alpha, phases));
}
/** Return the pressure change between separated-flow states.
 * @customfunction ACCELERATION_PRESSURE_CHANGE
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_in Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha_in Void fraction (unitless), finite in (0, 1).
 * @param phases_in [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_out Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha_out Void fraction (unitless), finite in (0, 1).
 * @param phases_out [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Pressure change (Pa); positive when momentum density falls. */
export function acceleration_pressure_change(
  mass_flux: number,
  x_in: number,
  alpha_in: number,
  phases_in: Phases,
  x_out: number,
  alpha_out: number,
  phases_out: Phases,
): number {
  return call(() =>
    engine().f64.accelerationPressureChange(
      mass_flux,
      x_in,
      alpha_in,
      phases_in,
      x_out,
      alpha_out,
      phases_out,
    ),
  );
}
/** Return the pressure change between homogeneous states.
 * @customfunction HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_in Gas mass fraction (unitless), finite in [0, 1].
 * @param phases_in [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_out Gas mass fraction (unitless), finite in [0, 1].
 * @param phases_out [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Pressure change (Pa); positive when momentum density falls. */
export function homogeneous_acceleration_pressure_change(
  mass_flux: number,
  x_in: number,
  phases_in: Phases,
  x_out: number,
  phases_out: Phases,
): number {
  return call(() =>
    engine().f64.homogeneousAccelerationPressureChange(
      mass_flux,
      x_in,
      phases_in,
      x_out,
      phases_out,
    ),
  );
}
/** Return the hydrostatic pressure gradient.
 * @customfunction HYDROSTATIC_GRADIENT
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param sin_angle Sine of upward inclination (unitless), finite in [-1, 1].
 * @returns Gradient (Pa/m). */
export function hydrostatic_gradient(
  alpha: number,
  phases: Phases,
  g: number,
  sin_angle: number,
): number {
  return call(() => engine().f64.hydrostaticGradient(alpha, phases, g, sin_angle));
}
/** Return the true gas velocity.
 * @customfunction GAS_VELOCITY
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @returns Velocity (m/s). */
export function gas_velocity(x: number, alpha: number, phases: Phases, mass_flux: number): number {
  return call(() => engine().f64.gasVelocity(x, alpha, phases, mass_flux));
}
/** Return the true liquid velocity.
 * @customfunction LIQUID_VELOCITY
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @returns Velocity (m/s). */
export function liquid_velocity(
  x: number,
  alpha: number,
  phases: Phases,
  mass_flux: number,
): number {
  return call(() => engine().f64.liquidVelocity(x, alpha, phases, mass_flux));
}
/** Return the drift-flux gas void fraction.
 * @customfunction DRIFT_FLUX_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param c0 Distribution parameter (unitless), finite >= 1.
 * @param drift_velocity Drift velocity (m/s), finite >= 0.
 * @returns Gas area fraction (unitless). */
export function drift_flux_void_fraction(
  x: number,
  phases: Phases,
  mass_flux: number,
  c0: number,
  drift_velocity: number,
): number {
  return call(() => engine().f64.driftFluxVoidFraction(x, phases, mass_flux, c0, drift_velocity));
}
/** Return the Rouhani-Axelsson void fraction in Steiner’s form.
 * @customfunction ROUHANI_AXELSSON_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Gas area fraction (unitless). */
export function rouhani_axelsson_void_fraction(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  g: number,
): number {
  return call(() => engine().f64.rouhaniAxelssonVoidFraction(x, phases, sigma, mass_flux, g));
}
/** Return the Gregory-Scott gas void fraction.
 * @customfunction GREGORY_SCOTT_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function gregory_scott_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.gregoryScottVoidFraction(x, phases));
}
/** Return the Nicklin-Wilkes-Davidson gas void fraction.
 * @customfunction NICKLIN_WILKES_DAVIDSON_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Gas area fraction (unitless). */
export function nicklin_wilkes_davidson_void_fraction(
  x: number,
  phases: Phases,
  mass_flux: number,
  diameter: number,
  g: number,
): number {
  return call(() =>
    engine().f64.nicklinWilkesDavidsonVoidFraction(x, phases, mass_flux, diameter, g),
  );
}
/** Return the Dix gas void fraction.
 * @customfunction DIX_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Gas area fraction (unitless). */
export function dix_void_fraction(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  g: number,
): number {
  return call(() => engine().f64.dixVoidFraction(x, phases, sigma, mass_flux, g));
}
/** Return the Rouhani-Axelsson II gas void fraction.
 * @customfunction ROUHANI_AXELSSON_2_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @returns Gas area fraction (unitless). */
export function rouhani_axelsson_2_void_fraction(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  diameter: number,
  g: number,
): number {
  return call(() =>
    engine().f64.rouhaniAxelsson2VoidFraction(x, phases, sigma, mass_flux, diameter, g),
  );
}
/** Return the Zivi gas void fraction.
 * @customfunction ZIVI_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function zivi_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.ziviVoidFraction(x, phases));
}
/** Return the Chisholm gas void fraction.
 * @customfunction CHISHOLM_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function chisholm_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.chisholmVoidFraction(x, phases));
}
/** Return the Smith gas void fraction with K = 0.4.
 * @customfunction SMITH_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function smith_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.smithVoidFraction(x, phases));
}
/** Return the Armand gas void fraction.
 * @customfunction ARMAND_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function armand_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.armandVoidFraction(x, phases));
}
/** Return the Lockhart-Martinelli gas void fraction.
 * @customfunction LOCKHART_MARTINELLI_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function lockhart_martinelli_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.lockhartMartinelliVoidFraction(x, phases));
}
/** Return the Fauske gas void fraction.
 * @customfunction FAUSKE_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function fauske_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.fauskeVoidFraction(x, phases));
}
/** Return the Huq-Loth gas void fraction.
 * @customfunction HUQ_LOTH_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function huq_loth_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.huqLothVoidFraction(x, phases));
}
/** Return the Baroczy gas void fraction.
 * @customfunction BAROCZY_VOID_FRACTION
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @returns Gas area fraction (unitless). */
export function baroczy_void_fraction(x: number, phases: Phases): number {
  return call(() => engine().f64.baroczyVoidFraction(x, phases));
}

/** Estimate void fraction from quality and a supplied Thom factor.
 * @customfunction THOM_VOID_FRACTION
 * @param x Quality in [0, 1] (unitless).
 * @param gamma Thom factor, finite > 0 (unitless).
 * @returns A number: void fraction, dimensionless.
 */
export function thom_void_fraction(x: number, gamma: number): number {
  return call((): number => engine().f64.thomVoidFraction(x, gamma));
}

/** Estimate wall superheat for nucleate boiling of water.
 * @customfunction THOM_BOILING_SUPERHEAT
 * @param heat_flux Heat flux (W/m^2), finite >= 0; Cooper requires > 0.
 * @param pressure Pressure (Pa), finite >= 0.
 * @returns A number: wall superheat in K.
 */
export function thom_boiling_superheat(heat_flux: number, pressure: number): number {
  return call((): number => engine().f64.thomBoilingSuperheat(heat_flux, pressure));
}

/** Estimate the pool boiling heat transfer coefficient.
 * @customfunction COOPER_POOL_BOILING_HTC
 * @param p_r Reduced pressure (unitless), finite in (0, 1).
 * @param roughness_um Roughness (micrometres), finite > 0.
 * @param molar_mass Molar mass (g/mol), finite > 0.
 * @param heat_flux Heat flux (W/m^2), finite >= 0; Cooper requires > 0.
 * @returns A number: heat transfer coefficient in W/(m² K).
 */
export function cooper_pool_boiling_htc(
  p_r: number,
  roughness_um: number,
  molar_mass: number,
  heat_flux: number,
): number {
  return call((): number =>
    engine().f64.cooperPoolBoilingHtc(p_r, roughness_um, molar_mass, heat_flux),
  );
}

/** Find the convective enhancement factor for Chen boiling.
 * @customfunction CHEN_ENHANCEMENT_FACTOR
 * @param x_tt Martinelli parameter (unitless), finite > 0.
 * @returns A number: enhancement factor, dimensionless.
 */
export function chen_enhancement_factor(x_tt: number): number {
  return call((): number => engine().f64.chenEnhancementFactor(x_tt));
}

/** Find the suppression factor for Chen boiling.
 * @customfunction CHEN_SUPPRESSION_FACTOR
 * @param re_tp Scaled two-phase Reynolds number (unitless), finite >= 0.
 * @returns A number: suppression factor, dimensionless.
 */
export function chen_suppression_factor(re_tp: number): number {
  return call((): number => engine().f64.chenSuppressionFactor(re_tp));
}

/** Estimate heat transfer through a laminar condensate film on a vertical plate.
 * @customfunction NUSSELT_VERTICAL_CONDENSATION_HTC
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param mu_liquid Liquid viscosity (Pa s), finite > 0.
 * @param k_liquid Liquid conductivity (W/(m K)), finite > 0.
 * @param h_fg Latent heat (J/kg), finite > 0.
 * @param g Gravity (m/s^2), finite > 0.
 * @param length Plate height (m), finite > 0.
 * @param delta_t Wall subcooling (K), finite > 0.
 * @returns A number: heat transfer coefficient in W/(m² K).
 */
export function nusselt_vertical_condensation_htc(
  rho_liquid: number,
  rho_gas: number,
  mu_liquid: number,
  k_liquid: number,
  h_fg: number,
  g: number,
  length: number,
  delta_t: number,
): number {
  return call((): number =>
    engine().f64.nusseltVerticalCondensationHtc(
      rho_liquid,
      rho_gas,
      mu_liquid,
      k_liquid,
      h_fg,
      g,
      length,
      delta_t,
    ),
  );
}

/** Estimate the heat transfer coefficient during in-tube condensation.
 * @customfunction SHAH_CONDENSATION_HTC
 * @param h_liquid Liquid-only coefficient (W/(m^2 K)), finite >= 0.
 * @param x Quality in [0, 1] (unitless).
 * @param p_r Reduced pressure (unitless), finite in (0, 1).
 * @returns A number: heat transfer coefficient in W/(m² K).
 */
export function shah_condensation_htc(h_liquid: number, x: number, p_r: number): number {
  return call((): number => engine().f64.shahCondensationHtc(h_liquid, x, p_r));
}

/** Find the critical to stagnation pressure ratio.
 * @customfunction CRITICAL_PRESSURE_RATIO_LEUNG
 * @param w Omega parameter (unitless), finite > 0.
 * @returns A number: pressure ratio, dimensionless.
 */
export function critical_pressure_ratio_leung(w: number): number {
  return call((): number => engine().f64.criticalPressureRatioLeung(w));
}

/** Estimate critical mass flux from the omega model.
 * @customfunction CRITICAL_MASS_FLUX_LEUNG
 * @param w Omega parameter (unitless), finite > 0.
 * @param p0 Stagnation pressure (Pa), finite > 0.
 * @param rho0 Stagnation density (kg/m^3), finite > 0.
 * @returns A number: mass flux in kg/(m² s).
 */
export function critical_mass_flux_leung(w: number, p0: number, rho0: number): number {
  return call((): number => engine().f64.criticalMassFluxLeung(w, p0, rho0));
}

/** Estimate critical slip using the square root of the density ratio.
 * @customfunction CRITICAL_SLIP_RATIO_FAUSKE
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @returns A number: slip ratio, dimensionless.
 */
export function critical_slip_ratio_fauske(rho_liquid: number, rho_gas: number): number {
  return call((): number => engine().f64.criticalSlipRatioFauske(rho_liquid, rho_gas));
}

/** Estimate critical slip using the cube root of the density ratio.
 * @customfunction CRITICAL_SLIP_RATIO_MOODY
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @returns A number: slip ratio, dimensionless.
 */
export function critical_slip_ratio_moody(rho_liquid: number, rho_gas: number): number {
  return call((): number => engine().f64.criticalSlipRatioMoody(rho_liquid, rho_gas));
}

/** Estimate a two-phase fitting pressure multiplier.
 * @customfunction FITTING_MULTIPLIER_HOMOGENEOUS
 * @param x Quality in [0, 1] (unitless).
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @returns A number: pressure multiplier, dimensionless.
 */
export function fitting_multiplier_homogeneous(
  x: number,
  rho_liquid: number,
  rho_gas: number,
): number {
  return call((): number => engine().f64.fittingMultiplierHomogeneous(x, rho_liquid, rho_gas));
}

/** Estimate a fitting pressure multiplier with a supplied Chisholm coefficient.
 * @customfunction FITTING_MULTIPLIER_CHISHOLM
 * @param x Quality in [0, 1] (unitless).
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param b Chisholm coefficient (unitless), finite >= 0.
 * @returns A number: pressure multiplier, dimensionless.
 */
export function fitting_multiplier_chisholm(
  x: number,
  rho_liquid: number,
  rho_gas: number,
  b: number,
): number {
  return call((): number => engine().f64.fittingMultiplierChisholm(x, rho_liquid, rho_gas, b));
}
