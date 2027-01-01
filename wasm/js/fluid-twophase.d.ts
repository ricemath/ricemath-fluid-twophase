// Declarations of fluid-twophase.js.
import type { NumberForms } from "./number-forms.js";
export type Ratio = import("./number-forms.js").Ratio;
export type RatioInput = import("./number-forms.js").RatioInput;
export type RatioPhases = import("./number-forms.js").RatioPhases;

/** Four values as a list or as an object. */
export type Phases =
  | readonly [number, number, number, number]
  | { rho_liquid: number; rho_gas: number; mu_liquid: number; mu_gas: number };

/** A number with its standard deviation, in the unit of the value. Temperature deviations are differences. */
export interface Measured {
  value: number;
  stdDev: number;
}

/** A plain number, or a measured number. */
export type Input = number | Measured;

/** Four values as a list or as an object; each value may be measured. */
export type PhasesInput =
  | readonly [Input, Input, Input, Input]
  | { rho_liquid: Input; rho_gas: Input; mu_liquid: Input; mu_gas: Input };

/** A warning of an uncertain call: an input within two standard deviations of a limit or a seam. */
export interface UncertaintyWarning {
  readonly kind: 'near_limit';
  /** Name of the input, for example `x` or `rho_liquid`. */
  readonly input: string;
}

/**
 * Result of a call with a measured input. The inputs are independent. `gradient` has one partial
 * derivative for each flattened input (the four phase values count as four), also for an exact input.
 * `stdDev` and `gradient` are null when the reason is in `unavailable`.
 */
export interface UncertainResult {
  readonly value: number;
  readonly stdDev: number | null;
  readonly gradient: readonly number[] | null;
  readonly warnings: readonly UncertaintyWarning[];
  readonly unavailable: { readonly stdDev?: string; readonly gradient?: string };
}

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
  homogeneousVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  homogeneousDensity(x: number, phases: Phases): number;
  homogeneousDensity(x: Input, phases: PhasesInput): UncertainResult;
  mcadamsViscosity(x: number, phases: Phases): number;
  mcadamsViscosity(x: Input, phases: PhasesInput): UncertainResult;
  lockhartMartinelliXtt(x: number, phases: Phases): number;
  lockhartMartinelliXtt(x: Input, phases: PhasesInput): UncertainResult;
  slipVoidFraction(x: number, phases: Phases, slip: number): number;
  slipVoidFraction(x: Input, phases: PhasesInput, slip: Input): UncertainResult;
  ziviVoidFraction(x: number, phases: Phases): number;
  ziviVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  chisholmVoidFraction(x: number, phases: Phases): number;
  chisholmVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  smithVoidFraction(x: number, phases: Phases): number;
  smithVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  armandVoidFraction(x: number, phases: Phases): number;
  armandVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  lockhartMartinelliVoidFraction(x: number, phases: Phases): number;
  lockhartMartinelliVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  martinelliParameter(dpLiquid: number, dpGas: number): number;
  martinelliParameter(dpLiquid: Input, dpGas: Input): UncertainResult;
  chisholmLiquidMultiplier(martinelli: number, c: number): number;
  chisholmLiquidMultiplier(martinelli: Input, c: Input): UncertainResult;
  chisholmGasMultiplier(martinelli: number, c: number): number;
  chisholmGasMultiplier(martinelli: Input, c: Input): UncertainResult;
  lockhartMartinelliGradient(dpLiquid: number, dpGas: number, c: number): number;
  lockhartMartinelliGradient(dpLiquid: Input, dpGas: Input, c: Input): UncertainResult;
  equilibriumQuality(enthalpy: number, hLiquid: number, hGas: number): number;
  equilibriumQuality(enthalpy: Input, hLiquid: Input, hGas: Input): UncertainResult;
  twoPhaseFroudeNumber(massFlux: number, density: number, diameter: number, g: number): number;
  twoPhaseFroudeNumber(massFlux: Input, density: Input, diameter: Input, g: Input): UncertainResult;
  twoPhaseWeberNumber(massFlux: number, density: number, diameter: number, sigma: number): number;
  twoPhaseWeberNumber(massFlux: Input, density: Input, diameter: Input, sigma: Input): UncertainResult;
  frictionGradient(darcyF: number, massFlux: number, diameter: number, density: number): number;
  frictionGradient(darcyF: Input, massFlux: Input, diameter: Input, density: Input): UncertainResult;
  mullerSteinhagenHeckGradient(x: number, dpLiquidOnly: number, dpGasOnly: number): number;
  mullerSteinhagenHeckGradient(x: Input, dpLiquidOnly: Input, dpGasOnly: Input): UncertainResult;
  superficialGasVelocity(x: number, phases: Phases, massFlux: number): number;
  superficialGasVelocity(x: Input, phases: PhasesInput, massFlux: Input): UncertainResult;
  superficialLiquidVelocity(x: number, phases: Phases, massFlux: number): number;
  superficialLiquidVelocity(x: Input, phases: PhasesInput, massFlux: Input): UncertainResult;
  slipQuality(alpha: number, phases: Phases, slip: number): number;
  slipQuality(alpha: Input, phases: PhasesInput, slip: Input): UncertainResult;
  slipRatio(x: number, alpha: number, phases: Phases): number;
  slipRatio(x: Input, alpha: Input, phases: PhasesInput): UncertainResult;
  friedelMultiplier(x: number, phases: Phases, sigma: number, massFlux: number, diameter: number, fLiquidOnly: number, fGasOnly: number, g: number): number;
  friedelMultiplier(x: Input, phases: PhasesInput, sigma: Input, massFlux: Input, diameter: Input, fLiquidOnly: Input, fGasOnly: Input, g: Input): UncertainResult;
  voidWeightedDensity(alpha: number, phases: Phases): number;
  voidWeightedDensity(alpha: Input, phases: PhasesInput): UncertainResult;
  momentumDensity(x: number, alpha: number, phases: Phases): number;
  momentumDensity(x: Input, alpha: Input, phases: PhasesInput): UncertainResult;
  hydrostaticGradient(alpha: number, phases: Phases, g: number, sinAngle: number): number;
  hydrostaticGradient(alpha: Input, phases: PhasesInput, g: Input, sinAngle: Input): UncertainResult;
  gasVelocity(x: number, alpha: number, phases: Phases, massFlux: number): number;
  gasVelocity(x: Input, alpha: Input, phases: PhasesInput, massFlux: Input): UncertainResult;
  liquidVelocity(x: number, alpha: number, phases: Phases, massFlux: number): number;
  liquidVelocity(x: Input, alpha: Input, phases: PhasesInput, massFlux: Input): UncertainResult;
  driftFluxVoidFraction(x: number, phases: Phases, massFlux: number, c0: number, driftVelocity: number): number;
  driftFluxVoidFraction(x: Input, phases: PhasesInput, massFlux: Input, c0: Input, driftVelocity: Input): UncertainResult;
  rouhaniAxelssonVoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, g: number): number;
  rouhaniAxelssonVoidFraction(x: Input, phases: PhasesInput, sigma: Input, massFlux: Input, g: Input): UncertainResult;
  chisholmBCoefficient(gamma: number, massFlux: number): number;
  chisholmBCoefficient(gamma: Input, massFlux: Input): UncertainResult;
  chisholmBMultiplier(x: number, dpLiquidOnly: number, dpGasOnly: number, massFlux: number): number;
  chisholmBMultiplier(x: Input, dpLiquidOnly: Input, dpGasOnly: Input, massFlux: Input): UncertainResult;
  chisholmBGradient(x: number, dpLiquidOnly: number, dpGasOnly: number, massFlux: number): number;
  chisholmBGradient(x: Input, dpLiquidOnly: Input, dpGasOnly: Input, massFlux: Input): UncertainResult;
  driftFluxQuality(alpha: number, phases: Phases, massFlux: number, c0: number, driftVelocity: number): number;
  driftFluxQuality(alpha: Input, phases: PhasesInput, massFlux: Input, c0: Input, driftVelocity: Input): UncertainResult;
  totalSuperficialVelocity(x: number, phases: Phases, massFlux: number): number;
  totalSuperficialVelocity(x: Input, phases: PhasesInput, massFlux: Input): UncertainResult;
  fauskeVoidFraction(x: number, phases: Phases): number;
  fauskeVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  huqLothVoidFraction(x: number, phases: Phases): number;
  huqLothVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  baroczyVoidFraction(x: number, phases: Phases): number;
  baroczyVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  gronnerudMultiplier(x: number, phases: Phases, massFlux: number, diameter: number, g: number): number;
  gronnerudMultiplier(x: Input, phases: PhasesInput, massFlux: Input, diameter: Input, g: Input): UncertainResult;
  gronnerudGradient(x: number, phases: Phases, dpLiquidOnly: number, massFlux: number, diameter: number, g: number): number;
  gronnerudGradient(x: Input, phases: PhasesInput, dpLiquidOnly: Input, massFlux: Input, diameter: Input, g: Input): UncertainResult;
  gregoryScottVoidFraction(x: number, phases: Phases): number;
  gregoryScottVoidFraction(x: Input, phases: PhasesInput): UncertainResult;
  nicklinWilkesDavidsonVoidFraction(x: number, phases: Phases, massFlux: number, diameter: number, g: number): number;
  nicklinWilkesDavidsonVoidFraction(x: Input, phases: PhasesInput, massFlux: Input, diameter: Input, g: Input): UncertainResult;
  dixVoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, g: number): number;
  dixVoidFraction(x: Input, phases: PhasesInput, sigma: Input, massFlux: Input, g: Input): UncertainResult;
  rouhaniAxelsson2VoidFraction(x: number, phases: Phases, sigma: number, massFlux: number, diameter: number, g: number): number;
  rouhaniAxelsson2VoidFraction(x: Input, phases: PhasesInput, sigma: Input, massFlux: Input, diameter: Input, g: Input): UncertainResult;
  accelerationPressureChange(massFlux: number, xIn: number, alphaIn: number, phasesIn: Phases, xOut: number, alphaOut: number, phasesOut: Phases): number;
  accelerationPressureChange(massFlux: Input, xIn: Input, alphaIn: Input, phasesIn: PhasesInput, xOut: Input, alphaOut: Input, phasesOut: PhasesInput): UncertainResult;
  homogeneousAccelerationPressureChange(massFlux: number, xIn: number, phasesIn: Phases, xOut: number, phasesOut: Phases): number;
  homogeneousAccelerationPressureChange(massFlux: Input, xIn: Input, phasesIn: PhasesInput, xOut: Input, phasesOut: PhasesInput): UncertainResult;
}

/** Scalar boiling, condensation, critical-flow and fitting functions, in SI units. */
export interface ExpansionFunctions {
  thomVoidFraction(x: number, gamma: number): number;
  thomVoidFraction(x: Input, gamma: Input): UncertainResult;
  thomBoilingSuperheat(heatFlux: number, pressure: number): number;
  thomBoilingSuperheat(heatFlux: Input, pressure: Input): UncertainResult;
  cooperPoolBoilingHtc(pR: number, roughnessUm: number, molarMass: number, heatFlux: number): number;
  cooperPoolBoilingHtc(pR: Input, roughnessUm: Input, molarMass: Input, heatFlux: Input): UncertainResult;
  chenEnhancementFactor(xTt: number): number;
  chenEnhancementFactor(xTt: Input): UncertainResult;
  chenSuppressionFactor(reTp: number): number;
  chenSuppressionFactor(reTp: Input): UncertainResult;
  nusseltVerticalCondensationHtc(rhoLiquid: number, rhoGas: number, muLiquid: number, kLiquid: number, hFg: number, g: number, length: number, deltaT: number): number;
  nusseltVerticalCondensationHtc(rhoLiquid: Input, rhoGas: Input, muLiquid: Input, kLiquid: Input, hFg: Input, g: Input, length: Input, deltaT: Input): UncertainResult;
  shahCondensationHtc(hLiquid: number, x: number, pR: number): number;
  shahCondensationHtc(hLiquid: Input, x: Input, pR: Input): UncertainResult;
  criticalPressureRatioLeung(w: number): number;
  criticalPressureRatioLeung(w: Input): UncertainResult;
  criticalMassFluxLeung(w: number, p0: number, rho0: number): number;
  criticalMassFluxLeung(w: Input, p0: Input, rho0: Input): UncertainResult;
  criticalSlipRatioFauske(rhoLiquid: number, rhoGas: number): number;
  criticalSlipRatioFauske(rhoLiquid: Input, rhoGas: Input): UncertainResult;
  criticalSlipRatioMoody(rhoLiquid: number, rhoGas: number): number;
  criticalSlipRatioMoody(rhoLiquid: Input, rhoGas: Input): UncertainResult;
  fittingMultiplierHomogeneous(x: number, rhoLiquid: number, rhoGas: number): number;
  fittingMultiplierHomogeneous(x: Input, rhoLiquid: Input, rhoGas: Input): UncertainResult;
  fittingMultiplierChisholm(x: number, rhoLiquid: number, rhoGas: number, b: number): number;
  fittingMultiplierChisholm(x: Input, rhoLiquid: Input, rhoGas: Input, b: Input): UncertainResult;
}

/** One precision: a call by name and one member per function. */
export interface Precision extends Functions, ExpansionFunctions, NumberForms {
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
