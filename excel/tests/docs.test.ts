import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(
    document.slice(start + after.length),
  );
  assert.ok(match, `missing ${language} block`);
  return (match[1] ?? "") + "\n";
}

function compareLines(actual: string, expected: string): void {
  const actualLines = actual.trimEnd().split("\n");
  const expectedLines = expected.trimEnd().split("\n");
  for (let index = 0; index < Math.max(actualLines.length, expectedLines.length); index++) {
    assert.equal(
      actualLines[index],
      expectedLines[index],
      `example output line ${String(index + 1)}`,
    );
  }
}

await test("Given the document, When the example runs, Then the output matches", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
  assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      path,
    ],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareLines(result.stdout, block(document, "text", marker));
});

await test("Given the document, When its example source is read, Then it matches the source file", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  assert.equal(
    block(document, "ts", marker),
    await readFile(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

await test("Given a changed document output line, When compared, Then the diagnostic names that line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const expected = block(document, "text", marker);
  const lines = expected.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(line + "\n", line + " changed\n");
    assert.notEqual(changed, document);
    assert.throws(
      (): void => {
        compareLines(expected, block(changed, "text", marker));
      },
      new RegExp(`example output line ${String(index + 1)}\\b`),
    );
  }
  assert.throws((): void => {
    compareLines("first\nsecond\n", "first\nchanged\n");
  }, /example output line 2/);
  assert.throws((): void => {
    compareLines("first\n", "first\nextra\n");
  }, /example output line 2/);
});

await test("Given the document, When inspected, Then every id and required section is present", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions) {
    assert.ok(
      document.includes(`| [\`FLUIDTWOPHASE.${fn.id}\`](#`) &&
        document.includes(`### \`${fn.id}\`\n`),
      `missing function ${fn.id}`,
    );
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /owner steps/i);
  assert.ok(!document.includes("TODO"));
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(readme.split("- [Excel add-in](docs/excel.md)").length, 2);
});

await test("Given each function section, When its example is replayed, Then the printed result matches", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const path = process.env.RICEMATH_FLUID_TWOPHASE_WASM;
  assert.ok(path, "RICEMATH_FLUID_TWOPHASE_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const phases: Phases = [1000, 1.2, 0.001, 0.00001];
  const members = functions as unknown as Record<string, (...args: (number | Phases)[]) => number>;
  const pattern = /^### `(\w+)`\n[\s\S]*?```text\n=FLUIDTWOPHASE\.(\w+)\(([^)]*)\)\n(.*)\n```/gm;
  let count = 0;
  for (const match of document.matchAll(pattern)) {
    const [, heading, name, args, printed] = match;
    assert.equal(name, heading, `example of ${String(heading)} names its own function`);
    const values = (args ?? "")
      .split(",")
      .map((item): number | Phases => (item.includes(":") ? phases : Number(item)));
    const fn = members[(name ?? "").toLowerCase()];
    assert.ok(fn, `unknown function ${String(name)}`);
    assert.equal(fn(...values).toPrecision(12), printed, `example of ${String(name)}`);
    count += 1;
  }
  assert.equal(count, 47);
});
