import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const excel = new URL("../", import.meta.url);
function isolated(change: (root: string) => void, command: string): string {
  const root = fs.mkdtempSync(join(tmpdir(), "excel-addin-"));
  try {
    fs.cpSync(excel, root, { recursive: true });
    change(root);
    const metadata = fs.readFileSync(join(root, "generated/functions.json"), "utf8");
    const result = spawnSync(
      process.execPath,
      [join(root, "tools/addin.mjs"), ...command.split(" ")],
      { encoding: "utf8" },
    );
    assert.notEqual(result.status, 0);
    if (command.endsWith("--check"))
      assert.equal(fs.readFileSync(join(root, "generated/functions.json"), "utf8"), metadata);
    return result.stdout + result.stderr;
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}
function replace(root: string, file: string, before: string, after: string): void {
  const path = join(root, file);
  const text = fs.readFileSync(path, "utf8");
  assert.ok(text.includes(before));
  fs.writeFileSync(path, text.replace(before, after));
}
await test("Given invalid inputs, When checked, Then diagnostics identify the error", (): void => {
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
      "@param slip Gas",
      "@param slip\n * @invalid Gas",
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
await test("Given metadata, When registration ids are compared, Then all 47 match", (): void => {
  const metadata = JSON.parse(
    fs.readFileSync(new URL("generated/functions.json", excel), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = fs.readFileSync(new URL("src/register.ts", excel), "utf8");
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
