import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
type Binding = (...args: (number | Phases)[]) => number;
const documentation = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
function coverage(members: object, names: readonly string[], bindings: object): void {
  for (const member of Object.keys(members).filter((key): boolean => key !== "call")) {
    // Number forms use bigint or explicit precision; worksheet cells carry plain numbers.
    // The existing custom function for the base name covers the worksheet numeric type.
    const isPlain = names.some(
      (item): boolean =>
        item.replace(/_([a-z0-9])/g, (_, letter: string): string => letter.toUpperCase()) ===
        member,
    );
    const plainMember = isPlain ? member : member.replace(/(?:F32|Ratio)$/, "");
    const name = names.find(
      (item): boolean =>
        item.replace(/_([a-z0-9])/g, (_, letter: string): string => letter.toUpperCase()) ===
        plainMember,
    );
    assert.ok(name, `unknown wrapper member ${member}`);
    assert.ok(Object.hasOwn(bindings, name), `missing custom function for ${member} (${name})`);
    assert.equal(
      documentation.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"))?.length,
      1,
      `custom function id for ${member}`,
    );
  }
}
await test("Given a missing custom function, When coverage runs, Then it fails naming the wrapper member", (): void => {
  assert.throws((): void => {
    coverage({ homogeneousDensity: true }, ["homogeneous_density"], {});
  }, /missing custom function for homogeneousDensity/);
});
function argumentsFor(name: string, input: string): (number | Phases)[] {
  const args: (number | Phases)[] = numbers(input);
  if (args.length === functions[name as keyof typeof functions].length) return args;
  const states: Record<string, number[]> = {
    acceleration_pressure_change: [3, 6],
    homogeneous_acceleration_pressure_change: [2, 4],
    slip_ratio: [2],
    momentum_density: [2],
    gas_velocity: [2],
    liquid_velocity: [2],
  };
  const indices = states[name] ?? [1];
  for (const index of indices)
    args.splice(index, 0, args.splice(index, 4) as [number, number, number, number]);
  return args;
}
await test("Given native results, When Excel functions replay fixtures, Then bits and errors match", async (t): Promise<void> => {
  const rows = await results();
  const source = await fixtures();
  const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
  assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
  const loaded = await load(await readFile(path));
  setEngine(loaded);
  let replayed = 0;
  coverage(loaded.f64, loaded.functionNames, functions);
  const covered = new Set<string>();
  const seen = new Set<string>();
  for (const [, precision, id, location, input, output, status, field] of rows) {
    assert.ok(location && input && output && status && field);
    const key = `${precision ?? ""} ${location}`;
    assert.ok(!seen.has(key), `duplicate ${key}`);
    seen.add(key);
    const fixture = source.get(key);
    assert.ok(fixture, location);
    const name = loaded.functionNames[Number(id)];
    assert.equal(name, fixture[0], location);
    if (precision !== "f64") continue;
    assert.ok(name);
    assert.ok(Object.hasOwn(functions, name), `missing custom function for ${name}`);
    covered.add(name);
    const args = argumentsFor(name, input);
    const fn = functions[name as keyof typeof functions] as Binding;
    if (status === "0") {
      const expected = numbers(output);
      assert.equal(expected.length, 1, location);
      assert.ok(expected[0] !== undefined);
      assert.equal(bits(fn(...args)), bits(expected[0]), location);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): number => fn(...args),
        { message: new RegExp(`^${code}: ${field === "-" ? "" : field}`) },
        location,
      );
    }
    replayed++;
  }
  assert.equal(seen.size, source.size);
  assert.equal(replayed, rows.filter((row): boolean => row[1] === "f64").length);
  for (const name of loaded.functionNames) assert.ok(covered.has(name), `no replay for ${name}`);
  t.diagnostic(
    `Replayed ${String(replayed)} f64 lines across ${String(covered.size)} custom functions`,
  );
});
