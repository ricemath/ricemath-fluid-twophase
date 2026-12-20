import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const view = new DataView(new ArrayBuffer(8));
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(" ").map((hex): number => {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number): bigint {
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}
export async function fixtures(): Promise<Map<string, string[]>> {
  const rows = new Map<string, string[]>();
  const files = `fixtures/values data/acceleration data/chisholm_b data/drift_2 data/flow_2 data/gronnerud data/void_slip_2 fixtures/boiling_condensation`;
  for (const base of files.split(" ")) {
    for (const suffix of ["", "_f32"]) {
      const file = `${base}${suffix}.tsv`;
      const text = await readFile(new URL(`../../../tests/${file}`, import.meta.url), "utf8");
      text.split(/\r?\n/).forEach((line, index): void => {
        if (line && !line.startsWith("#") && !line.startsWith("function\t"))
          rows.set(
            `${suffix === "_f32" ? "f32" : "f64"} ${file}:${String(index + 1)}`,
            line.split("\t"),
          );
      });
    }
  }
  const critical = "fixtures/critical_fittings.tsv";
  const text = await readFile(new URL(`../../../tests/${critical}`, import.meta.url), "utf8");
  for (const precision of ["f64", "f32"]) {
    text.split(/\r?\n/).forEach((line, index): void => {
      if (line && !line.startsWith("#") && !line.startsWith("function\t"))
        rows.set(`${precision} critical_fittings.tsv:${String(index + 1)}`, line.split("\t"));
    });
  }
  return rows;
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_FLUID_TWOPHASE_RESULTS;
  assert.ok(path, "RICEMATH_FLUID_TWOPHASE_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trimEnd().split(/\r?\n/);
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line): string[] => {
    const fields = line.split("\t");
    assert.equal(fields[0], "R");
    assert.equal(fields.length, 8);
    return fields;
  });
}
