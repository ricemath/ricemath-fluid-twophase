import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { FluidTwophaseError, load, STATUS } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});

const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);
const phases: Phases = [1000, 1, 1e-3, 1.8e-5];

await test("four Excel functions match f64 bits including quality endpoints", (): void => {
  assert.equal(engine(), loaded);
  for (const x of [0, 1e-30, 0.25, 0.5, 1]) {
    assert.ok(
      Object.is(
        functions.slip_void_fraction(x, phases, 2),
        loaded.f64.slipVoidFraction(x, phases, 2),
      ),
    );
    assert.ok(
      Object.is(
        functions.homogeneous_void_fraction(x, phases),
        loaded.f64.homogeneousVoidFraction(x, phases),
      ),
    );
    assert.ok(
      Object.is(functions.homogeneous_density(x, phases), loaded.f64.homogeneousDensity(x, phases)),
    );
    assert.ok(
      Object.is(functions.mcadams_viscosity(x, phases), loaded.f64.mcadamsViscosity(x, phases)),
    );
  }
});

await test("invalid inputs map to #NUM! with the input name", (): void => {
  for (const x of [-1, 2, NaN, Infinity]) {
    assert.throws((): number => functions.homogeneous_density(x, phases), /#NUM!.*x/);
  }
  assert.throws((): number => functions.slip_void_fraction(0.5, phases, 0), /#NUM!.*slip/);
});

await test("error kinds map through the supplied Excel error factory", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC, STATUS.BAD_CALL]) {
    const expected =
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): never =>
        call((): never => {
          throw new FluidTwophaseError(status, "failure", "x", "test reason");
        }),
      new RegExp(`${expected}.*x.*test reason`),
    );
  }
  const original = new Error("other exception");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});
