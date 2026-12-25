import type {
  Input,
  Measured,
  Phases,
  PhasesInput,
  UncertainResult,
} from "../../wasm/js/fluid-twophase.js";
import { call, engine, unavailable } from "./engine.ts";

/** One row of a cell range: value, standard deviation, note. */
export type Row = (number | string)[][];

/** An empty cell counts as a standard deviation of 0; any other value goes to the library unchanged. */
function deviation(value: unknown): number {
  return value === "" || value === null || value === undefined ? 0 : (value as number);
}

function measured(value: number, std_dev: number): Measured {
  return { value, stdDev: deviation(std_dev) };
}

/** Read four values from a range (2 by 2, a row, a column) in the order of Phases. */
function four(range: unknown): unknown[] {
  if (Array.isArray(range)) return (range as unknown[]).flat();
  const named = range as Record<string, unknown>;
  return [named.rho_liquid, named.rho_gas, named.mu_liquid, named.mu_gas];
}

function phases_input(values: Phases, devs: Phases): PhasesInput {
  const v = four(values) as number[];
  const d = four(devs) as number[];
  const at = (i: number): Input => measured(v[i] ?? Number.NaN, d[i] ?? 0);
  return [at(0), at(1), at(2), at(3)];
}

/** The value, the standard deviation and the note of a result; an unavailable output is #N/A with the reason. */
function row(result: UncertainResult): Row {
  const reason = result.unavailable.stdDev;
  if (reason !== undefined || result.stdDev === null)
    return unavailable(reason ?? "std_dev is not available");
  const warning = result.warnings[0];
  return [[result.value, result.stdDev, warning ? `near_limit: ${warning.input}` : ""]];
}

/**
 * Return the gas void fraction from quality and slip ratio, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SLIP_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive; gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @param slip Gas velocity over liquid velocity (unitless), finite and greater than zero.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param slip_std_dev Standard deviation of slip, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function slip_void_fraction_u(
  x: number,
  phases: Phases,
  slip: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  slip_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.slipVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(slip, slip_std_dev),
      ),
    ),
  );
}

/**
 * Return the homogeneous gas void fraction at equal phase velocities, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction HOMOGENEOUS_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive; gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function homogeneous_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.homogeneousVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the density of the homogeneous mixture, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction HOMOGENEOUS_DENSITY_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive; gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function homogeneous_density_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.homogeneousDensity(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the McAdams dynamic viscosity of the homogeneous mixture, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction MCADAMS_VISCOSITY_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases Liquid/gas densities (kg/m^3) and dynamic viscosities (Pa s), finite and positive; gas density must be below liquid density and gas viscosity at most liquid viscosity, in rho_liquid, rho_gas, mu_liquid, mu_gas order.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function mcadams_viscosity_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.mcadamsViscosity(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the turbulent-turbulent Lockhart-Martinelli parameter, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction LOCKHART_MARTINELLI_XTT_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function lockhart_martinelli_xtt_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.lockhartMartinelliXtt(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the Martinelli parameter from phase-alone gradients, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction MARTINELLI_PARAMETER_U
 * @param dp_liquid Liquid phase gradient (Pa/m), finite >= 0.
 * @param dp_gas Gas phase gradient (Pa/m), finite > 0.
 * @param dp_liquid_std_dev Standard deviation of dp_liquid, in the unit of the input; an empty cell counts as 0.
 * @param dp_gas_std_dev Standard deviation of dp_gas, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function martinelli_parameter_u(
  dp_liquid: number,
  dp_gas: number,
  dp_liquid_std_dev: number,
  dp_gas_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.martinelliParameter(
        measured(dp_liquid, dp_liquid_std_dev),
        measured(dp_gas, dp_gas_std_dev),
      ),
    ),
  );
}

/**
 * Return Chisholm’s liquid phase multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_LIQUID_MULTIPLIER_U
 * @param martinelli Martinelli parameter (unitless), finite > 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @param martinelli_std_dev Standard deviation of martinelli, in the unit of the input; an empty cell counts as 0.
 * @param c_std_dev Standard deviation of c, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_liquid_multiplier_u(
  martinelli: number,
  c: number,
  martinelli_std_dev: number,
  c_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmLiquidMultiplier(
        measured(martinelli, martinelli_std_dev),
        measured(c, c_std_dev),
      ),
    ),
  );
}

/**
 * Return Chisholm’s gas phase multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_GAS_MULTIPLIER_U
 * @param martinelli Martinelli parameter (unitless), finite >= 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @param martinelli_std_dev Standard deviation of martinelli, in the unit of the input; an empty cell counts as 0.
 * @param c_std_dev Standard deviation of c, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_gas_multiplier_u(
  martinelli: number,
  c: number,
  martinelli_std_dev: number,
  c_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmGasMultiplier(
        measured(martinelli, martinelli_std_dev),
        measured(c, c_std_dev),
      ),
    ),
  );
}

/**
 * Return the Lockhart-Martinelli frictional gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction LOCKHART_MARTINELLI_GRADIENT_U
 * @param dp_liquid Liquid phase gradient (Pa/m), finite >= 0.
 * @param dp_gas Gas phase gradient (Pa/m), finite >= 0.
 * @param c Chisholm coefficient (unitless), finite >= 0.
 * @param dp_liquid_std_dev Standard deviation of dp_liquid, in the unit of the input; an empty cell counts as 0.
 * @param dp_gas_std_dev Standard deviation of dp_gas, in the unit of the input; an empty cell counts as 0.
 * @param c_std_dev Standard deviation of c, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function lockhart_martinelli_gradient_u(
  dp_liquid: number,
  dp_gas: number,
  c: number,
  dp_liquid_std_dev: number,
  dp_gas_std_dev: number,
  c_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.lockhartMartinelliGradient(
        measured(dp_liquid, dp_liquid_std_dev),
        measured(dp_gas, dp_gas_std_dev),
        measured(c, c_std_dev),
      ),
    ),
  );
}

/**
 * Return Chisholm’s piecewise B coefficient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_B_COEFFICIENT_U
 * @param gamma Square-root gas-only/liquid-only gradient ratio (unitless), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param gamma_std_dev Standard deviation of gamma, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_b_coefficient_u(
  gamma: number,
  mass_flux: number,
  gamma_std_dev: number,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmBCoefficient(
        measured(gamma, gamma_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return Chisholm’s B-method liquid-only multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_B_MULTIPLIER_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite > 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param dp_liquid_only_std_dev Standard deviation of dp_liquid_only, in the unit of the input; an empty cell counts as 0.
 * @param dp_gas_only_std_dev Standard deviation of dp_gas_only, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_b_multiplier_u(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
  mass_flux: number,
  x_std_dev: number,
  dp_liquid_only_std_dev: number,
  dp_gas_only_std_dev: number,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmBMultiplier(
        measured(x, x_std_dev),
        measured(dp_liquid_only, dp_liquid_only_std_dev),
        measured(dp_gas_only, dp_gas_only_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return Chisholm’s B-method frictional gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_B_GRADIENT_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite > 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param dp_liquid_only_std_dev Standard deviation of dp_liquid_only, in the unit of the input; an empty cell counts as 0.
 * @param dp_gas_only_std_dev Standard deviation of dp_gas_only, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_b_gradient_u(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
  mass_flux: number,
  x_std_dev: number,
  dp_liquid_only_std_dev: number,
  dp_gas_only_std_dev: number,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmBGradient(
        measured(x, x_std_dev),
        measured(dp_liquid_only, dp_liquid_only_std_dev),
        measured(dp_gas_only, dp_gas_only_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return quality from the drift-flux void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction DRIFT_FLUX_QUALITY_U
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param c0 Distribution parameter (unitless), finite >= 1.
 * @param drift_velocity Drift velocity (m/s), finite >= 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param c0_std_dev Standard deviation of c0, in the unit of the input; an empty cell counts as 0.
 * @param drift_velocity_std_dev Standard deviation of drift_velocity, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function drift_flux_quality_u(
  alpha: number,
  phases: Phases,
  mass_flux: number,
  c0: number,
  drift_velocity: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
  c0_std_dev: number,
  drift_velocity_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.driftFluxQuality(
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(c0, c0_std_dev),
        measured(drift_velocity, drift_velocity_std_dev),
      ),
    ),
  );
}

/**
 * Return the sum of phase superficial velocities, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction TOTAL_SUPERFICIAL_VELOCITY_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function total_superficial_velocity_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.totalSuperficialVelocity(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return the superficial gas velocity, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SUPERFICIAL_GAS_VELOCITY_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function superficial_gas_velocity_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.superficialGasVelocity(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return the superficial liquid velocity, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SUPERFICIAL_LIQUID_VELOCITY_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function superficial_liquid_velocity_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.superficialLiquidVelocity(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return equilibrium quality without clamping to [0, 1], with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction EQUILIBRIUM_QUALITY_U
 * @param enthalpy Mixture specific enthalpy (J/kg), finite.
 * @param h_liquid Saturated liquid specific enthalpy (J/kg), finite.
 * @param h_gas Saturated gas specific enthalpy (J/kg), finite > h_liquid.
 * @param enthalpy_std_dev Standard deviation of enthalpy, in the unit of the input; an empty cell counts as 0.
 * @param h_liquid_std_dev Standard deviation of h_liquid, in the unit of the input; an empty cell counts as 0.
 * @param h_gas_std_dev Standard deviation of h_gas, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function equilibrium_quality_u(
  enthalpy: number,
  h_liquid: number,
  h_gas: number,
  enthalpy_std_dev: number,
  h_liquid_std_dev: number,
  h_gas_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.equilibriumQuality(
        measured(enthalpy, enthalpy_std_dev),
        measured(h_liquid, h_liquid_std_dev),
        measured(h_gas, h_gas_std_dev),
      ),
    ),
  );
}

/**
 * Return quality from void fraction and slip, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SLIP_QUALITY_U
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param slip Gas/liquid velocity ratio (unitless), finite > 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param slip_std_dev Standard deviation of slip, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function slip_quality_u(
  alpha: number,
  phases: Phases,
  slip: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
  slip_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.slipQuality(
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
        measured(slip, slip_std_dev),
      ),
    ),
  );
}

/**
 * Return the gas-to-liquid velocity ratio, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SLIP_RATIO_U
 * @param x Mass fraction (unitless), finite in (0, 1).
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function slip_ratio_u(
  x: number,
  alpha: number,
  phases: Phases,
  x_std_dev: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.slipRatio(
        measured(x, x_std_dev),
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return Friedel’s liquid-only multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction FRIEDEL_MULTIPLIER_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param f_liquid_only Whole-flow liquid friction factor (unitless), finite > 0; same convention as gas.
 * @param f_gas_only Whole-flow gas friction factor (unitless), finite > 0; same convention as liquid.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param sigma_std_dev Standard deviation of sigma, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param f_liquid_only_std_dev Standard deviation of f_liquid_only, in the unit of the input; an empty cell counts as 0.
 * @param f_gas_only_std_dev Standard deviation of f_gas_only, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function friedel_multiplier_u(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  diameter: number,
  f_liquid_only: number,
  f_gas_only: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  sigma_std_dev: number,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  f_liquid_only_std_dev: number,
  f_gas_only_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.friedelMultiplier(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(sigma, sigma_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(f_liquid_only, f_liquid_only_std_dev),
        measured(f_gas_only, f_gas_only_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the two-phase Froude number, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction TWO_PHASE_FROUDE_NUMBER_U
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param density Density (kg/m^3), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param density_std_dev Standard deviation of density, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function two_phase_froude_number_u(
  mass_flux: number,
  density: number,
  diameter: number,
  g: number,
  mass_flux_std_dev: number,
  density_std_dev: number,
  diameter_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.twoPhaseFroudeNumber(
        measured(mass_flux, mass_flux_std_dev),
        measured(density, density_std_dev),
        measured(diameter, diameter_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the two-phase Weber number, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction TWO_PHASE_WEBER_NUMBER_U
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param density Density (kg/m^3), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param density_std_dev Standard deviation of density, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param sigma_std_dev Standard deviation of sigma, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function two_phase_weber_number_u(
  mass_flux: number,
  density: number,
  diameter: number,
  sigma: number,
  mass_flux_std_dev: number,
  density_std_dev: number,
  diameter_std_dev: number,
  sigma_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.twoPhaseWeberNumber(
        measured(mass_flux, mass_flux_std_dev),
        measured(density, density_std_dev),
        measured(diameter, diameter_std_dev),
        measured(sigma, sigma_std_dev),
      ),
    ),
  );
}

/**
 * Return the single-phase frictional gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction FRICTION_GRADIENT_U
 * @param darcy_f Darcy friction factor (unitless), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param density Density (kg/m^3), finite > 0.
 * @param darcy_f_std_dev Standard deviation of darcy_f, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param density_std_dev Standard deviation of density, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function friction_gradient_u(
  darcy_f: number,
  mass_flux: number,
  diameter: number,
  density: number,
  darcy_f_std_dev: number,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  density_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.frictionGradient(
        measured(darcy_f, darcy_f_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(density, density_std_dev),
      ),
    ),
  );
}

/**
 * Return the Muller-Steinhagen-Heck frictional gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction MULLER_STEINHAGEN_HECK_GRADIENT_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite >= 0.
 * @param dp_gas_only Whole-flow gas-only gradient (Pa/m), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param dp_liquid_only_std_dev Standard deviation of dp_liquid_only, in the unit of the input; an empty cell counts as 0.
 * @param dp_gas_only_std_dev Standard deviation of dp_gas_only, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function muller_steinhagen_heck_gradient_u(
  x: number,
  dp_liquid_only: number,
  dp_gas_only: number,
  x_std_dev: number,
  dp_liquid_only_std_dev: number,
  dp_gas_only_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.mullerSteinhagenHeckGradient(
        measured(x, x_std_dev),
        measured(dp_liquid_only, dp_liquid_only_std_dev),
        measured(dp_gas_only, dp_gas_only_std_dev),
      ),
    ),
  );
}

/**
 * Return Gronnerud’s friction multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction GRONNERUD_MULTIPLIER_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function gronnerud_multiplier_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  diameter: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.gronnerudMultiplier(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return Gronnerud’s frictional gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction GRONNERUD_GRADIENT_U
 * @param x Mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param dp_liquid_only Whole-flow liquid-only gradient (Pa/m), finite >= 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param dp_liquid_only_std_dev Standard deviation of dp_liquid_only, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function gronnerud_gradient_u(
  x: number,
  phases: Phases,
  dp_liquid_only: number,
  mass_flux: number,
  diameter: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  dp_liquid_only_std_dev: number,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.gronnerudGradient(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(dp_liquid_only, dp_liquid_only_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the void-weighted mixture density, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction VOID_WEIGHTED_DENSITY_U
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function void_weighted_density_u(
  alpha: number,
  phases: Phases,
  alpha_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.voidWeightedDensity(
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the effective density for momentum transport, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction MOMENTUM_DENSITY_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function momentum_density_u(
  x: number,
  alpha: number,
  phases: Phases,
  x_std_dev: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.momentumDensity(
        measured(x, x_std_dev),
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the pressure change between separated-flow states, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction ACCELERATION_PRESSURE_CHANGE_U
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_in Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha_in Void fraction (unitless), finite in (0, 1).
 * @param phases_in [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_out Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha_out Void fraction (unitless), finite in (0, 1).
 * @param phases_out [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param x_in_std_dev Standard deviation of x_in, in the unit of the input; an empty cell counts as 0.
 * @param alpha_in_std_dev Standard deviation of alpha_in, in the unit of the input; an empty cell counts as 0.
 * @param phases_in_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param x_out_std_dev Standard deviation of x_out, in the unit of the input; an empty cell counts as 0.
 * @param alpha_out_std_dev Standard deviation of alpha_out, in the unit of the input; an empty cell counts as 0.
 * @param phases_out_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function acceleration_pressure_change_u(
  mass_flux: number,
  x_in: number,
  alpha_in: number,
  phases_in: Phases,
  x_out: number,
  alpha_out: number,
  phases_out: Phases,
  mass_flux_std_dev: number,
  x_in_std_dev: number,
  alpha_in_std_dev: number,
  phases_in_std_dev: Phases,
  x_out_std_dev: number,
  alpha_out_std_dev: number,
  phases_out_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.accelerationPressureChange(
        measured(mass_flux, mass_flux_std_dev),
        measured(x_in, x_in_std_dev),
        measured(alpha_in, alpha_in_std_dev),
        phases_input(phases_in, phases_in_std_dev),
        measured(x_out, x_out_std_dev),
        measured(alpha_out, alpha_out_std_dev),
        phases_input(phases_out, phases_out_std_dev),
      ),
    ),
  );
}

/**
 * Return the pressure change between homogeneous states, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE_U
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param x_in Gas mass fraction (unitless), finite in [0, 1].
 * @param phases_in [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_out Gas mass fraction (unitless), finite in [0, 1].
 * @param phases_out [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param x_in_std_dev Standard deviation of x_in, in the unit of the input; an empty cell counts as 0.
 * @param phases_in_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param x_out_std_dev Standard deviation of x_out, in the unit of the input; an empty cell counts as 0.
 * @param phases_out_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function homogeneous_acceleration_pressure_change_u(
  mass_flux: number,
  x_in: number,
  phases_in: Phases,
  x_out: number,
  phases_out: Phases,
  mass_flux_std_dev: number,
  x_in_std_dev: number,
  phases_in_std_dev: Phases,
  x_out_std_dev: number,
  phases_out_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.homogeneousAccelerationPressureChange(
        measured(mass_flux, mass_flux_std_dev),
        measured(x_in, x_in_std_dev),
        phases_input(phases_in, phases_in_std_dev),
        measured(x_out, x_out_std_dev),
        phases_input(phases_out, phases_out_std_dev),
      ),
    ),
  );
}

/**
 * Return the hydrostatic pressure gradient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction HYDROSTATIC_GRADIENT_U
 * @param alpha Void fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param sin_angle Sine of upward inclination (unitless), finite in [-1, 1].
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @param sin_angle_std_dev Standard deviation of sin_angle, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function hydrostatic_gradient_u(
  alpha: number,
  phases: Phases,
  g: number,
  sin_angle: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
  g_std_dev: number,
  sin_angle_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.hydrostaticGradient(
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
        measured(g, g_std_dev),
        measured(sin_angle, sin_angle_std_dev),
      ),
    ),
  );
}

/**
 * Return the true gas velocity, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction GAS_VELOCITY_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function gas_velocity_u(
  x: number,
  alpha: number,
  phases: Phases,
  mass_flux: number,
  x_std_dev: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.gasVelocity(
        measured(x, x_std_dev),
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return the true liquid velocity, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction LIQUID_VELOCITY_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param alpha Void fraction (unitless), finite in (0, 1).
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param alpha_std_dev Standard deviation of alpha, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function liquid_velocity_u(
  x: number,
  alpha: number,
  phases: Phases,
  mass_flux: number,
  x_std_dev: number,
  alpha_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.liquidVelocity(
        measured(x, x_std_dev),
        measured(alpha, alpha_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
      ),
    ),
  );
}

/**
 * Return the drift-flux gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction DRIFT_FLUX_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param c0 Distribution parameter (unitless), finite >= 1.
 * @param drift_velocity Drift velocity (m/s), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param c0_std_dev Standard deviation of c0, in the unit of the input; an empty cell counts as 0.
 * @param drift_velocity_std_dev Standard deviation of drift_velocity, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function drift_flux_void_fraction_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  c0: number,
  drift_velocity: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
  c0_std_dev: number,
  drift_velocity_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.driftFluxVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(c0, c0_std_dev),
        measured(drift_velocity, drift_velocity_std_dev),
      ),
    ),
  );
}

/**
 * Return the Rouhani-Axelsson void fraction in Steiner’s form, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction ROUHANI_AXELSSON_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param sigma_std_dev Standard deviation of sigma, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function rouhani_axelsson_void_fraction_u(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  sigma_std_dev: number,
  mass_flux_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.rouhaniAxelssonVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(sigma, sigma_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the Gregory-Scott gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction GREGORY_SCOTT_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function gregory_scott_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.gregoryScottVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the Nicklin-Wilkes-Davidson gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction NICKLIN_WILKES_DAVIDSON_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function nicklin_wilkes_davidson_void_fraction_u(
  x: number,
  phases: Phases,
  mass_flux: number,
  diameter: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.nicklinWilkesDavidsonVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the Dix gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction DIX_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param sigma_std_dev Standard deviation of sigma, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function dix_void_fraction_u(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  sigma_std_dev: number,
  mass_flux_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.dixVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(sigma, sigma_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the Rouhani-Axelsson II gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction ROUHANI_AXELSSON_2_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param sigma Surface tension (N/m), finite > 0.
 * @param mass_flux Mass flux (kg/(m^2 s)), finite > 0.
 * @param diameter Pipe diameter (m), finite > 0.
 * @param g Gravity acceleration (m/s^2), finite > 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @param sigma_std_dev Standard deviation of sigma, in the unit of the input; an empty cell counts as 0.
 * @param mass_flux_std_dev Standard deviation of mass_flux, in the unit of the input; an empty cell counts as 0.
 * @param diameter_std_dev Standard deviation of diameter, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function rouhani_axelsson_2_void_fraction_u(
  x: number,
  phases: Phases,
  sigma: number,
  mass_flux: number,
  diameter: number,
  g: number,
  x_std_dev: number,
  phases_std_dev: Phases,
  sigma_std_dev: number,
  mass_flux_std_dev: number,
  diameter_std_dev: number,
  g_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.rouhaniAxelsson2VoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
        measured(sigma, sigma_std_dev),
        measured(mass_flux, mass_flux_std_dev),
        measured(diameter, diameter_std_dev),
        measured(g, g_std_dev),
      ),
    ),
  );
}

/**
 * Return the Zivi gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction ZIVI_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function zivi_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.ziviVoidFraction(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the Chisholm gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHISHOLM_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chisholm_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.chisholmVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the Smith gas void fraction with K = 0.4, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SMITH_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function smith_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.smithVoidFraction(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the Armand gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction ARMAND_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function armand_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.armandVoidFraction(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the Lockhart-Martinelli gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction LOCKHART_MARTINELLI_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function lockhart_martinelli_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.lockhartMartinelliVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the Fauske gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction FAUSKE_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function fauske_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.fauskeVoidFraction(measured(x, x_std_dev), phases_input(phases, phases_std_dev)),
    ),
  );
}

/**
 * Return the Huq-Loth gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction HUQ_LOTH_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function huq_loth_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.huqLothVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Return the Baroczy gas void fraction, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction BAROCZY_VOID_FRACTION_U
 * @param x Gas mass fraction (unitless), finite in [0, 1].
 * @param phases [rho_liquid, rho_gas] (kg/m^3), [mu_liquid, mu_gas] (Pa s); finite > 0, rho_gas < rho_liquid, mu_gas <= mu_liquid.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param phases_std_dev Standard deviation of the four values of phases, in the same order, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function baroczy_void_fraction_u(
  x: number,
  phases: Phases,
  x_std_dev: number,
  phases_std_dev: Phases,
): Row {
  return call((): Row =>
    row(
      engine().f64.baroczyVoidFraction(
        measured(x, x_std_dev),
        phases_input(phases, phases_std_dev),
      ),
    ),
  );
}

/**
 * Estimate void fraction from quality and a supplied Thom factor, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction THOM_VOID_FRACTION_U
 * @param x Quality in [0, 1] (unitless).
 * @param gamma Thom factor, finite > 0 (unitless).
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param gamma_std_dev Standard deviation of gamma, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function thom_void_fraction_u(
  x: number,
  gamma: number,
  x_std_dev: number,
  gamma_std_dev: number,
): Row {
  return call((): Row =>
    row(engine().f64.thomVoidFraction(measured(x, x_std_dev), measured(gamma, gamma_std_dev))),
  );
}

/**
 * Estimate wall superheat for nucleate boiling of water, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction THOM_BOILING_SUPERHEAT_U
 * @param heat_flux Heat flux (W/m^2), finite >= 0; Cooper requires > 0.
 * @param pressure Pressure (Pa), finite >= 0.
 * @param heat_flux_std_dev Standard deviation of heat_flux, in the unit of the input; an empty cell counts as 0.
 * @param pressure_std_dev Standard deviation of pressure, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function thom_boiling_superheat_u(
  heat_flux: number,
  pressure: number,
  heat_flux_std_dev: number,
  pressure_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.thomBoilingSuperheat(
        measured(heat_flux, heat_flux_std_dev),
        measured(pressure, pressure_std_dev),
      ),
    ),
  );
}

/**
 * Estimate the pool boiling heat transfer coefficient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction COOPER_POOL_BOILING_HTC_U
 * @param p_r Reduced pressure (unitless), finite in (0, 1).
 * @param roughness_um Roughness (micrometres), finite > 0.
 * @param molar_mass Molar mass (g/mol), finite > 0.
 * @param heat_flux Heat flux (W/m^2), finite >= 0; Cooper requires > 0.
 * @param p_r_std_dev Standard deviation of p_r, in the unit of the input; an empty cell counts as 0.
 * @param roughness_um_std_dev Standard deviation of roughness_um, in the unit of the input; an empty cell counts as 0.
 * @param molar_mass_std_dev Standard deviation of molar_mass, in the unit of the input; an empty cell counts as 0.
 * @param heat_flux_std_dev Standard deviation of heat_flux, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function cooper_pool_boiling_htc_u(
  p_r: number,
  roughness_um: number,
  molar_mass: number,
  heat_flux: number,
  p_r_std_dev: number,
  roughness_um_std_dev: number,
  molar_mass_std_dev: number,
  heat_flux_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.cooperPoolBoilingHtc(
        measured(p_r, p_r_std_dev),
        measured(roughness_um, roughness_um_std_dev),
        measured(molar_mass, molar_mass_std_dev),
        measured(heat_flux, heat_flux_std_dev),
      ),
    ),
  );
}

/**
 * Find the convective enhancement factor for Chen boiling, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHEN_ENHANCEMENT_FACTOR_U
 * @param x_tt Martinelli parameter (unitless), finite > 0.
 * @param x_tt_std_dev Standard deviation of x_tt, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chen_enhancement_factor_u(
  x_tt: number,
  x_tt_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chenEnhancementFactor(
        measured(x_tt, x_tt_std_dev),
      ),
    ),
  );
}

/**
 * Find the suppression factor for Chen boiling, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CHEN_SUPPRESSION_FACTOR_U
 * @param re_tp Scaled two-phase Reynolds number (unitless), finite >= 0.
 * @param re_tp_std_dev Standard deviation of re_tp, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function chen_suppression_factor_u(
  re_tp: number,
  re_tp_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.chenSuppressionFactor(
        measured(re_tp, re_tp_std_dev),
      ),
    ),
  );
}

/**
 * Estimate critical mass flux from the omega model, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CRITICAL_MASS_FLUX_LEUNG_U
 * @param w Omega parameter (unitless), finite > 0.
 * @param p0 Stagnation pressure (Pa), finite > 0.
 * @param rho0 Stagnation density (kg/m^3), finite > 0.
 * @param w_std_dev Standard deviation of w, in the unit of the input; an empty cell counts as 0.
 * @param p0_std_dev Standard deviation of p0, in the unit of the input; an empty cell counts as 0.
 * @param rho0_std_dev Standard deviation of rho0, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function critical_mass_flux_leung_u(
  w: number,
  p0: number,
  rho0: number,
  w_std_dev: number,
  p0_std_dev: number,
  rho0_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.criticalMassFluxLeung(
        measured(w, w_std_dev),
        measured(p0, p0_std_dev),
        measured(rho0, rho0_std_dev),
      ),
    ),
  );
}

/**
 * Find the critical to stagnation pressure ratio, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CRITICAL_PRESSURE_RATIO_LEUNG_U
 * @param w Omega parameter (unitless), finite > 0.
 * @param w_std_dev Standard deviation of w, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function critical_pressure_ratio_leung_u(
  w: number,
  w_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.criticalPressureRatioLeung(
        measured(w, w_std_dev),
      ),
    ),
  );
}

/**
 * Estimate critical slip using the square root of the density ratio, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CRITICAL_SLIP_RATIO_FAUSKE_U
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param rho_liquid_std_dev Standard deviation of rho_liquid, in the unit of the input; an empty cell counts as 0.
 * @param rho_gas_std_dev Standard deviation of rho_gas, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function critical_slip_ratio_fauske_u(
  rho_liquid: number,
  rho_gas: number,
  rho_liquid_std_dev: number,
  rho_gas_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.criticalSlipRatioFauske(
        measured(rho_liquid, rho_liquid_std_dev),
        measured(rho_gas, rho_gas_std_dev),
      ),
    ),
  );
}

/**
 * Estimate critical slip using the cube root of the density ratio, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction CRITICAL_SLIP_RATIO_MOODY_U
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param rho_liquid_std_dev Standard deviation of rho_liquid, in the unit of the input; an empty cell counts as 0.
 * @param rho_gas_std_dev Standard deviation of rho_gas, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function critical_slip_ratio_moody_u(
  rho_liquid: number,
  rho_gas: number,
  rho_liquid_std_dev: number,
  rho_gas_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.criticalSlipRatioMoody(
        measured(rho_liquid, rho_liquid_std_dev),
        measured(rho_gas, rho_gas_std_dev),
      ),
    ),
  );
}

/**
 * Estimate a fitting pressure multiplier with a supplied Chisholm coefficient, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction FITTING_MULTIPLIER_CHISHOLM_U
 * @param x Quality in [0, 1] (unitless).
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param b Chisholm coefficient (unitless), finite >= 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param rho_liquid_std_dev Standard deviation of rho_liquid, in the unit of the input; an empty cell counts as 0.
 * @param rho_gas_std_dev Standard deviation of rho_gas, in the unit of the input; an empty cell counts as 0.
 * @param b_std_dev Standard deviation of b, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function fitting_multiplier_chisholm_u(
  x: number,
  rho_liquid: number,
  rho_gas: number,
  b: number,
  x_std_dev: number,
  rho_liquid_std_dev: number,
  rho_gas_std_dev: number,
  b_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.fittingMultiplierChisholm(
        measured(x, x_std_dev),
        measured(rho_liquid, rho_liquid_std_dev),
        measured(rho_gas, rho_gas_std_dev),
        measured(b, b_std_dev),
      ),
    ),
  );
}

/**
 * Estimate a two-phase fitting pressure multiplier, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction FITTING_MULTIPLIER_HOMOGENEOUS_U
 * @param x Quality in [0, 1] (unitless).
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param rho_liquid_std_dev Standard deviation of rho_liquid, in the unit of the input; an empty cell counts as 0.
 * @param rho_gas_std_dev Standard deviation of rho_gas, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function fitting_multiplier_homogeneous_u(
  x: number,
  rho_liquid: number,
  rho_gas: number,
  x_std_dev: number,
  rho_liquid_std_dev: number,
  rho_gas_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.fittingMultiplierHomogeneous(
        measured(x, x_std_dev),
        measured(rho_liquid, rho_liquid_std_dev),
        measured(rho_gas, rho_gas_std_dev),
      ),
    ),
  );
}

/**
 * Estimate heat transfer through a laminar condensate film on a vertical plate, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction NUSSELT_VERTICAL_CONDENSATION_HTC_U
 * @param rho_liquid Liquid density (kg/m^3), finite > 0 and >= gas density.
 * @param rho_gas Gas density (kg/m^3), finite > 0 and <= liquid density; Nusselt requires <.
 * @param mu_liquid Liquid viscosity (Pa s), finite > 0.
 * @param k_liquid Liquid conductivity (W/(m K)), finite > 0.
 * @param h_fg Latent heat (J/kg), finite > 0.
 * @param g Gravity (m/s^2), finite > 0.
 * @param length Plate height (m), finite > 0.
 * @param delta_t Wall subcooling (K), finite > 0.
 * @param rho_liquid_std_dev Standard deviation of rho_liquid, in the unit of the input; an empty cell counts as 0.
 * @param rho_gas_std_dev Standard deviation of rho_gas, in the unit of the input; an empty cell counts as 0.
 * @param mu_liquid_std_dev Standard deviation of mu_liquid, in the unit of the input; an empty cell counts as 0.
 * @param k_liquid_std_dev Standard deviation of k_liquid, in the unit of the input; an empty cell counts as 0.
 * @param h_fg_std_dev Standard deviation of h_fg, in the unit of the input; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in the unit of the input; an empty cell counts as 0.
 * @param length_std_dev Standard deviation of length, in the unit of the input; an empty cell counts as 0.
 * @param delta_t_std_dev Standard deviation of delta_t, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function nusselt_vertical_condensation_htc_u(
  rho_liquid: number,
  rho_gas: number,
  mu_liquid: number,
  k_liquid: number,
  h_fg: number,
  g: number,
  length: number,
  delta_t: number,
  rho_liquid_std_dev: number,
  rho_gas_std_dev: number,
  mu_liquid_std_dev: number,
  k_liquid_std_dev: number,
  h_fg_std_dev: number,
  g_std_dev: number,
  length_std_dev: number,
  delta_t_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.nusseltVerticalCondensationHtc(
        measured(rho_liquid, rho_liquid_std_dev),
        measured(rho_gas, rho_gas_std_dev),
        measured(mu_liquid, mu_liquid_std_dev),
        measured(k_liquid, k_liquid_std_dev),
        measured(h_fg, h_fg_std_dev),
        measured(g, g_std_dev),
        measured(length, length_std_dev),
        measured(delta_t, delta_t_std_dev),
      ),
    ),
  );
}

/**
 * Estimate the heat transfer coefficient during in-tube condensation, with standard deviations of the inputs. Returns a row: value, std_dev, note.
 * @customfunction SHAH_CONDENSATION_HTC_U
 * @param h_liquid Liquid-only coefficient (W/(m^2 K)), finite >= 0.
 * @param x Quality in [0, 1] (unitless).
 * @param p_r Reduced pressure (unitless), finite in (0, 1).
 * @param h_liquid_std_dev Standard deviation of h_liquid, in the unit of the input; an empty cell counts as 0.
 * @param x_std_dev Standard deviation of x, in the unit of the input; an empty cell counts as 0.
 * @param p_r_std_dev Standard deviation of p_r, in the unit of the input; an empty cell counts as 0.
 * @returns Row of value, standard deviation and note (empty, or a near_limit warning).
 */
export function shah_condensation_htc_u(
  h_liquid: number,
  x: number,
  p_r: number,
  h_liquid_std_dev: number,
  x_std_dev: number,
  p_r_std_dev: number,
): Row {
  return call((): Row =>
    row(
      engine().f64.shahCondensationHtc(
        measured(h_liquid, h_liquid_std_dev),
        measured(x, x_std_dev),
        measured(p_r, p_r_std_dev),
      ),
    ),
  );
}
