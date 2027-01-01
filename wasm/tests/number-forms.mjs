import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../js/fluid-twophase.js';
const m = await load(await readFile(process.env.RICEMATH_FLUID_TWOPHASE_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm'));
test('Given a rounded ratio form, When an integer is not exactly held by f64, Then it is refused', () => {
  assert.throws(() => m.f64.martinelliParameterRatio(9007199254740993n, 1n));
});
test('Given exact inputs, When equilibrium quality runs, Then the result is an exact ratio', () => {
  assert.deepEqual(m.f64.equilibriumQualityRatio(3n, 2n, 4n), { num: 1n, den: 2n });
});
