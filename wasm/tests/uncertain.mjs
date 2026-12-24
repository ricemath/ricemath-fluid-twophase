// Uncertain inputs of the JavaScript wrapper: plain compatibility, the reference rows, independent
// variance, invalid inputs, the range warning, corners, jumps and the pages.
// Run: node --test wasm/tests/uncertain.mjs [module.wasm]   (default target/wasm/ricemath_fluid_twophase_wasm.wasm)
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { FluidTwophaseError, load } from '../js/fluid-twophase.js';

const root = new URL('../../', import.meta.url);
const wasm = process.env.FLUID_TWOPHASE_WASM ?? 'target/wasm/ricemath_fluid_twophase_wasm.wasm';
const m = await load(await readFile(new URL(wasm, root)));
const dts = await readFile(new URL('wasm/js/fluid-twophase.d.ts', root), 'utf8');
const phases = [1000, 1.2, 1e-3, 1e-5];
const snake = (name) => name.replace(/[A-Z0-9]/g, (c) => `_${c.toLowerCase()}`);

/** Plain members with the kind of each argument ("phases" or "number"), from the first overload. */
const shapes = new Map();
for (const line of dts.split('\n')) {
  const found = line.match(/^ {2}(\w+)\(([^)]*)\): number;$/);
  if (found) shapes.set(found[1], found[2].split(', ').map((a) => (a.endsWith(': Phases') ? 'phases' : 'number')));
}
const memberOf = new Map([...shapes.keys()].map((member) => [snake(member), member]));

/** Groups a flat list of numbers into the arguments of a member. */
function group(member, flat) {
  const out = [];
  let at = 0;
  for (const kind of shapes.get(member)) {
    if (kind === 'phases') {
      out.push(flat.slice(at, at + 4));
      at += 4;
    } else {
      out.push(flat[at]);
      at += 1;
    }
  }
  return out;
}

const bits = (x) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return view.getBigUint64(0);
};

/** Captures console.warn while `f` runs. */
function warned(f) {
  const lines = [];
  const original = console.warn;
  console.warn = (...a) => lines.push(a.join(' '));
  try {
    return [f(), lines];
  } finally {
    console.warn = original;
  }
}

// Feature: JavaScript, scenario: Plain JavaScript compatibility.
test('plain calls keep their first overload, result type and bits', () => {
  assert.equal(shapes.size, 60);
  for (const [member, kinds] of shapes) {
    const over = dts.match(new RegExp(`^ {2}${member}\\(.*\\): UncertainResult;$`, 'm'));
    assert.ok(over, `${member} has a measured overload`);
    assert.ok(dts.indexOf(`  ${member}(`) < dts.indexOf(over[0]), `${member}: the plain overload is first`);
    assert.equal(typeof kinds.length, 'number');
  }
  const x = m.f64.homogeneousVoidFraction(0.3, phases);
  assert.equal(typeof x, 'number');
  assert.equal(bits(x), bits(m.f64.call('homogeneous_void_fraction', [0.3, phases])));
  assert.throws(() => m.f64.homogeneousVoidFraction(2, phases), (e) => e instanceof FluidTwophaseError && e.status === 257);
});

// Feature: JavaScript, scenario: JavaScript reference calculations (tests/data/uncertain_reference.tsv).
const rows = (await readFile(new URL('tests/data/uncertain_reference.tsv', root), 'utf8'))
  .split('\n')
  .filter((l) => l && !l.startsWith('#'))
  .map((l) => l.split('\t'));

test('nominal bits, stdDev and gradient match the reference rows, in input order', () => {
  let checked = 0;
  for (const [name, n, ...rest] of rows) {
    const member = memberOf.get(name);
    if (member === undefined) continue;
    const count = Number(n);
    const inputs = rest.slice(0, count).map(Number);
    const derivatives = rest.slice(count + 1, 2 * count + 1).map(Number);
    // Mixed: even inputs measured with 0.5 % of their value, odd inputs exact; the first has deviation 0.
    const deviations = inputs.map((v, i) => (i % 2 === 0 && i > 0 ? Math.abs(v) * 0.005 : 0));
    const mixed = [];
    let at = 0;
    const flat = inputs.map((v, i) => (deviations[i] > 0 || i === 0 ? { value: v, stdDev: deviations[i] } : v));
    for (const kind of shapes.get(member)) {
      if (kind === 'phases') {
        mixed.push(flat.slice(at, at + 4));
        at += 4;
      } else {
        mixed.push(flat[at]);
        at += 1;
      }
    }
    const [result] = warned(() => m.f64[member](...mixed));
    if (result.stdDev === null) continue; // a jump: covered by the jump test
    const plain = m.f64[member](...group(member, inputs));
    assert.equal(bits(result.value), bits(plain), `${name}: nominal bits`);
    assert.equal(result.gradient.length, count, `${name}: one entry per input`);
    result.gradient.forEach((g, i) => {
      if (Number.isFinite(derivatives[i])) assert.ok(Math.abs(g - derivatives[i]) <= 1e-9 * Math.max(1, Math.abs(derivatives[i])) + 1e-12, `${name} d${i}: ${g} vs ${derivatives[i]}`);
    });
    // Independent variance with the returned gradient (a corner widens stdDev by its step).
    if (result.warnings.length === 0) {
      const variance = result.gradient.reduce((sum, g, i) => sum + (g * deviations[i]) ** 2, 0);
      assert.ok(Math.abs(result.stdDev - Math.sqrt(variance)) <= 1e-9 * Math.sqrt(variance) + 1e-300, `${name}: variance`);
    }
    // All exact inputs: zero deviation.
    const exact = m.f64[member](...group(member, inputs).map((a) => (Array.isArray(a) ? a.map((v) => ({ value: v, stdDev: 0 })) : { value: a, stdDev: 0 })));
    assert.equal(exact.stdDev, 0, `${name}: exact inputs`);
    checked += 1;
  }
  assert.ok(checked >= 50, `checked ${checked} rows`);
});

test('the five basic functions give the plain bits and a finite deviation', () => {
  for (const member of ['homogeneousVoidFraction', 'homogeneousDensity', 'mcadamsViscosity', 'lockhartMartinelliXtt']) {
    const r = m.f64[member]({ value: 0.3, stdDev: 0.01 }, phases);
    assert.equal(bits(r.value), bits(m.f64[member](0.3, phases)));
    assert.ok(r.stdDev > 0 && r.gradient.length === 5);
  }
  const r = m.f64.slipVoidFraction({ value: 0.3, stdDev: 0.01 }, phases, { value: 2, stdDev: 0.1 });
  assert.equal(r.gradient.length, 6);
  assert.equal(bits(r.value), bits(m.f64.slipVoidFraction(0.3, phases, 2)));
  // Central difference of the plain call checks the gradient of the density.
  const h = 1e-6;
  const d = (m.f64.homogeneousDensity(0.3 + h, phases) - m.f64.homogeneousDensity(0.3 - h, phases)) / (2 * h);
  assert.ok(Math.abs(m.f64.homogeneousDensity({ value: 0.3, stdDev: 0.01 }, phases).gradient[0] - d) < 1e-4 * Math.abs(d));
});

// Scenario: JavaScript independent variance.
test('variance is the sum of squared gradient-weighted deviations', () => {
  const r = m.f64.ziviVoidFraction({ value: 0.3, stdDev: 0.01 }, [{ value: 1000, stdDev: 5 }, { value: 1.2, stdDev: 0.06 }, 1e-3, 1e-5]);
  const s = [0.01, 5, 0.06, 0, 0];
  const variance = r.gradient.reduce((sum, g, i) => sum + (g * s[i]) ** 2, 0);
  assert.ok(Math.abs(r.stdDev - Math.sqrt(variance)) <= 1e-12 * r.stdDev);
  // A deviation keeps the unit of its input: scaling the input and its deviation by 1000 scales nothing else.
  const b = m.f64.martinelliParameter({ value: 300, stdDev: 3 }, { value: 150, stdDev: 1.5 });
  const k = m.f64.martinelliParameter({ value: 3e5, stdDev: 3e3 }, { value: 1.5e5, stdDev: 1.5e3 });
  assert.ok(Math.abs(b.stdDev - k.stdDev) <= 1e-9 * b.stdDev);
});

// Scenario: JavaScript invalid inputs.
test('invalid inputs report the reason', () => {
  const bad = (f) => assert.throws(f, (e) => e instanceof FluidTwophaseError);
  for (const stdDev of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.ziviVoidFraction({ value: 0.3, stdDev }, phases), (e) => e instanceof FluidTwophaseError && e.status === 1 && /std_dev/.test(e.reason) && e.input === 'x');
  }
  class Uncertain {
    constructor() {
      this.value = 0.3;
      this.stdDev = 0.01;
    }
  }
  assert.throws(() => m.f64.ziviVoidFraction(new Uncertain(), phases), (e) => e instanceof FluidTwophaseError && /correlation/.test(e.reason));
  assert.throws(() => m.f64.ziviVoidFraction(0.3, [new Uncertain(), 1.2, 1e-3, 1e-5]), (e) => /correlation/.test(e.reason));
  let plain;
  try {
    m.f64.ziviVoidFraction(2, phases);
  } catch (e) {
    plain = e;
  }
  assert.throws(() => m.f64.ziviVoidFraction({ value: 2, stdDev: 0.01 }, phases), (e) => e.status === plain.status && e.reason === plain.reason && e.input === plain.input);
  bad(() => m.f64.ziviVoidFraction({ value: 0.3 }, phases));
});

// Scenario: JavaScript range warning.
test('a near range warning keeps the full result and names the input twice', () => {
  const [r, lines] = warned(() => m.f64.ziviVoidFraction({ value: 0.995, stdDev: 0.01 }, phases));
  assert.deepEqual(r.warnings, [{ kind: 'near_limit', input: 'x' }]);
  assert.deepEqual(lines, ['near_limit: x']);
  assert.ok(Number.isFinite(r.stdDev) && r.gradient.length === 5);
});

// Scenario: JavaScript corners.
test('a corner keeps the result, warns, and widens the deviation', () => {
  const [r, lines] = warned(() => m.f64.chisholmBCoefficient({ value: 5, stdDev: 0.01 }, { value: 500, stdDev: 3 }));
  assert.deepEqual(r.warnings, [{ kind: 'near_limit', input: 'mass_flux' }]);
  assert.equal(lines.length, 1);
  assert.ok(r.stdDev >= 0.0096 * 3 && Number.isFinite(r.stdDev));
  const [z] = warned(() => m.f64.chisholmBCoefficient({ value: 5, stdDev: 0 }, { value: 500, stdDev: 0 }));
  assert.equal(z.stdDev, 0);
  assert.deepEqual(z.gradient.map(Number.isFinite), [true, true]);
});

// Scenario: JavaScript jumps.
test('a jump nulls the affected outputs only', () => {
  const r = m.f64.chisholmBCoefficient({ value: 9.5, stdDev: 0.01 }, { value: 300, stdDev: 1 });
  assert.equal(r.stdDev, null);
  assert.equal(r.gradient, null);
  assert.match(r.unavailable.stdDev, /\S/);
  assert.equal(bits(r.value), bits(m.f64.chisholmBCoefficient(9.5, 300)));
  assert.deepEqual(r.warnings, []);
});

test('f32 gives rounded results', () => {
  const r = m.f32.ziviVoidFraction({ value: 0.3, stdDev: 0.01 }, phases);
  assert.equal(Math.fround(r.value), r.value);
  assert.equal(Math.fround(r.stdDev), r.stdDev);
});

// Scenario: JavaScript documentation and gate.
test('both pages show plain calls first, then the uncertainty section with independence and the gradient', async () => {
  for (const page of ['docs/wasm.md', 'wasm/js/README.md']) {
    const text = await readFile(new URL(page, root), 'utf8');
    const at = text.indexOf('## Uncertain inputs');
    assert.ok(at > 0, `${page}: section`);
    assert.ok(text.indexOf('f64.ziviVoidFraction(0.3, phases);') > -1 || text.includes('Plain call'), page);
    const body = text.slice(at, text.indexOf('\n## ', at + 5));
    assert.ok(body.indexOf('// Plain call') < body.indexOf('// Same call with an uncertainty'), page);
    assert.match(body, /Plain calls do not change/);
    assert.match(body, /\*\*The inputs are independent\.\*\*/);
    assert.match(body, /use the gradient/);
    for (const text2 of [String(m.f64.ziviVoidFraction(0.3, phases))]) assert.ok(body.includes(text2), page);
  }
});
