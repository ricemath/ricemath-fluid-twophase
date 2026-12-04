import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

await test("Given the assigned API, When exports load, Then all 22 functions exist", (): void => {
  const required =
    `lockhart_martinelli_xtt martinelli_parameter chisholm_liquid_multiplier chisholm_gas_multiplier
    lockhart_martinelli_gradient chisholm_b_coefficient chisholm_b_multiplier chisholm_b_gradient
    drift_flux_quality total_superficial_velocity superficial_gas_velocity superficial_liquid_velocity equilibrium_quality slip_quality slip_ratio
    friedel_multiplier two_phase_froude_number two_phase_weber_number friction_gradient muller_steinhagen_heck_gradient gronnerud_multiplier gronnerud_gradient`.split(
      /\s+/,
    );
  for (const name of required) assert.ok(Object.hasOwn(functions, name), `missing ${name}`);
});

await test("Given native results, When Excel functions replay fixtures, Then bits and errors match", async (t): Promise<void> => {
  const rows = await results();
  const source = await fixtures();
  const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
  assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
  const loaded = await load(await readFile(path));
  setEngine(loaded);
  let replayed = 0;
  const unbound = new Map<string, number>();
  const seen = new Set<string>();
  for (const [, precision, id, location, input, output, status, field] of rows) {
    assert.ok(location && input && output && status && field);
    assert.ok(!seen.has(location), `duplicate ${location}`);
    seen.add(location);
    const fixture = source.get(location);
    assert.ok(fixture, location);
    const name = loaded.functionNames[Number(id)];
    assert.equal(name, fixture[0], location);
    if (precision !== "f64") continue;
    assert.ok(name);
    if (!Object.hasOwn(functions, name)) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const args: (number | Phases)[] = numbers(input);
    if (input.split(" ").length !== functions[name as keyof typeof functions].length) {
      const index = name === "slip_ratio" ? 2 : 1;
      const values = args.splice(index, 4) as number[];
      assert.equal(values.length, 4);
      args.splice(index, 0, values as [number, number, number, number]);
    }
    const fn = functions[name as keyof typeof functions] as (
      ...args: (number | Phases)[]
    ) => number;
    if (status === "0") {
      const expected = numbers(output);
      assert.equal(expected.length, 1, location);
      assert.equal(bits(fn(...args)), bits(expected[0]!), location);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): number => fn(...args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (field === "-" || error.message.includes(`${field}:`)),
        location,
      );
    }
    replayed++;
  }
  assert.equal(seen.size, source.size);
  assert.ok(replayed > 0);
  t.diagnostic(
    `Replayed ${String(replayed)} f64 lines; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
