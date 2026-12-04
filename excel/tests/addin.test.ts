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
await test("Given invalid metadata or manifest, When checked, Then diagnostics identify the error", (): void => {
  for (const [file, before, after, command, error] of [
    [
      "src/functions.ts",
      "@param x Gas mass fraction",
      "@param x Changed fraction",
      "functions-json --check",
      /SLIP_VOID_FRACTION.*line \d+/,
    ],
    [
      "src/functions.ts",
      "Return the gas void fraction from quality and slip ratio.",
      "",
      "functions-json",
      /SLIP_VOID_FRACTION/,
    ],
    [
      "src/functions.ts",
      "@param slip Gas velocity over liquid velocity (unitless), finite and greater than zero.",
      "@param slip",
      "functions-json",
      /SLIP_VOID_FRACTION/,
    ],
    [
      "manifest.xml",
      'DefaultValue="FLUIDTWOPHASE"',
      'DefaultValue="WRONG"',
      "check-manifest",
      /manifest/,
    ],
    [
      "manifest.xml",
      "excel/src/functions.html",
      "excel/src/missing.html",
      "check-manifest",
      /manifest/,
    ],
    ["manifest.xml", "</OfficeApp>", "</Broken>", "check-manifest", /manifest/],
    ["manifest.xml", "0.1.0.0", "0.2.0.0", "check-manifest", /manifest/],
  ] as const) {
    assert.match(
      isolated((root): void => {
        replace(root, file, before, after);
      }, command),
      error,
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
  for (const command of ["functions-json", "check-manifest"]) {
    const args = command === "functions-json" ? [command, "--check"] : [command];
    assert.equal(
      spawnSync(process.execPath, [new URL("tools/addin.mjs", excel).pathname, ...args]).status,
      0,
    );
  }
});
