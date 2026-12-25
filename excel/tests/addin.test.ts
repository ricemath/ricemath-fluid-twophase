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
  for (const [before, after, command, error] of [
    ["@param x Gas", "@param x Changed", "functions-json --check", /SLIP_VOID_FRACTION.*line \d+/],
    [
      "Return the gas void fraction from quality and slip ratio.",
      "",
      "functions-json",
      /SLIP_VOID_FRACTION/,
    ],
    ["@param slip Gas", "@param slip\n * @invalid Gas", "functions-json", /SLIP_VOID_FRACTION/],
    ['DefaultValue="FLUIDTWOPHASE"', 'DefaultValue="WRONG"', "check-manifest", /manifest/],
    ["excel/src/functions.html", "excel/src/missing.html", "check-manifest", /manifest/],
    ["</OfficeApp>", "</Broken>", "check-manifest", /manifest/],
    ["</OfficeApp>", "</OfficeApp><", "check-manifest", /manifest/],
    ["0.1.2.0", "0.2.0.0", "check-manifest", /manifest/],
    ["excel/src/functions.html", "excel/src/missing.html", "build unused", /manifest/],
  ] as const) {
    assert.match(
      isolated((root): void => {
        replace(
          root,
          command.startsWith("functions-json") ? "src/functions.ts" : "manifest.xml",
          before,
          after,
        );
      }, command),
      error,
    );
  }
});
await test("Given metadata, When registration ids are compared, Then all 110 match", (): void => {
  const metadata = JSON.parse(
    fs.readFileSync(new URL("generated/functions.json", excel), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = fs.readFileSync(new URL("src/register.ts", excel), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map(
    (match): string => match[1] ?? "",
  );
  const plain = metadata.functions.filter((fn): boolean => !fn.id.endsWith("_U"));
  const withUncertainty = metadata.functions.filter((fn): boolean => fn.id.endsWith("_U"));
  const uncertainIds = [...source.matchAll(/^ {2}([A-Z_0-9]+_U): uncertain\./gm)].map(
    (match): string => match[1] ?? "",
  );
  assert.equal(plain.length, 60);
  assert.equal(withUncertainty.length, 50);
  assert.equal(ids.length, new Set(ids).size);
  assert.deepEqual(ids.sort(), plain.map((fn): string => fn.id).sort());
  assert.deepEqual(uncertainIds.sort(), withUncertainty.map((fn): string => fn.id).sort());
  for (const command of ["functions-json", "check-manifest"]) {
    const args = command === "functions-json" ? [command, "--check"] : [command];
    assert.equal(
      spawnSync(process.execPath, [new URL("tools/addin.mjs", excel).pathname, ...args]).status,
      0,
    );
  }
});
