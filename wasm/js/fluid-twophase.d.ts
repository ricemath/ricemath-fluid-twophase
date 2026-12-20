// Declarations of fluid-twophase.js, written by hand.

/** Four values as a list or as an object. */
export type Phases =
  | readonly [number, number, number, number]
  | { rho_liquid: number; rho_gas: number; mu_liquid: number; mu_gas: number };

/** Result of a function that gives more than one value. */
export type ResultList = readonly number[];

/** Status codes: the C library kinds and the refused call of the module. */
export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

/** Error of a call. */
export class FluidTwophaseError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  /** Numeric status. */
  status: number;
  /** Name of the status, for example `invalid_input`. */
  code: string;
  /** Name of the failing input (the detail field), or an empty string. */
  input: string;
  /** Reason text of the detail record. */
  reason: string;
}

export interface Functions {
  homogeneousVoidFraction(x: number, phases: Phases): number;
  homogeneousDensity(x: number, phases: Phases): number;
  mcadamsViscosity(x: number, phases: Phases): number;
  lockhartMartinelliXtt(x: number, phases: Phases): number;
  slipVoidFraction(x: number, phases: Phases, slip: number): number;
  ziviVoidFraction(x: number, phases: Phases): number;
  chisholmVoidFraction(x: number, phases: Phases): number;
  smithVoidFraction(x: number, phases: Phases): number;
  armandVoidFraction(x: number, phases: Phases): number;
  lockhartMartinelliVoidFraction(x: number, phases: Phases): number;
  martinelliParameter(dpLiquid: number, dpGas: number): number;
  chisholmLiquidMultiplier(martinelli: number, c: number): number;
  chisholmGasMultiplier(martinelli: number, c: number): number;
  lockhartMartinelliGradient(dpLiquid: number, dpGas: number, c: number): number;
  equilibriumQuality(enthalpy: number, hLiquid: number, hGas: number): number;
  twoPhaseFroudeNumber(massFlux: number, density: number, diameter: number, g: number): number;
  twoPhaseWeberNumber(massFlux: number, density: number, diameter: number, sigma: number): number;
  frictionGradient(darcyF: number, massFlux: number, diameter: number, density: number): number;
  mullerSteinhagenHeckGradient(x: number, dpLiquidOnly: number, dpGasOnly: number): number;
  superficialGasVelocity(x: number, phases: Phases, massFlux: number): number;
  superficialLiquidVelocity(x: number, phases: Phases, massFlux: number): number;
  slipQuality(alpha: number, phases: Phases, slip: number): number;
  slipRatio(x: number, alpha: number, phases: Phases): number;
  friedelMultiplier(x: number, phases: Phases, sigma: number, massFlux: number, diameter: number, fLiquidOnly: number, fGasOnly: number, g: number): number;
  voidWeightedDensity(alpha: number, phases: Phases): number;
  momentumDensity(x: number, alpha: number, phases: Phases): number;
  hydrostaticGradient(alpha: number, phases: Phases, g: number, sinAngle: number): number;
  gasVelocity(x: number, alpha: number, phases: Phases, massFlux: number): number;
  liquidVelocity(x: number, alpha: number, phases: Phases, massFlux: number): number;
  driftFluxVoidFraction(x: number, phases: Phases, massFlux: number, c0: number, driftVelocity: number): number;
  rouhaniAxelssonVoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, g: number): number;
  chisholmBCoefficient(gamma: number, massFlux: number): number;
  chisholmBMultiplier(x: number, dpLiquidOnly: number, dpGasOnly: number, massFlux: number): number;
  chisholmBGradient(x: number, dpLiquidOnly: number, dpGasOnly: number, massFlux: number): number;
  driftFluxQuality(alpha: number, phases: Phases, massFlux: number, c0: number, driftVelocity: number): number;
  totalSuperficialVelocity(x: number, phases: Phases, massFlux: number): number;
  fauskeVoidFraction(x: number, phases: Phases): number;
  huqLothVoidFraction(x: number, phases: Phases): number;
  baroczyVoidFraction(x: number, phases: Phases): number;
  gronnerudMultiplier(x: number, phases: Phases, massFlux: number, diameter: number, g: number): number;
  gronnerudGradient(x: number, phases: Phases, dpLiquidOnly: number, massFlux: number, diameter: number, g: number): number;
  gregoryScottVoidFraction(x: number, phases: Phases): number;
  nicklinWilkesDavidsonVoidFraction(x: number, phases: Phases, massFlux: number, diameter: number, g: number): number;
  dixVoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, g: number): number;
  rouhaniAxelsson2VoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, diameter: number, g: number): number;
  accelerationPressureChange(massFlux: number, xIn: number, alphaIn: number, phasesIn: Phases, xOut: number, alphaOut: number, phasesOut: Phases): number;
  homogeneousAccelerationPressureChange(massFlux: number, xIn: number, phasesIn: Phases, xOut: number, phasesOut: Phases): number;
}

/** Scalar boiling, condensation, critical-flow and fitting functions, in SI units. */
export interface ExpansionFunctions {
  thomVoidFraction(x: number, gamma: number): number;
  thomBoilingSuperheat(heatFlux: number, pressure: number): number;
  cooperPoolBoilingHtc(pR: number, roughnessUm: number, molarMass: number, heatFlux: number): number;
  chenEnhancementFactor(xTt: number): number;
  chenSuppressionFactor(reTp: number): number;
  nusseltVerticalCondensationHtc(rhoLiquid: number, rhoGas: number, muLiquid: number, kLiquid: number, hFg: number, g: number, length: number, deltaT: number): number;
  shahCondensationHtc(hLiquid: number, x: number, pR: number): number;
  criticalPressureRatioLeung(w: number): number;
  criticalMassFluxLeung(w: number, p0: number, rho0: number): number;
  criticalSlipRatioFauske(rhoLiquid: number, rhoGas: number): number;
  criticalSlipRatioMoody(rhoLiquid: number, rhoGas: number): number;
  fittingMultiplierHomogeneous(x: number, rhoLiquid: number, rhoGas: number): number;
  fittingMultiplierChisholm(x: number, rhoLiquid: number, rhoGas: number, b: number): number;
}

/** One precision: a call by name and one member per function. */
export interface Precision extends Functions, ExpansionFunctions {
  call(name: string, args: ReadonlyArray<number | Phases>): number | ResultList;
}

export interface Loaded {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Precision;
  f32: Precision;
}

/** Loads the module; with no argument, the module file packaged next to the wrapper. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Loaded>;
