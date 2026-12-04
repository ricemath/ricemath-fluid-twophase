import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { dirname, resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const read = (file) => readFileSync(join(excel, file), "utf8");
const requireValue = (ok, message) => {
  if (!ok) throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(excel, "src"))
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    for (const match of read(`src/${file}`).matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*(\w+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      requireValue(description, `${id}: missing description`);
      const params = [...doc.matchAll(/@param\s+(\w+)([^@]*)/g)];
      const parameters = match[3]
        .split(",")
        .map((part) => part.trim())
        .filter(Boolean)
        .map((part) => {
          const [name, type] = part.split(":").map((text) => text.trim());
          const text = params
            .find((param) => param[1] === name)?.[2]
            .trim()
            .replace(/\s+/g, " ");
          requireValue(text, `${id}: @param ${name} missing text`);
          requireValue(type === "number" || type === "Phases", `${id}: unsupported type ${type}`);
          return {
            name,
            description: text,
            type: "number",
            dimensionality: type === "Phases" ? "matrix" : "scalar",
          };
        });
      requireValue(
        params.length === parameters.length && match[4] === "number",
        `${id}: invalid signature`,
      );
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: { type: "number", dimensionality: "scalar" },
      });
    }
  }
  requireValue(
    functions.length && new Set(functions.map((fn) => fn.id)).size === functions.length,
    "Missing or duplicate function ids",
  );
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  if (!check) {
    mkdirSync(join(excel, "generated"), { recursive: true });
    writeFileSync(join(excel, "generated/functions.json"), expected);
    return;
  }
  const actual = read("generated/functions.json").split("\n");
  const lines = expected.split("\n");
  const index = lines.findIndex((line, i) => line !== actual[i]);
  if (index < 0 && lines.length === actual.length) return;
  const line = index < 0 ? lines.length : index;
  const id =
    [
      ...lines
        .slice(0, line + 1)
        .join("\n")
        .matchAll(/"id": "([^"]+)"/g),
    ].at(-1)?.[1] ?? "metadata";
  throw new Error(`${id}: functions.json differs at line ${line + 1}`);
}
// Parse the manifest's XML subset; reject declarations/entities beyond ordinary XML escaping.
function xml(text) {
  const stack = [],
    nodes = [];
  let roots = 0;
  for (const token of text.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? []) {
    if (token.startsWith("<!--") || token.startsWith("<?xml ")) continue;
    if (!token.startsWith("<")) {
      requireValue(stack.length || !token.trim(), "manifest: text outside root");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    const close = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (close) {
      requireValue(stack.pop()?.name === close[1], "manifest: mismatched XML tag");
      continue;
    }
    const open = /^<([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*)\s*(\/?)>$/.exec(token);
    requireValue(open, "manifest: malformed XML");
    const attrs = [...open[2].matchAll(/([\w:.-]+)="([^"]*)"/g)];
    requireValue(
      new Set(attrs.map((attr) => attr[1])).size === attrs.length,
      "manifest: duplicate attribute",
    );
    const node = {
      name: open[1],
      attrs: Object.fromEntries(attrs.map((attr) => [attr[1], attr[2]])),
      text: "",
    };
    if (!stack.length) roots++;
    nodes.push(node);
    if (!open[3]) stack.push(node);
  }
  requireValue(
    !stack.length && roots === 1 && nodes[0]?.name === "OfficeApp",
    "manifest: invalid XML root",
  );
  requireValue(
    !text.replace(/&(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);/g, "").includes("&"),
    "manifest: invalid entity",
  );
  return nodes;
}
function manifest() {
  const nodes = xml(read("manifest.xml"));
  const value = (name) => nodes.find((node) => node.name === name)?.text.trim();
  requireValue(
    /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(value("Id") ?? ""),
    "manifest: invalid GUID",
  );
  requireValue(
    value("Version") === JSON.parse(read("package.json")).version + ".0",
    "manifest: version mismatch",
  );
  const namespace = nodes.find((node) => node.name === "Namespace")?.attrs.resid;
  requireValue(
    nodes.some(
      (node) =>
        node.name === "bt:String" &&
        node.attrs.id === namespace &&
        node.attrs.DefaultValue === "FLUIDTWOPHASE",
    ),
    "manifest: wrong namespace",
  );
  const resources = new Map(
    nodes.filter((node) => node.attrs.id).map((node) => [node.attrs.id, node]),
  );
  for (const node of nodes) {
    if (node.attrs.resid)
      requireValue(
        resources.has(node.attrs.resid),
        `manifest: missing resource ${node.attrs.resid}`,
      );
    for (const url of [
      node.attrs.DefaultValue,
      node.name === "SourceLocation" ? node.attrs.DefaultValue : undefined,
    ]) {
      if (!url?.startsWith("https:")) continue;
      const parsed = new URL(url);
      const path = decodeURIComponent(parsed.pathname).slice(1);
      requireValue(
        parsed.origin === "https://localhost:3000" &&
          path.startsWith("excel/") &&
          !path.split("/").includes(".."),
        `manifest: invalid URL ${url}`,
      );
      const source = path.endsWith(".js") ? path.slice(0, -3) + ".ts" : path;
      requireValue(
        existsSync(join(excel, source.slice(6))) &&
          /^(excel\/src\/[^/]+\.(js|html)|excel\/generated\/functions.json)$/.test(path),
        `manifest: missing build resource ${path}`,
      );
    }
  }
}
function build(out) {
  requireValue(out, "build requires an output directory");
  manifest();
  functionsJson(true);
  const target = resolve(out);
  execFileSync("tsc", ["-p", join(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", target], {
    stdio: "inherit",
  });
  for (const file of [
    "excel/package.json",
    "wasm/js/fluid-twophase.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    mkdirSync(dirname(join(target, file)), { recursive: true });
    copyFileSync(join(repo, file), join(target, file));
  }
  const wasm = "ricemath_fluid_twophase_wasm.wasm";
  const source = join(repo, "target/wasm", wasm);
  if (existsSync(source)) copyFileSync(source, join(target, "excel/src", wasm));
  else console.log(`SKIPPED: ${wasm} is not built`);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) manifest();
  else if (command === "build") build(arg);
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
