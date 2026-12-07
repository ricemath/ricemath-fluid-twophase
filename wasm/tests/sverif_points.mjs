// SVERIF D5.6, D5.10, D5.13 under Node: fresh points in f64 and f32 within k, error kinds 1 and 2.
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
// The absolute scale S of the bound k eps (|o| + S) of spec/gradient.yaml and spec/chisholm_b.yaml
// for dp_gas_only < dp_liquid_only (finding F5); 0 (bound k eps |o|) for other rows and functions.
function cancelScale(name, a) {
  const msh = name === 'muller_steinhagen_heck_gradient';
  const [x, dl, dg] = a;
  if ((!msh && name !== 'chisholm_b_multiplier' && name !== 'chisholm_b_gradient') || dg >= dl) return 0;
  if (msh) return (dl + 2 * (dl - dg) * x) * Math.cbrt(1 - x) + dg * x ** 3;
  const gamma = Math.sqrt(dg) / Math.sqrt(dl);
  const b = m.f64.call('chisholm_b_coefficient', [gamma, a[3]]);
  const s = 1 + (1 - gamma * gamma) * (b * (x * (1 - x)) ** 0.875 + x ** 1.75);
  return name === 'chisholm_b_gradient' ? s * dl : s;
}
for (const line of text.trimEnd().split('\n')) {
  // `d3_` lines are the route O edge rows of tests/sverif.rs (D3.13, D3.16), not fresh points.
  if (line.startsWith('#') || line.startsWith('function\t') || line.startsWith('d3_')) continue;
  const [name, input, o64, o32, k64, k32] = line.split('\t');
  const args = input.split(' ').map(Number);
  if (name === 'homogeneous_void_fraction' && base === undefined) base = args;
  counts.set(name, (counts.get(name) ?? 0) + 1);
  for (const [type, o, k] of [['f64', Number(o64), Number(k64)], ['f32', Number(o32), Number(k32)]]) {
    let y;
    try { y = m[type].call(name, args); } catch (error) { y = error; }
    const scale = cancelScale(name, type === 'f64' ? args : args.map(Math.fround));
    if (!(Math.abs(y - o) <= k * EPS[type] * (Math.abs(o) + scale))) report(`${type} ${name} ${input}: got ${y}, oracle ${o}`);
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
