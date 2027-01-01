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

const { EXAMPLES } = await import('./number-form-examples.mjs');
const { NUMBER_FORMS } = await import('../js/number-forms.js');
const plain = (value) => Array.isArray(value) ? value.map(plain) : typeof value === 'bigint' ? Number(value) : Number(value.num) / Number(value.den);
const mixed = (value) => Array.isArray(value) ? value.map(mixed) : value.den === 1n ? value.num : value;
const single = (value) => Array.isArray(value) ? value.map(Math.fround) : Math.fround(value);
for (const [member, args, ratios, exact] of EXAMPLES) {
  const row = NUMBER_FORMS.find((row) => row[0] === member);
  for (const namespace of [m.f64, m.f32]) {
    if (row[3] !== '-') test(`Given the indexed example, When ${namespace === m.f64 ? 'f64' : 'f32'}.${member}F32 runs, Then it agrees with the single precision form`, () => {
      const actual = namespace[member + 'F32'](...args);
      assert.equal(actual, m.f32[member](...args.map(single)));
      assert.equal(actual, Math.fround(actual));
    });
    if (row[4] !== '-') test(`Given the indexed example, When ${namespace === m.f64 ? 'f64' : 'f32'}.${member}Ratio runs, Then it agrees with the plain function`, () => {
      const result = namespace[member + 'Ratio'](...ratios);
      assert.deepEqual(namespace[member + 'Ratio'](...ratios.map(mixed)), result);
      if (exact !== null) assert.deepEqual(result, exact);
      const actual = typeof result === 'number' ? result : plain(result);
      const expected = m.f64[member](...args);
      assert.ok(Math.abs(actual - expected) <= 1e-12 * Math.max(1, Math.abs(expected)), member);
    });
  }
}

test('Given the number-form index, When coverage runs, Then every form is present or has a named reason', async () => {
  const table = await readFile('docs/number-forms.tsv', 'utf8');
  const omissions = await readFile('docs/wasm-number-form-omissions.md', 'utf8');
  const [header, ...lines] = table.trimEnd().split('\n').map((line) => line.split('\t'));
  for (const fields of lines) {
    const row = Object.fromEntries(header.map((key, i) => [key, fields[i]]));
    const bound = NUMBER_FORMS.find((entry) => entry[1] === row.function);
    for (const [column, ending] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[column] === '-') {
        if (bound) assert.equal(m.f64[bound[0] + ending], undefined);
        continue;
      }
      if (!bound) {
        assert.ok(omissions.includes('`' + row.function + '`'), row.function);
        continue;
      }
      assert.equal(typeof m.f64[bound[0] + ending], 'function', row.function + ending);
      assert.ok(EXAMPLES.some((entry) => entry[0] === bound[0]), row.function);
    }
  }
});

test('Given invalid number forms, When called, Then zero denominators, unsafe rounded integers and overflow are errors', () => {
  for (const namespace of [m.f64, m.f32]) {
    for (const bad of [9007199254740993n, { num: 9007199254740993n, den: 1n }, { num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n, { num: 1n, den: 1n << 63n }, 1, { num: 1, den: 1n }, null]) {
      assert.throws(() => namespace.martinelliParameterRatio(bad, 1n));
    }
    assert.throws(() => namespace.martinelliParameterF32(1e40, 1));
    assert.throws(() => namespace.martinelliParameterRatio());
    assert.deepEqual(namespace.equilibriumQualityRatio(9007199254740993n, 9007199254740992n, 9007199254740994n), { num: 1n, den: 2n });
    assert.deepEqual(namespace.equilibriumQualityRatio({ num: -3n, den: -1n }, 2n, 4n), { num: 1n, den: 2n });
    assert.equal(namespace.martinelliParameterRatio({ num: 8n, den: 2n }, 1n), 2);
    assert.equal(namespace.homogeneousVoidFractionRatio({ num: 1n, den: 2n }, { rho_liquid: 1000n, rho_gas: 1n, mu_liquid: { num: 1n, den: 1000n }, mu_gas: { num: 1n, den: 100000n } }), m.f64.homogeneousVoidFraction(0.5, [1000, 1, 0.001, 0.00001]));
  }
});

test('Given signed boundaries and wide exact results, When ratios cross the ABI, Then all bits survive', () => {
  const top = (1n << 63n) - 1n;
  assert.deepEqual(m.f64.chisholmGasMultiplierRatio(top, 1n), { num: 1n + top * (top + 1n), den: 1n });
  assert.deepEqual(m.f64.equilibriumQualityRatio(-(1n << 63n), -(1n << 63n), 0n), { num: 0n, den: 1n });
  assert.throws(() => m.f64.twoPhaseWeberNumberRatio(top, { num: 1n, den: top }, top, { num: 1n, den: top }));
});
