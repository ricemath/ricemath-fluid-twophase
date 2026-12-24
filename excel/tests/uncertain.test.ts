import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));

type Fn = (...args: unknown[]) => number | (number | string)[][];
const plainFns = plain as unknown as Record<string, Fn>;
const uncertainFns = uncertain as unknown as Record<string, Fn>;
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const shapes = new Map<string, boolean[]>();
for (const match of source.matchAll(/export function (\w+)\(([^)]*)\): number/g)) {
  const [, name, params] = match;
  shapes.set(
    name ?? "",
    (params ?? "").split(",").map((part): boolean => part.includes("Phases")),
  );
}
const table = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);

/** Group a flat list of inputs into the arguments of the Excel function. */
function group<T>(flat: T[], shape: boolean[]): (T | T[])[] {
  let at = 0;
  return shape.map((isPhases): T | T[] => {
    if (!isPhases) return flat[at++] as T;
    at += 4;
    return flat.slice(at - 4, at);
  });
}

await test("Given the reference table, When the _U functions run, Then value and std_dev agree", (): void => {
  let checked = 0;
  for (const line of table.split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const [name = "", count = "0", ...numbers] = line.split("\t");
    const shape = shapes.get(name);
    const fn = uncertainFns[`${name}_u`];
    if (!shape || !fn) continue;
    const n = Number(count);
    const inputs = numbers.slice(0, n).map(Number);
    const [value = 0, ...gradient] = numbers.slice(n).map(Number);
    // A 1e-6 relative std_dev keeps the call away from every seam and every limit.
    const devs = inputs.map((x): number => Math.abs(x) * 1e-6 + 1e-12);
    const out = fn(...group(inputs, shape), ...group(devs, shape)) as (number | string)[][];
    const row = out[0] as (number | string)[];
    if (name.startsWith("cooper")) console.log(JSON.stringify([group(inputs, shape), group(devs, shape), shape]));
    const variance = gradient.reduce((sum, g, i): number => sum + (g * (devs[i] ?? 0)) ** 2, 0);
    const plainValue = plainFns[name]?.(...group(inputs, shape)) as number;
    assert.ok(Object.is(row[0], plainValue), `${name}: value bits equal the plain call`);
    assert.ok(Math.abs((row[0] as number) - value) <= 1e-9 * Math.abs(value) + 1e-12, name);
    assert.ok(
      Math.abs((row[1] as number) - Math.sqrt(variance)) <= 1e-6 * Math.sqrt(variance) + 1e-18,
      `${name}: std_dev ${String(row[1])} vs ${String(Math.sqrt(variance))} ${line}`,
    );
    assert.equal(row[2], "", `${name}: note`);
    checked += 1;
  }
  assert.ok(checked >= 20, `only ${String(checked)} reference rows replayed`);
});

await test("Given empty or zero std_dev cells, When called, Then std_dev is 0 and the value is the plain value", (): void => {
  const phases: Phases = [1000, 1, 1e-3, 1.8e-5];
  const zero: Phases = [0, 0, 0, 0];
  const out = uncertain.homogeneous_density_u(0.3, phases, 0, zero);
  assert.deepEqual(out[0]?.slice(1), [0, ""]);
  assert.ok(Object.is(out[0]?.[0], plain.homogeneous_density(0.3, phases)));
  const blank = uncertain.homogeneous_density_u(
    0.3,
    phases,
    "" as unknown as number,
    ["", "", "", ""] as unknown as Phases,
  );
  assert.deepEqual(blank, out);
});

await test("Given a bad std_dev, When called, Then the error names std_dev", (): void => {
  const phases: Phases = [1000, 1, 1e-3, 1.8e-5];
  const zero: Phases = [0, 0, 0, 0];
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(
      (): unknown => uncertain.homogeneous_density_u(0.3, phases, bad, zero),
      /#NUM!.*std_dev/,
    );
  }
});

await test("Given x near 1, When called, Then the note holds the near_limit warning", (): void => {
  const phases: Phases = [1000, 1, 1e-3, 1.8e-5];
  const out = uncertain.homogeneous_density_u(0.999, phases, 0.01, [0, 0, 0, 0]);
  assert.equal(out[0]?.[2], "near_limit: x");
});
