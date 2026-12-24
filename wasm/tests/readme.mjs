// The npm page wasm/js/README.md: the Node example runs on the built package and prints the output of
// its comments; section order; absolute https links; no old repository name.
// Every function section has an example whose printed result the test compares.
// Run: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const run = (file, args, cwd) => execFileSync(file, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
const OLD_REPOSITORY_NAME = 'ricemath-fluid-twophase-rust';
const SECTIONS = [
  '# @ricemath/fluid-twophase, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Uncertain inputs', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

/** Lines of the README that name the old repository name, as "line N: text". */
function oldNameProblems(text) {
  return text.split('\n').flatMap((line, i) => (line.includes(OLD_REPOSITORY_NAME) ? [`line ${i + 1}: ${line}`] : []));
}

/** Link targets that do not start with https://, as "line N: target". */
function linkProblems(text) {
  const bad = [];
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>/g)) {
      const target = m[1] ?? m[2];
      if (!target.startsWith('https://') && !target.startsWith('#')) bad.push(`line ${i + 1}: ${target}`);
    }
  });
  return bad;
}

/** Headings (lines that start with "# " or "## " outside code blocks), in order. */
function headings(text) {
  let fenced = false;
  const found = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line);
  }
  return found;
}

/** Text of the js code blocks under the heading (up to the next "## " heading) that have `// prints:` lines. */
function printBlocks(text, heading) {
  const start = text.indexOf(`\n${heading}\n`);
  assert.ok(start >= 0, `no ${heading}`);
  const section = text.slice(start + 1).split(/\n## /)[1] ? text.slice(start + 1).split(/\n## /)[0] : text.slice(start + 1);
  const blocks = [...section.matchAll(/```js\n([\s\S]*?)```/g)].map((m) => m[1]).filter((c) => c.includes('// prints: '));
  assert.ok(blocks.length >= 2, `fewer than two printing blocks under ${heading}`);
  return blocks;
}

/** Function sections: [{ name, code, expected }] from each js block that a text block follows. */
function exampleBlocks(text) {
  const body = text.slice(text.indexOf('\n## Functions\n')).split('\n## Errors\n')[0];
  return [...body.matchAll(/\n### `(\w+)`[\s\S]*?```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/g)]
    .map((m) => ({ name: m[1], code: m[2], expected: m[3].trimEnd().split('\n') }));
}

/** The `// prints: ...` comments, in order. */
function expectedOutput(code) {
  return code.split('\n').flatMap((l) => (l.startsWith('// prints: ') ? [l.slice('// prints: '.length)] : []));
}

const readme = await readFile(join(pkgDir, 'README.md'), 'utf8');

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  assert.deepEqual(linkProblems(readme), []);
});

test('no line names the old repository name', () => {
  assert.deepEqual(oldNameProblems(readme), []);
});

test('a line that names the old repository name is reported with its line number', () => {
  const bad = readme + `\nSee https://github.com/ricemath/${OLD_REPOSITORY_NAME}\n`;
  const problems = oldNameProblems(bad);
  assert.equal(problems.length, 1);
  assert.match(problems[0], /^line \d+: See /);
});

test('a link that is not absolute https is reported', () => {
  assert.equal(linkProblems('[a](docs/wasm.md) [b](http://x.org) [c](https://x.org)').length, 2);
});

test('every function has a section and an example', () => {
  const names = [...readme.matchAll(/^\| \[`(\w+)`\]\(#/gm)].map((m) => m[1]);
  assert.ok(names.length >= 45, 'the index lists every member');
  const blocks = exampleBlocks(readme);
  assert.deepEqual(blocks.map((b) => b.name), names);
  for (const name of names) assert.ok(readme.includes(`\n### \`${name}\`\n`), name);
  for (const key of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
    assert.equal(readme.split(`**${key}:**`).length - 1, names.length, key);
  }
});

test('the Quick start and the function examples run on the built package and print what the page shows', async () => {
  const codes = printBlocks(readme, '## Quick start');
  const examples = exampleBlocks(readme);
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const work = await mkdtemp(join(tmpdir(), 'fluid-twophase-readme-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
    const app = join(work, 'app');
    await mkdir(app);
    await writeFile(join(app, 'package.json'), JSON.stringify({ name: 'app', private: true, type: 'module' }));
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
    for (const [i, code] of codes.entries()) {
      await writeFile(join(app, `quick${i}.mjs`), code);
      assert.deepEqual(run(process.execPath, [`quick${i}.mjs`], app).trimEnd().split('\n'), expectedOutput(code));
    }
    const program = ["import { load } from '@ricemath/fluid-twophase';", 'const { f64, f32 } = await load();']
      .concat(examples.map((e, i) => `console.log('@@${i}');\n${e.code}`)).join('\n');
    await writeFile(join(app, 'examples.mjs'), program);
    const lines = run(process.execPath, ['examples.mjs'], app).trimEnd().split('\n');
    const got = [];
    for (const line of lines) {
      if (line.startsWith('@@')) got.push([]);
      else got.at(-1).push(line);
    }
    assert.deepEqual(got, examples.map((e) => e.expected));
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});
