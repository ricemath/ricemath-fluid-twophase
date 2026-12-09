// The npm page wasm/js/README.md: the Node example runs on the built package and prints the output of
// its comments; section order; absolute https links; no old repository name.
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
  '# @ricemath/fluid-twophase', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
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
      if (!target.startsWith('https://')) bad.push(`line ${i + 1}: ${target}`);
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

/** Text of the first js code block after the heading. */
function firstBlock(text, heading) {
  const after = text.slice(text.indexOf(`\n${heading}\n`));
  const [, code] = after.match(/```js\n([\s\S]*?)```/) ?? [];
  assert.ok(code, `no js block under ${heading}`);
  return code;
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

test('the Node example runs on the built package and prints the output of its comments', async () => {
  const code = firstBlock(readme, '## Example (Node)');
  const expected = expectedOutput(code);
  assert.ok(expected.length >= 3, 'the example has expected output comments');
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const work = await mkdtemp(join(tmpdir(), 'fluid-twophase-readme-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
    const app = join(work, 'app');
    await mkdir(app);
    await writeFile(join(app, 'package.json'), JSON.stringify({ name: 'app', private: true, type: 'module' }));
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
    await writeFile(join(app, 'example.mjs'), code);
    const out = run(process.execPath, ['example.mjs'], app).trimEnd().split('\n');
    assert.deepEqual(out, expected);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});
