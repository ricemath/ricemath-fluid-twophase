import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const excel = new URL("../", import.meta.url);
function isolated(change: (root: string) => void, command: string): string {
  const root = mkdtempSync(join(tmpdir(), "excel-addin-"));
  try {
    cpSync(excel, root, { recursive: true });
    change(root);
    const result = spawnSync(
      process.execPath,
      [join(root, "tools/addin.mjs"), ...command.split(" ")],
      { encoding: "utf8" },
    );
    assert.notEqual(result.status, 0);
    return result.stdout + result.stderr;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function replace(root: string, file: string, before: string, after: string): void {
  const path = join(root, file);
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(before));
  writeFileSync(path, text.replace(before, after));
}
await test("Given changed parameter text, When metadata is checked, Then the function and first differing line are reported", (): void => {
  const output = isolated((root): void => {
    replace(
      root,
      "src/functions.ts",
      "@param x Gas mass fraction",
      "@param x Changed mass fraction",
    );
  }, "functions-json --check");
  assert.match(output, /SLIP_VOID_FRACTION/);
  assert.match(output, /line \d+/);
});
await test("Given missing descriptions, When metadata is generated, Then the function is named", (): void => {
  for (const [before, after] of [
    ["Return the gas void fraction from quality and slip ratio.", ""],
    [
      "@param slip Gas velocity over liquid velocity (unitless), finite and greater than zero.",
      "@param slip",
    ],
  ]) {
    assert.ok(before !== undefined && after !== undefined);
    assert.match(
      isolated((root): void => {
        replace(root, "src/functions.ts", before, after);
      }, "functions-json"),
      /SLIP_VOID_FRACTION/,
    );
  }
});
await test("Given incorrect manifest resources or structure, When checked, Then validation fails", (): void => {
  for (const [before, after] of [
    ['DefaultValue="FLUIDTWOPHASE"', 'DefaultValue="WRONG"'],
    ["excel/src/functions.html", "excel/src/missing.html"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    assert.ok(before !== undefined && after !== undefined);
    assert.match(
      isolated((root): void => {
        replace(root, "manifest.xml", before, after);
      }, "check-manifest"),
      /manifest/i,
    );
  }
});
await test("Given metadata and registration, When ids are compared, Then all 47 ids match exactly", (): void => {
  const metadata = JSON.parse(readFileSync(new URL("generated/functions.json", excel), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(new URL("src/register.ts", excel), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map(
    (match): string => match[1] ?? "",
  );
  assert.equal(metadata.functions.length, 47);
  assert.equal(ids.length, new Set(ids).size);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
  assert.equal(
    spawnSync(process.execPath, [
      new URL("tools/addin.mjs", excel).pathname,
      "functions-json",
      "--check",
    ]).status,
    0,
  );
  assert.equal(
    spawnSync(process.execPath, [new URL("tools/addin.mjs", excel).pathname, "check-manifest"])
      .status,
    0,
  );
});
