import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);

/** Functions with a `_propagate` form in the C header that have no `_U` form, each with its reason. */
const CANNOT_HAVE_U: [string, string][] = [];

/** Names of the C functions that have an uncertainty form. */
function headerNames(): string[] {
  const dir = new URL("capi/include/", root);
  const names = new Set<string>();
  for (const file of readdirSync(dir).filter((f): boolean => f.includes("uncertain"))) {
    for (const line of readFileSync(new URL(file, dir), "utf8").split("\n")) {
      const match = /^int32_t rm_fluidtwophase_(\w+?)_propagate(_f32)?\(/.exec(line);
      if (match?.[1]) names.add(match[1]);
    }
  }
  return [...names].sort();
}

/** Names with a `_U` form in a copy of the register file. */
function registered(text: string): Set<string> {
  return new Set(
    [...text.matchAll(/^ {2}([A-Z_0-9]+)_U: uncertain\./gm)].map((m): string =>
      (m[1] ?? "").toLowerCase(),
    ),
  );
}

/** The names in the header that the register text does not cover. */
function missing(text: string): string[] {
  const have = registered(text);
  const excused = new Set(CANNOT_HAVE_U.map(([name]): string => name));
  return headerNames().filter((name): boolean => !have.has(name) && !excused.has(name));
}

const register = readFileSync(new URL("excel/src/register.ts", root), "utf8");

await test("Given the C header, When excel/ is read, Then every uncertainty form has a _U function", (): void => {
  assert.ok(headerNames().length >= 60);
  assert.deepEqual(missing(register), []);
});

await test("Given the exception list, When read, Then each exception has a real reason", (): void => {
  for (const [name, reason] of CANNOT_HAVE_U) {
    assert.ok(name !== "" && reason.length > 20, name);
    assert.ok(!/not written yet|todo|tbd/i.test(reason), name);
  }
});

await test("Given a copy without one new function, When the coverage runs, Then it fails and names the function", (): void => {
  const copy = register.replace(/^ {2}SHAH_CONDENSATION_HTC_U: .*\n/m, "");
  assert.notEqual(copy, register);
  assert.deepEqual(missing(copy), ["shah_condensation_htc"]);
});
