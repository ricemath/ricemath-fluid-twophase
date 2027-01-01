import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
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

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));
assert.ok(excelGate.startsWith("JS_TOOLS="));

await test("missing required tools fail the gate without changing the package", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file: string): Promise<Buffer> => readFile(new URL(`../${file}`, import.meta.url))),
  );
  const guard = /^require_tool\(\) \{[\s\S]*?^\}/m.exec(gate)?.[0];
  const requiredTools = /^require_tools ([\s\S]*?)\n\n/m.exec(gate)?.[1];
  assert.ok(guard, "gate defines the tool guard");
  assert.ok(requiredTools, "gate calls the prerequisite check");
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.ok(requiredTools.split(/\s+/).includes(tool), `${tool} is required by the gate`);
    const result: SpawnSyncReturns<string> = spawnSync(
      "bash",
      [
        "-c",
        `set -euo pipefail
command() {
  if [ "$1" = -v ] && [ "$2" = "${tool}" ]; then return 1; fi
  builtin command "$@"
}
${guard}
require_tool ${tool}`,
        "tools/gate.sh",
      ],
      { cwd: new URL("../../", import.meta.url), encoding: "utf8", timeout: 1000 },
    );
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  }
  const after = await Promise.all(
    files.map((file: string): Promise<Buffer> => readFile(new URL(`../${file}`, import.meta.url))),
  );
  assert.deepEqual(after, before);
});

await test("lint exceptions require a named rule and a reason with file and line", (): void => {
  const script = /if ! awk '([\s\S]*?)' \$\(find excel/.exec(excelGate)?.[1];
  assert.ok(script, "gate contains the lint exception check");
  const directive = ["eslint", "disable"].join("-");
  for (const suffix of ["", "-next-line", "-next-line no-console", "-next-line no-console -- "]) {
    const result: SpawnSyncReturns<string> = spawnSync("awk", [script, "-"], {
      input: `// ${directive}${suffix}\n`,
      encoding: "utf8",
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /-:1:.*named rule.*reason/);
  }
  const result: SpawnSyncReturns<string> = spawnSync("awk", [script, "-"], {
    input: `// ${directive}-next-line no-console -- Required output\n`,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stdout);
});
