import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Binding = (...args: (number | Phases)[]) => number;
const names =
  `void_weighted_density momentum_density acceleration_pressure_change homogeneous_acceleration_pressure_change
  hydrostatic_gradient gas_velocity liquid_velocity drift_flux_void_fraction rouhani_axelsson_void_fraction
  gregory_scott_void_fraction nicklin_wilkes_davidson_void_fraction dix_void_fraction rouhani_axelsson_2_void_fraction
  zivi_void_fraction chisholm_void_fraction smith_void_fraction armand_void_fraction lockhart_martinelli_void_fraction
  fauske_void_fraction huq_loth_void_fraction baroczy_void_fraction`.split(/\s+/);

await test("Given the part 3 API, When exports load, Then all 21 functions exist", (): void => {
  for (const name of names) assert.ok(Object.hasOwn(functions, name), `missing ${name}`);
});

const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);

function inputs(name: string, x: number, phases: Phases): (number | Phases)[] {
  switch (name) {
    case "void_weighted_density":
      return [x, phases];
    case "momentum_density":
      return [x, 0.6, phases];
    case "acceleration_pressure_change":
      return [300, x, 0.6, phases, 0.8, 0.9, [900, 2, 0.001, 0.00001]];
    case "homogeneous_acceleration_pressure_change":
      return [300, x, phases, 0.8, [900, 2, 0.001, 0.00001]];
    case "hydrostatic_gradient":
      return [x, phases, 9.81, -0.5];
    case "gas_velocity":
    case "liquid_velocity":
      return [x, 0.6, phases, 300];
    case "drift_flux_void_fraction":
      return [x, phases, 300, 1.2, 0.1];
    case "rouhani_axelsson_void_fraction":
    case "dix_void_fraction":
      return [x, phases, 0.072, 300, 9.81];
    case "nicklin_wilkes_davidson_void_fraction":
      return [x, phases, 300, 0.05, 9.81];
    case "rouhani_axelsson_2_void_fraction":
      return [x, phases, 0.072, 300, 0.05, 9.81];
    default:
      return [x, phases];
  }
}

for (const name of names) {
  await test(`Given two valid inputs, When ${name} runs, Then wrapper bits match`, (): void => {
    assert.ok(Object.hasOwn(functions, name), `missing ${name}`);
    const fn = functions[name as keyof typeof functions] as Binding;
    const member = name.replace(/_([a-z0-9])/g, (_, letter: string): string =>
      letter.toUpperCase(),
    );
    const wrapper = loaded.f64[member as keyof typeof loaded.f64] as Binding;
    for (const [x, phases] of [
      [0, [1000, 1, 0.001, 0.00001]],
      [0.25, [950, 3, 0.002, 0.00002]],
    ] as const) {
      const args = inputs(name, x, phases);
      assert.equal(bits(fn(...args)), bits(wrapper(...args)), name);
    }
  });
}

await test("Given invalid inputs in each module, When called, Then Excel reports #NUM! and the field", (): void => {
  for (const name of ["momentum_density", "drift_flux_void_fraction", "zivi_void_fraction"]) {
    assert.ok(Object.hasOwn(functions, name), `missing ${name}`);
    const fn = functions[name as keyof typeof functions] as Binding;
    assert.throws(
      (): number => fn(...inputs(name, -1, [1000, 1, 0.001, 0.00001])),
      /^Error: #NUM!: x:/,
    );
  }
});
