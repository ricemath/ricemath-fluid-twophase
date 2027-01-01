// Check the hand-written declarations against the actual module, without dependencies.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/fluid-twophase.js';

const base = new URL('../js/', import.meta.url);
const js = await readFile(new URL('fluid-twophase.js', base), 'utf8');
const types = await readFile(new URL('fluid-twophase.d.ts', base), 'utf8');
const pkg = JSON.parse(await readFile(new URL('package.json', base), 'utf8'));
const names = (text, pattern) => [...text.matchAll(pattern)].map((m) => m[1]).sort();
const values = /^export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|var|function|class)\s+(\w+)/gm;
assert.doesNotMatch(js, /\bexport\s*(?:\{|default\b)/);
assert.doesNotMatch(types, /\bexport\s*(?:\{|default\b)/);
assert.deepEqual(names(js, values), Object.keys(wrapper).sort());
assert.deepEqual(names(types, values), Object.keys(wrapper).sort());
const block = types.match(/export interface Functions\s*\{([^}]+)\}/);
assert.ok(block, 'Functions declaration is required');
const expansion = types.match(/export interface ExpansionFunctions\s*\{([^}]+)\}/);
assert.ok(expansion, "ExpansionFunctions declaration is required");
const overloads = names(block[1] + expansion[1], /^\s*(\w+)\s*\(/gm);
const members = [...new Set(overloads)];
// Each member has two overloads: the plain one first (returns number), then the measured one.
assert.equal(overloads.length, 2 * members.length, 'each Functions member has two overloads');
const lines = (block[1] + expansion[1]).split('\n').filter((l) => /^\s*\w+\(/.test(l));
for (let i = 0; i < lines.length; i += 2) {
  assert.match(lines[i], /\): number;$/, 'the plain overload is first');
  assert.match(lines[i + 1], /\): UncertainResult;$/, 'the measured overload is second');
  assert.equal(lines[i].trim().split('(')[0], lines[i + 1].trim().split('(')[0]);
}
const formTypes = await readFile(new URL('number-forms.d.ts', base), 'utf8');
const formMembers = names(formTypes, /^\s*(\w+)\s*\(/gm);
const m = await wrapper.load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_fluid_twophase_wasm.wasm'));
for (const precision of [m.f64, m.f32]) {
  assert.deepEqual([...members, ...formMembers, 'call'].sort(), Object.keys(precision).sort());
}
assert.equal(pkg.private, undefined, 'the package is published, not private');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.deepEqual(Object.keys(pkg[key] ?? {}), [], key);
}
console.log(`types check: ${Object.keys(wrapper).length} value exports, ${members.length} Functions members`);
