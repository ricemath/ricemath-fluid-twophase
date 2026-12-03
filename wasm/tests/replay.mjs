// Replay the native example's bit stream through the JavaScript wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, FluidTwophaseError } from '../js/fluid-twophase.js';

const module = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/ricemath_fluid_twophase_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const text = await readFile(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8');
const buffer = new DataView(new ArrayBuffer(8));
function bits(value) {
  buffer.setFloat64(0, value, true);
  return buffer.getBigUint64(0, true).toString(16).padStart(16, '0');
}
function number(hex) {
  assert.match(hex, /^[0-9a-f]{16}$/);
  buffer.setBigUint64(0, BigInt(`0x${hex}`), true);
  return buffer.getFloat64(0, true);
}
let count = 0;
let end;
let differences = 0;
const seen = new Set();
const samples = new Map();
for (const line of text.trimEnd().split('\n')) {
  assert.equal(end, undefined, 'END must be the final line');
  if (/^END \d+$/.test(line)) {
    end = Number(line.slice(4));
    continue;
  }
  const columns = line.split('\t');
  assert.equal(columns.length, 8, 'R line has eight columns');
  const [tag, type, idText, label, input, expected, status, field] = columns;
  assert.equal(tag, 'R');
  assert.ok(type === 'f64' || type === 'f32');
  assert.match(idText, /^\d+$/);
  const id = Number(idText);
  assert.ok(id < m.functionNames.length, 'unknown function number');
  const args = input.split(' ').map(number);
  const name = m.functionNames[id];
  seen.add(`${type}:${id}`);
  let got = '-';
  let gotStatus = 0;
  let gotField = '-';
  try {
    const result = m[type].call(name, args);
    got = (Array.isArray(result) ? result : [result]).map(bits).join(' ');
    samples.set(`${type}:${name}`, { args, got });
  } catch (error) {
    if (!(error instanceof FluidTwophaseError)) throw error;
    gotStatus = error.status;
    gotField = error.input || '-';
  }
  if (got !== expected || String(gotStatus) !== status || gotField !== field || gotStatus === 100) {
    if (differences++ < 20) console.error(`${type} ${id} ${label}: expected ${status}/${expected}/${field}, got ${gotStatus}/${got}/${gotField}`);
  }
  count++;
}
assert.equal(count, end, 'row count must match END');
for (const type of ['f64', 'f32']) {
  for (let id = 0; id < m.functionNames.length; id++) {
    assert.ok(seen.has(`${type}:${id}`), `missing ${type} function ${id}`);
  }
  // Exercise named members with phase grouping and different argument layouts.
  for (const [name, member, group] of [
    ['homogeneous_void_fraction', 'homogeneousVoidFraction', (a) => [a[0], a.slice(1, 5)]],
    ['friction_gradient', 'frictionGradient', (a) => a],
    ['acceleration_pressure_change', 'accelerationPressureChange',
      (a) => [a[0], a[1], a[2], a.slice(3, 7), a[7], a[8], a.slice(9, 13)]],
  ]) {
    const sample = samples.get(`${type}:${name}`);
    assert.ok(sample, `no successful sample for ${name}`);
    assert.equal(bits(m[type][member](...group(sample.args))), sample.got, member);
  }
}
assert.equal(differences, 0, `${differences} fixture differences (at most 20 shown)`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
