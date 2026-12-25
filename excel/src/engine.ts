import { FluidTwophaseError, STATUS } from "../../wasm/js/fluid-twophase.js";
import type { Loaded } from "../../wasm/js/fluid-twophase.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Loaded | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Supply the loaded wasm wrapper before evaluating custom functions. */
export function setEngine(value: Loaded): void {
  current = value;
}

/** Return the initialized wrapper. */
export function engine(): Loaded {
  if (!current) throw new Error("The fluid-twophase engine is not initialized");
  return current;
}

/** Supply the Office.js CustomFunctions.Error constructor through a factory. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Map wrapper errors to Excel errors; preserve unrelated exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FluidTwophaseError)) throw error;
    // The low byte is the kind; higher bytes identify the argument.
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input || error.code}: ${error.reason}`);
  }
}

/** Throw the Excel #N/A error with the reason: the output of an uncertain call is not available. */
export function unavailable(reason: string): never {
  throw errorFactory("#N/A", reason);
}
