// SVERIF D5.6, D5.10, D5.13 under Node: the 20 fresh oracle points of each function through the
// wasm wrapper in f64 and f32 within the fixture tolerance factors, and one error call per kind.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, FluidTwophaseError } from '../js/fluid-twophase.js';

const module = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/ricemath_fluid_twophase_wasm.wasm'));
const m = await load(module);
const text = await readFile(process.argv[3] ?? 'tests/sverif/generated/fresh_points.tsv', 'utf8');
const EPS = { f64: 2 ** -52, f32: 2 ** -23 };
const counts = new Map();
let failures = 0;
let base;
function report(message) {
  if (failures++ < 20) console.error(message);
}
for (const line of text.trimEnd().split('\n')) {
  if (line.startsWith('#') || line.startsWith('function\t')) continue;
  const [name, input, o64, o32, k64, k32] = line.split('\t');
  const args = input.split(' ').map(Number);
  if (name === 'homogeneous_void_fraction' && base === undefined) base = args;
  counts.set(name, (counts.get(name) ?? 0) + 1);
  for (const [type, o, k] of [['f64', Number(o64), Number(k64)], ['f32', Number(o32), Number(k32)]]) {
    let y;
    try {
      y = m[type].call(name, args);
    } catch (error) {
      report(`${type} ${name} ${input}: ${error}`);
      continue;
    }
    if (!(Math.abs(y - o) <= k * EPS[type] * Math.abs(o))) report(`${type} ${name} ${input}: got ${y}, oracle ${o}`);
  }
}
assert.equal(counts.size, 47, 'fresh points cover 47 functions');
for (const [name, count] of counts) assert.equal(count, 20, `${name} has 20 fresh points`);
assert.equal(failures, 0, `${failures} fresh point failures (at most 20 shown)`);

// Error calls: a bad input gives kind 1 with the argument name; a NoValue input gives kind 2.
function kindOf(type, name, args) {
  try {
    m[type].call(name, args);
  } catch (error) {
    assert.ok(error instanceof FluidTwophaseError, `${type} ${name}: a FluidTwophaseError`);
    return [error.status & 255, error.input || '-'];
  }
  return [0, '-'];
}
assert.ok(base, 'a homogeneous_void_fraction fresh point');
for (const type of ['f64', 'f32']) {
  assert.deepEqual(kindOf(type, 'homogeneous_void_fraction', base), [0, '-'], `${type} ok`);
  assert.deepEqual(kindOf(type, 'homogeneous_void_fraction', [Number.NaN, ...base.slice(1)]), [1, 'x'], `${type} InvalidInput`);
  assert.deepEqual(kindOf(type, 'lockhart_martinelli_xtt', [0, ...base.slice(1)]), [2, '-'], `${type} NoValue`);
}
console.log(`wasm sverif: ${47 * 20} fresh points in f64 and f32 within k; error kinds 1 and 2`);
