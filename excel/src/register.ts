import { load } from "../../wasm/js/fluid-twophase.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof functions)[keyof typeof functions]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const associations = {
  THOM_VOID_FRACTION: functions.thom_void_fraction,
  THOM_BOILING_SUPERHEAT: functions.thom_boiling_superheat,
  COOPER_POOL_BOILING_HTC: functions.cooper_pool_boiling_htc,
  CHEN_ENHANCEMENT_FACTOR: functions.chen_enhancement_factor,
  CHEN_SUPPRESSION_FACTOR: functions.chen_suppression_factor,
  NUSSELT_VERTICAL_CONDENSATION_HTC: functions.nusselt_vertical_condensation_htc,
  SHAH_CONDENSATION_HTC: functions.shah_condensation_htc,
  CRITICAL_PRESSURE_RATIO_LEUNG: functions.critical_pressure_ratio_leung,
  CRITICAL_MASS_FLUX_LEUNG: functions.critical_mass_flux_leung,
  CRITICAL_SLIP_RATIO_FAUSKE: functions.critical_slip_ratio_fauske,
  CRITICAL_SLIP_RATIO_MOODY: functions.critical_slip_ratio_moody,
  FITTING_MULTIPLIER_HOMOGENEOUS: functions.fitting_multiplier_homogeneous,
  FITTING_MULTIPLIER_CHISHOLM: functions.fitting_multiplier_chisholm,

  SLIP_VOID_FRACTION: functions.slip_void_fraction,
  HOMOGENEOUS_VOID_FRACTION: functions.homogeneous_void_fraction,
  HOMOGENEOUS_DENSITY: functions.homogeneous_density,
  MCADAMS_VISCOSITY: functions.mcadams_viscosity,
  LOCKHART_MARTINELLI_XTT: functions.lockhart_martinelli_xtt,
  MARTINELLI_PARAMETER: functions.martinelli_parameter,
  CHISHOLM_LIQUID_MULTIPLIER: functions.chisholm_liquid_multiplier,
  CHISHOLM_GAS_MULTIPLIER: functions.chisholm_gas_multiplier,
  LOCKHART_MARTINELLI_GRADIENT: functions.lockhart_martinelli_gradient,
  CHISHOLM_B_COEFFICIENT: functions.chisholm_b_coefficient,
  CHISHOLM_B_MULTIPLIER: functions.chisholm_b_multiplier,
  CHISHOLM_B_GRADIENT: functions.chisholm_b_gradient,
  DRIFT_FLUX_QUALITY: functions.drift_flux_quality,
  TOTAL_SUPERFICIAL_VELOCITY: functions.total_superficial_velocity,
  SUPERFICIAL_GAS_VELOCITY: functions.superficial_gas_velocity,
  SUPERFICIAL_LIQUID_VELOCITY: functions.superficial_liquid_velocity,
  EQUILIBRIUM_QUALITY: functions.equilibrium_quality,
  SLIP_QUALITY: functions.slip_quality,
  SLIP_RATIO: functions.slip_ratio,
  FRIEDEL_MULTIPLIER: functions.friedel_multiplier,
  TWO_PHASE_FROUDE_NUMBER: functions.two_phase_froude_number,
  TWO_PHASE_WEBER_NUMBER: functions.two_phase_weber_number,
  FRICTION_GRADIENT: functions.friction_gradient,
  MULLER_STEINHAGEN_HECK_GRADIENT: functions.muller_steinhagen_heck_gradient,
  GRONNERUD_MULTIPLIER: functions.gronnerud_multiplier,
  GRONNERUD_GRADIENT: functions.gronnerud_gradient,
  VOID_WEIGHTED_DENSITY: functions.void_weighted_density,
  MOMENTUM_DENSITY: functions.momentum_density,
  ACCELERATION_PRESSURE_CHANGE: functions.acceleration_pressure_change,
  HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE: functions.homogeneous_acceleration_pressure_change,
  HYDROSTATIC_GRADIENT: functions.hydrostatic_gradient,
  GAS_VELOCITY: functions.gas_velocity,
  LIQUID_VELOCITY: functions.liquid_velocity,
  DRIFT_FLUX_VOID_FRACTION: functions.drift_flux_void_fraction,
  ROUHANI_AXELSSON_VOID_FRACTION: functions.rouhani_axelsson_void_fraction,
  GREGORY_SCOTT_VOID_FRACTION: functions.gregory_scott_void_fraction,
  NICKLIN_WILKES_DAVIDSON_VOID_FRACTION: functions.nicklin_wilkes_davidson_void_fraction,
  DIX_VOID_FRACTION: functions.dix_void_fraction,
  ROUHANI_AXELSSON_2_VOID_FRACTION: functions.rouhani_axelsson_2_void_fraction,
  ZIVI_VOID_FRACTION: functions.zivi_void_fraction,
  CHISHOLM_VOID_FRACTION: functions.chisholm_void_fraction,
  SMITH_VOID_FRACTION: functions.smith_void_fraction,
  ARMAND_VOID_FRACTION: functions.armand_void_fraction,
  LOCKHART_MARTINELLI_VOID_FRACTION: functions.lockhart_martinelli_void_fraction,
  FAUSKE_VOID_FRACTION: functions.fauske_void_fraction,
  HUQ_LOTH_VOID_FRACTION: functions.huq_loth_void_fraction,
  BAROCZY_VOID_FRACTION: functions.baroczy_void_fraction,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_fluid_twophase_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
