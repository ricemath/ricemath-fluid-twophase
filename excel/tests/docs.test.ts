import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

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
  assert.ok(
    document.includes(`This page has ${String(metadata.functions.length)} functions.`),
    "documented function count must match the registered API",
  );
  for (const fn of metadata.functions) {
    assert.ok(
      document.includes(`| [\`FLUIDTWOPHASE.${fn.id}\`](#${fn.id.toLowerCase()}) |`),
      `missing function ${fn.id}`,
    );
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  for (const section of ["Status", "How it works", "Build checks", "Example program"]) {
    assert.ok(document.includes(`### ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /owner steps/i);
  assert.ok(!document.includes("TODO"));
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(
    readme.split(
      "[Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md)",
    ).length,
    2,
  );
});
