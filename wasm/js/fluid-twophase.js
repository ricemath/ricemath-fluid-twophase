// JavaScript wrapper of the fluid-twophase WebAssembly module (ES module, Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module.

/**
 * @typedef {readonly [number, number, number, number]
 *   | {rho_liquid: number, rho_gas: number, mu_liquid: number, mu_gas: number}} Phases
 * @typedef {{
 *   version: string,
 *   exports: WebAssembly.Exports,
 *   functionNames: readonly string[],
 *   f64: Precision,
 *   f32: Precision,
 * }} Loaded
 * @typedef {{call: (name: string, args: ReadonlyArray<number | Phases>) => number}
 *   & Record<string, (...args: Array<number | Phases>) => number>} Precision
 */

/** Status codes: the C library kinds and the refused call of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

/** Error of a call: the status, its name, the failing input and the reason. */
export class FluidTwophaseError extends Error {
  /**
   * @param {number} status
   * @param {string} code
   * @param {string} input
   * @param {string} reason
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'FluidTwophaseError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * One row per function: member name, function name of the module, argument names.
 * A name that starts with `phases` stands for four values.
 * @type {ReadonlyArray<readonly [string, string, string]>}
 */
const MEMBERS = [
  ['homogeneousVoidFraction', 'homogeneous_void_fraction', 'x phases'],
  ['homogeneousDensity', 'homogeneous_density', 'x phases'],
  ['mcadamsViscosity', 'mcadams_viscosity', 'x phases'],
  ['lockhartMartinelliXtt', 'lockhart_martinelli_xtt', 'x phases'],
  ['slipVoidFraction', 'slip_void_fraction', 'x phases slip'],
  ['ziviVoidFraction', 'zivi_void_fraction', 'x phases'],
  ['chisholmVoidFraction', 'chisholm_void_fraction', 'x phases'],
  ['smithVoidFraction', 'smith_void_fraction', 'x phases'],
  ['armandVoidFraction', 'armand_void_fraction', 'x phases'],
  ['lockhartMartinelliVoidFraction', 'lockhart_martinelli_void_fraction', 'x phases'],
  ['martinelliParameter', 'martinelli_parameter', 'dp_liquid dp_gas'],
  ['chisholmLiquidMultiplier', 'chisholm_liquid_multiplier', 'martinelli c'],
  ['chisholmGasMultiplier', 'chisholm_gas_multiplier', 'martinelli c'],
  ['lockhartMartinelliGradient', 'lockhart_martinelli_gradient', 'dp_liquid dp_gas c'],
  ['equilibriumQuality', 'equilibrium_quality', 'enthalpy h_liquid h_gas'],
  ['twoPhaseFroudeNumber', 'two_phase_froude_number', 'mass_flux density diameter g'],
  ['twoPhaseWeberNumber', 'two_phase_weber_number', 'mass_flux density diameter sigma'],
  ['frictionGradient', 'friction_gradient', 'darcy_f mass_flux diameter density'],
  ['mullerSteinhagenHeckGradient', 'muller_steinhagen_heck_gradient', 'x dp_liquid_only dp_gas_only'],
  ['superficialGasVelocity', 'superficial_gas_velocity', 'x phases mass_flux'],
  ['superficialLiquidVelocity', 'superficial_liquid_velocity', 'x phases mass_flux'],
  ['slipQuality', 'slip_quality', 'alpha phases slip'],
  ['slipRatio', 'slip_ratio', 'x alpha phases'],
  ['friedelMultiplier', 'friedel_multiplier', 'x phases sigma mass_flux diameter f_liquid_only f_gas_only g'],
  ['voidWeightedDensity', 'void_weighted_density', 'alpha phases'],
  ['momentumDensity', 'momentum_density', 'x alpha phases'],
  ['hydrostaticGradient', 'hydrostatic_gradient', 'alpha phases g sin_angle'],
  ['gasVelocity', 'gas_velocity', 'x alpha phases mass_flux'],
  ['liquidVelocity', 'liquid_velocity', 'x alpha phases mass_flux'],
  ['driftFluxVoidFraction', 'drift_flux_void_fraction', 'x phases mass_flux c0 drift_velocity'],
  ['rouhaniAxelssonVoidFraction', 'rouhani_axelsson_void_fraction', 'x phases sigma mass_flux g'],
  ['chisholmBCoefficient', 'chisholm_b_coefficient', 'gamma mass_flux'],
  ['chisholmBMultiplier', 'chisholm_b_multiplier', 'x dp_liquid_only dp_gas_only mass_flux'],
  ['chisholmBGradient', 'chisholm_b_gradient', 'x dp_liquid_only dp_gas_only mass_flux'],
  ['driftFluxQuality', 'drift_flux_quality', 'alpha phases mass_flux c0 drift_velocity'],
  ['totalSuperficialVelocity', 'total_superficial_velocity', 'x phases mass_flux'],
  ['fauskeVoidFraction', 'fauske_void_fraction', 'x phases'],
  ['huqLothVoidFraction', 'huq_loth_void_fraction', 'x phases'],
  ['baroczyVoidFraction', 'baroczy_void_fraction', 'x phases'],
  ['gronnerudMultiplier', 'gronnerud_multiplier', 'x phases mass_flux diameter g'],
  ['gronnerudGradient', 'gronnerud_gradient', 'x phases dp_liquid_only mass_flux diameter g'],
  ['gregoryScottVoidFraction', 'gregory_scott_void_fraction', 'x phases'],
  ['nicklinWilkesDavidsonVoidFraction', 'nicklin_wilkes_davidson_void_fraction', 'x phases mass_flux diameter g'],
  ['dixVoidFraction', 'dix_void_fraction', 'x phases sigma mass_flux g'],
  ['rouhaniAxelsson2VoidFraction', 'rouhani_axelsson_2_void_fraction', 'x phases sigma mass_flux diameter g'],
  ['accelerationPressureChange', 'acceleration_pressure_change', 'mass_flux x_in alpha_in phases_in x_out alpha_out phases_out'],
  ['homogeneousAccelerationPressureChange', 'homogeneous_acceleration_pressure_change', 'mass_flux x_in phases_in x_out phases_out'],
];

/** @type {ReadonlyArray<readonly [string, string, string]>} */
const EXPANSION_MEMBERS = [
  ['thomVoidFraction', 'thom_void_fraction', 'x gamma'],
  ['thomBoilingSuperheat', 'thom_boiling_superheat', 'heat_flux pressure'],
  ['cooperPoolBoilingHtc', 'cooper_pool_boiling_htc', 'p_r roughness_um molar_mass heat_flux'],
  ['chenEnhancementFactor', 'chen_enhancement_factor', 'x_tt'],
  ['chenSuppressionFactor', 'chen_suppression_factor', 're_tp'],
  ['nusseltVerticalCondensationHtc', 'nusselt_vertical_condensation_htc', 'rho_liquid rho_gas mu_liquid k_liquid h_fg g length delta_t'],
  ['shahCondensationHtc', 'shah_condensation_htc', 'h_liquid x p_r'],
  ['criticalPressureRatioLeung', 'critical_pressure_ratio_leung', 'w'],
  ['criticalMassFluxLeung', 'critical_mass_flux_leung', 'w p0 rho0'],
  ['criticalSlipRatioFauske', 'critical_slip_ratio_fauske', 'rho_liquid rho_gas'],
  ['criticalSlipRatioMoody', 'critical_slip_ratio_moody', 'rho_liquid rho_gas'],
  ['fittingMultiplierHomogeneous', 'fitting_multiplier_homogeneous', 'x rho_liquid rho_gas'],
  ['fittingMultiplierChisholm', 'fitting_multiplier_chisholm', 'x rho_liquid rho_gas b'],
];

const PHASE_KEYS = ['rho_liquid', 'rho_gas', 'mu_liquid', 'mu_gas'];
const decoder = new TextDecoder();

/**
 * @param {WebAssembly.Memory} memory
 * @param {number} address
 * @param {number} [limit]
 * @returns {string}
 */
function cString(memory, address, limit = 4096) {
  const bytes = new Uint8Array(memory.buffer, address, Math.min(limit, memory.buffer.byteLength - address));
  const end = bytes.indexOf(0);
  return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
}

/**
 * @param {number | Phases} value
 * @returns {number[]}
 */
function flatten(value) {
  if (typeof value === 'number') return [value];
  if (Array.isArray(value)) return [...value];
  const phases = /** @type {Record<string, number>} */ (value);
  return PHASE_KEYS.map((key) => phases[key]);
}

/**
 * @param {Record<string, any>} exports
 * @param {readonly string[]} functionNames
 * @param {boolean} single
 * @returns {Precision}
 */
function precision(exports, functionNames, single) {
  const run = exports[single ? 'rm_fluidtwophase_wasm_call_f32' : 'rm_fluidtwophase_wasm_call'];
  const memory = exports.memory;
  const fail = (/** @type {number} */ status, /** @type {string} */ input, /** @type {string} */ reason) =>
    new FluidTwophaseError(status, cString(memory, exports.rm_fluidtwophase_wasm_status_name(status)), input, reason);

  /** @type {Precision} */
  const object = /** @type {any} */ ({
    /**
     * @param {string} name
     * @param {ReadonlyArray<number | Phases>} args
     */
    call(name, args) {
      const number = functionNames.indexOf(name);
      if (number < 0) throw fail(STATUS.BAD_CALL, '', `unknown function name: ${String(name)}`);
      const values = args.flatMap(flatten);
      const at = exports.rm_fluidtwophase_wasm_args(values.length);
      if (at === 0 && values.length > 0) throw fail(STATUS.BAD_CALL, '', 'too many values');
      new Float64Array(memory.buffer, at, values.length).set(values);
      const status = run(number);
      if (status !== 0) {
        const detail = exports.rm_fluidtwophase_wasm_error_ptr();
        // Detail record of the C library: field at byte 48 (32 bytes), reason at byte 80 (128 bytes).
        throw fail(status, cString(memory, detail + 48, 32), cString(memory, detail + 80, 128));
      }
      const length = exports.rm_fluidtwophase_wasm_result_len();
      const out = new Float64Array(memory.buffer, exports.rm_fluidtwophase_wasm_result_ptr(), length);
      return out.length === 1 ? out[0] : Object.freeze(Array.from(out));
    },
  });
  for (const [member, name] of [...MEMBERS, ...EXPANSION_MEMBERS]) {
    object[member] = (...args) => object.call(name, args);
  }
  return Object.freeze(object);
}

/** File name of the module packaged next to this file. */
const PACKAGED_WASM = 'fluid-twophase.wasm';

/**
 * Reads the module packaged next to this file: node:fs for a file URL (Node), fetch otherwise.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: the wrapper type-checks without Node type declarations.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument, loads the module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<Loaded>}
 */
export async function load(source) {
  const input = source ?? (await packagedBytes());
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const { exports } = new WebAssembly.Instance(module, {});
  const e = /** @type {Record<string, any>} */ (exports);
  const count = e.rm_fluidtwophase_wasm_function_count();
  const functionNames = Object.freeze(
    Array.from({ length: count }, (_, i) => cString(e.memory, e.rm_fluidtwophase_wasm_function_name(i))),
  );
  return {
    version: cString(e.memory, e.rm_fluidtwophase_wasm_version()),
    exports,
    functionNames,
    f64: precision(e, functionNames, false),
    f32: precision(e, functionNames, true),
  };
}
