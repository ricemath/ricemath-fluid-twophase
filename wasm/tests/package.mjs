// The npm package: wasm/build-npm.sh output, `npm pack`, install of the tarball, load() with no
// argument and load(bytes) against the recorded fixture results. Run: node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const run = (file, args, cwd) => execFileSync(file, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });

/** First f64 row with status 0 of the recorded fixture results (made by the wasm example, never typed). */
async function fixtureRow() {
  const path = process.env.RICEMATH_FLUID_TWOPHASE_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(path)
    ? await readFile(path, 'utf8')
    : run('cargo', ['run', '--quiet', '-p', 'ricemath-fluid-twophase-wasm', '--example', 'fixture_results'], root);
  for (const line of text.split('\n')) {
    const [tag, type, id, , input, expected, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && !expected.includes(' ')) return { id: Number(id), input, expected };
  }
  throw new Error('no f64 row with status 0 in the fixture results');
}

const OLD_REPOSITORY_NAME = 'ricemath-fluid-twophase-rust';

/** The root Cargo.toml fields that the package metadata must match. */
async function rootCargo() {
  const text = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const [, repository] = text.match(/^repository = "([^"]+)"/m) ?? [];
  const [, version] = text.match(/^version = "([^"]+)"/m) ?? [];
  return { repository, version };
}

/** Returns one message per wrong field, each naming the field. Empty when the metadata is right. */
function metadataProblems(pkg, cargo) {
  const problems = [];
  const repo = cargo.repository ?? '';
  if (pkg.repository?.url !== 'git+' + repo + '.git') problems.push(`repository.url must be "git+" + Cargo.toml repository + ".git"`);
  if (pkg.repository?.directory !== 'wasm/js') problems.push('repository.directory must be "wasm/js"');
  if (!String(pkg.homepage ?? '').startsWith(repo)) problems.push('homepage must start with the Cargo.toml repository');
  if (!String(pkg.bugs?.url ?? '').startsWith(repo)) problems.push('bugs.url must start with the Cargo.toml repository');
  if (!Array.isArray(pkg.keywords) || pkg.keywords.length === 0) problems.push('keywords must be a non-empty list');
  if (pkg.version !== cargo.version) problems.push('version must equal the Cargo.toml version');
  return problems;
}

test('package.json repository.url is git+ repository.git with directory wasm/js', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await rootCargo();
  assert.equal(pkg.repository.url, 'git+' + cargo.repository + '.git', 'repository.url');
  assert.equal(pkg.repository.directory, 'wasm/js', 'repository.directory');
});

test('a repository.url that names the old repository name fails the metadata check', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await rootCargo();
  pkg.repository.url = 'git+https://github.com/ricemath/' + OLD_REPOSITORY_NAME + '.git';
  const problems = metadataProblems(pkg, cargo);
  assert.ok(problems.some((p) => p.startsWith('repository.url')), `repository.url not reported: ${problems}`);
});

test('homepage, bugs.url, keywords and version are present and version equals Cargo.toml', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await rootCargo();
  assert.deepEqual(metadataProblems(pkg, cargo), []);
  assert.equal(pkg.version, cargo.version, 'version equals the root Cargo.toml version');
});

test('the root Cargo.toml repository is the renamed repository', async () => {
  const cargo = await rootCargo();
  assert.equal(cargo.repository, 'https://github.com/ricemath/ricemath-fluid-twophase');
});

// Runs inside the install folder: imports the package by its name, as a user does.
const CHILD = `
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { load } from '@ricemath/fluid-twophase';
const [id, input] = JSON.parse(process.argv[2]);
const view = new DataView(new ArrayBuffer(8));
const number = (hex) => { view.setBigUint64(0, BigInt('0x' + hex), true); return view.getFloat64(0, true); };
const bits = (value) => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const args = input.split(' ').map(number);
const packaged = await load();
const wasmPath = createRequire(import.meta.url).resolve('@ricemath/fluid-twophase').replace(/\\.js$/, '.wasm');
const fromBytes = await load(await readFile(wasmPath));
const one = (m) => bits(m.f64.call(m.functionNames[id], args));
console.log(JSON.stringify({ noArgument: one(packaged), bytes: one(fromBytes), version: packaged.version }));
`;

test('npm pack tarball installs, and load() with no argument and load(bytes) give the recorded result', async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  for (const file of pkg.files) assert.ok(existsSync(join(pkgDir, file)), `build-npm.sh output or source missing: ${file}`);

  const work = await mkdtemp(join(tmpdir(), 'fluid-twophase-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
    const listed = packed.files.map((f) => f.path).sort();
    assert.ok(listed.includes('fluid-twophase.wasm'), 'tarball lists the .wasm file');
    const allowed = new Set([...pkg.files, 'package.json']);
    assert.deepEqual(listed.filter((f) => !allowed.has(f)), [], 'no file outside the "files" list');
    assert.deepEqual(listed, [...allowed].sort(), 'every "files" entry is in the tarball');

    const app = join(work, 'app');
    await mkdir(app);
    await writeFile(join(app, 'package.json'), JSON.stringify({ name: 'app', private: true, type: 'module' }));
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
    await writeFile(join(app, 'check.mjs'), CHILD);

    const installed = join(app, 'node_modules', '@ricemath', 'fluid-twophase');
    for (const file of listed) {
      const text = await readFile(join(installed, file), 'utf8').catch(() => '');
      assert.ok(!text.includes(OLD_REPOSITORY_NAME), `installed file names the old repository: ${file}`);
    }
    assert.deepEqual(metadataProblems(pkg, await rootCargo()), [], 'package.json metadata');

    const row = await fixtureRow();
    const out = JSON.parse(run(process.execPath, ['check.mjs', JSON.stringify([row.id, row.input])], app));
    assert.equal(out.noArgument, row.expected, 'load() with no argument');
    assert.equal(out.bytes, row.expected, 'load(bytes)');
    assert.equal(out.version, pkg.version, 'module version equals the package version');
  } finally {
    await rm(work, { recursive: true, force: true });
  }
});
