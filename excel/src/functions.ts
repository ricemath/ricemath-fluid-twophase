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
