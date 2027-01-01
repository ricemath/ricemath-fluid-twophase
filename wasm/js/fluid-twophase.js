// JavaScript wrapper of the fluid-twophase WebAssembly module (ES module, Node 22 and browsers).
// Results come from the module; the wrapper converts and validates input types.
import { NUMBER_FORMS } from "./number-forms.js";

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
const UNAVAILABLE_STATUS = 6;
const CORRELATION_LOSS =
  'a RiceMath Uncertain object is not accepted because its correlations would be lost; pass a { value, stdDev } record';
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
 * Labels of the flattened inputs of a function, in argument order.
 * @param {string} spec
 * @returns {{labels: string[], slots: Array<string[] | null>}}
 */
function labelsOf(spec) {
  const slots = spec.split(' ').map((n) => (n.startsWith('phases') ? PHASE_KEYS.map((k) => k + n.slice(6)) : null));
  const labels = spec.split(' ').flatMap((n, i) => slots[i] ?? [n]);
  return { labels, slots };
}

/**
 * True for a { value, stdDev } record and for any other object that has a `value` (a RiceMath Uncertain).
 * Called only for an argument or a phase entry that is not a number.
 * @param {unknown} x
 */
function isMeasured(x) {
  return typeof x === 'object' && x !== null && !Array.isArray(x) && 'value' in x;
}

/**
 * True when an argument that is not a number holds a measured entry. A list or object of phases holds
 * numbers on the plain path, so the entries are looked at only after a nonnumeric argument is found.
 * @param {ReadonlyArray<unknown>} args
 */
function needsUncertainty(args) {
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (typeof arg === 'number') continue;
    if (isMeasured(arg)) return true;
    if (typeof arg === 'object' && arg !== null) {
      const entries = Array.isArray(arg) ? arg : PHASE_KEYS.map((k) => /** @type {any} */ (arg)[k]);
      for (const entry of entries) if (typeof entry !== 'number' && isMeasured(entry)) return true;
    }
  }
  return false;
}

/**
 * Reads one entry: a number is exact, a plain { value, stdDev } record is measured.
 * @param {any} x
 * @param {string} label
 * @param {(input: string, reason: string) => Error} reject
 * @returns {[number, number]}
 */
function readMeasured(x, label, reject) {
  if (typeof x === 'number') return [x, 0];
  if (!isMeasured(x)) return [x, 0];
  const proto = Object.getPrototypeOf(x);
  if (proto !== Object.prototype && proto !== null) throw reject(label, CORRELATION_LOSS);
  const { value, stdDev } = x;
  if (typeof stdDev !== 'number' || !Number.isFinite(stdDev) || stdDev < 0) {
    throw reject(label, `std_dev of input ${label} is negative, infinite or NaN`);
  }
  return [value, stdDev];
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
  const propagate = single ? 'rm_fluidtwophase_wasm_propagate_f32' : 'rm_fluidtwophase_wasm_propagate';
  /**
   * Same-name call with measured inputs: numbers and { value, stdDev } records, in argument order.
   * @param {string} name
   * @param {{labels: string[], slots: Array<string[] | null>}} shape
   * @param {ReadonlyArray<any>} args
   */
  const measuredCall = (name, shape, args) => {
    const number = functionNames.indexOf(name);
    const reject = (/** @type {string} */ input, /** @type {string} */ reason) => fail(STATUS.INVALID_INPUT, input, reason);
    /** @type {number[]} */
    const values = [];
    /** @type {number[]} */
    const devs = [];
    let at = 0;
    args.forEach((arg, i) => {
      const slot = shape.slots[i];
      if (slot === null || slot === undefined) {
        const [v, d] = readMeasured(arg, shape.labels[at], reject);
        values.push(v);
        devs.push(d);
        at += 1;
        return;
      }
      slot.forEach((label, k) => {
        const entry = Array.isArray(arg) ? arg[k] : arg?.[PHASE_KEYS[k]];
        const [v, d] = readMeasured(entry, label, reject);
        values.push(v);
        devs.push(d);
      });
      at += slot.length;
    });
    const all = [...values, ...devs];
    const address = exports.rm_fluidtwophase_wasm_args(all.length);
    new Float64Array(memory.buffer, address, all.length).set(all);
    const status = exports[propagate](number);
    const kind = status & 255;
    if (status !== 0 && kind !== UNAVAILABLE_STATUS) {
      const detail = exports.rm_fluidtwophase_wasm_error_ptr();
      throw fail(status, cString(memory, detail + 48, 32), cString(memory, detail + 80, 128));
    }
    /** @type {Record<string, string>} */
    const unavailable = {};
    /** @type {Array<{kind: string, input: string}>} */
    const warnings = [];
    let value;
    let stdDev = null;
    let gradient = null;
    if (status === 0) {
      const out = new Float64Array(memory.buffer, exports.rm_fluidtwophase_wasm_result_ptr(), exports.rm_fluidtwophase_wasm_result_len());
      [value, stdDev] = out;
      gradient = Object.freeze(Array.from(out.subarray(3)));
      const note = out[2];
      if (note > 0) {
        const input = shape.labels[note - 1];
        warnings.push(Object.freeze({ kind: 'near_limit', input }));
        console.warn(`near_limit: ${input}`);
      }
    } else {
      const reason = cString(memory, exports.rm_fluidtwophase_wasm_error_ptr() + 80, 128);
      unavailable.stdDev = reason;
      unavailable.gradient = reason;
      value = object.call(name, values);
    }
    return Object.freeze({
      value,
      stdDev,
      gradient,
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze(unavailable),
    });
  };
  for (const [member, name, spec] of [...MEMBERS, ...EXPANSION_MEMBERS]) {
    const shape = labelsOf(spec);
    /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (object))[member] = (/** @type {any[]} */ ...args) =>
      (needsUncertainty(args) ? measuredCall(name, shape, args) : object.call(name, args));
  }
  for (const [member, name, spec, f32, ratio] of NUMBER_FORMS) {
    if (f32 !== '-') object[member + 'F32'] = (...args) => {
      const values = args.flatMap(flatten).map(Math.fround);
      if (values.some((value) => !Number.isFinite(value))) {
        throw fail(STATUS.INVALID_INPUT, '', 'input is outside the finite f32 range');
      }
      const at = exports.rm_fluidtwophase_wasm_args(values.length);
      new Float64Array(memory.buffer, at, values.length).set(values);
      const status = exports.rm_fluidtwophase_wasm_call_f32(functionNames.indexOf(name));
      if (status !== 0) {
        const detail = exports.rm_fluidtwophase_wasm_error_ptr();
        throw fail(status, cString(memory, detail + 48, 32), cString(memory, detail + 80, 128));
      }
      return Math.fround(new Float64Array(memory.buffer, exports.rm_fluidtwophase_wasm_result_ptr(), 1)[0]);
    };
    if (ratio !== '-') object[member + 'Ratio'] = (...args) => {
      const parameters = spec.split(' ');
      if (args.length !== parameters.length) throw fail(STATUS.BAD_CALL, '', 'wrong argument count');
      const values = args.flatMap((value, i) => parameters[i].startsWith('phases') ? flatten(value) : [value]);
      const pairs = values.map((value) => {
        const pair = typeof value === 'bigint' ? { num: value, den: 1n } : value;
        if (pair === null || typeof pair !== 'object' || typeof pair.num !== 'bigint' || typeof pair.den !== 'bigint') {
          throw fail(STATUS.INVALID_INPUT, '', 'ratio input must be bigint or { num, den } with bigint parts');
        }
        if ([pair.num, pair.den].some((part) => part < -(1n << 63n) || part >= (1n << 63n))) {
          throw fail(STATUS.INVALID_INPUT, '', 'ratio parts must fit a signed 64-bit integer');
        }
        if (pair.den === 0n) throw fail(STATUS.INVALID_INPUT, '', 'denominator must be nonzero');
        return pair;
      });
      const at = exports.rm_fluidtwophase_wasm_args(pairs.length * 2);
      const view = new DataView(memory.buffer);
      pairs.forEach((pair, i) => {
        view.setBigInt64(at + i * 16, pair.num, true);
        view.setBigInt64(at + i * 16 + 8, pair.den, true);
      });
      const status = exports.rm_fluidtwophase_wasm_call_ratio(functionNames.indexOf(name));
      if (status !== 0) {
        const detail = exports.rm_fluidtwophase_wasm_error_ptr();
        throw fail(status, cString(memory, detail + 48, 32), cString(memory, detail + 80, 128));
      }
      const result = new Float64Array(memory.buffer, exports.rm_fluidtwophase_wasm_result_ptr(), exports.rm_fluidtwophase_wasm_result_len());
      if (ratio !== 'exact') return result[0];
      const integer = (start) => {
        let value = 0n;
        for (let i = 15; i >= 0; i--) value = (value << 8n) | BigInt(result[start + i]);
        return BigInt.asIntN(128, value);
      };
      return Object.freeze({ num: integer(0), den: integer(16) });
    };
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
