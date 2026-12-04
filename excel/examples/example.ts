import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));
const phases: Phases = [1000, 1.2, 0.001, 0.00001];

function row(formula: string, evaluate: () => number): void {
  let cell: string;
  try {
    cell = evaluate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

console.log("Formula | Result");
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)", (): number =>
  functions.homogeneous_void_fraction(0.3, phases),
);
row("=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4)", (): number =>
  functions.zivi_void_fraction(0.3, phases),
);
row("=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(100,10,20)", (): number =>
  functions.lockhart_martinelli_gradient(100, 10, 20),
);
row("=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(0.8,A1:A4,9.81,1)", (): number =>
  functions.hydrostatic_gradient(0.8, phases, 9.81, 1),
);
row("=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(0.3,A1:A4,100)", (): number =>
  functions.superficial_gas_velocity(0.3, phases, 100),
);
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(2,A1:A4)", (): number =>
  functions.homogeneous_void_fraction(2, phases),
);
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A2)", (): number =>
  // Deliberately model a range with only two phase cells.
  functions.homogeneous_void_fraction(0.3, [1000, 1.2] as unknown as Phases),
);
