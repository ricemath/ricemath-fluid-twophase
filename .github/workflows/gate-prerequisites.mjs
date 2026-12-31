import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, symlinkSync, rmSync, readdirSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, posix, resolve } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = gate.match(/^require_tools ([\s\S]*?)\n\n/m)[1].replaceAll('\\\n', ' ').trim().split(/\s+/);
const toolchainTargets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const targets = ['aarch64-unknown-linux-gnu', ...toolchainTargets];

test('Given the wheel prerequisite guard, when maturin is absent, then it fails and names the program', () => {
  const guard = gate.match(/^require_tool\(\) \{[\s\S]*?^\}/m);
  assert.ok(guard, 'the tool guard must be defined before the gate steps');
  assert.ok(gate.indexOf(guard[0]) < gate.indexOf('step "Python: pyo3'));
  for (const [tool, status] of [['maturin', 1], ['printf', 0]]) {
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${guard[0]}\nrequire_tool ${tool}\necho reached`], {
      env: { PATH: '' }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.status, status, result.stderr);
    if (status === 1) {
      assert.equal(result.stderr, 'MISSING TOOL: maturin\n');
      assert.equal(result.stdout, '');
    } else {
      assert.equal(result.stdout, 'reached\n');
      assert.equal(result.stderr, '');
    }
  }
});

test('Given the gate cross targets, when Rust selects the project toolchain, then every target is declared for installation', () => {
  const toolchain = readFileSync(new URL('../../rust-toolchain.toml', import.meta.url), 'utf8');
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, 'rust-toolchain.toml must install the gate cross targets');
  for (const target of toolchainTargets) {
    assert.ok(declared[1].includes(`"${target}"`), `${target} must be installed by the project toolchain`);
  }
});

function runGate({ missingTools = [], missingTool, missingTarget, rustupFails = false, module, component, missingPackage, localGnatcheck = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const packageName of ['@types/node', 'typescript-eslint']) {
      if (packageName !== missingPackage) mkdirSync(join(root, 'js-tools/node_modules', packageName), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'dirname') body = '/usr/bin/dirname "$@"';
      if (tool === 'cargo') body = 'case "$1 $2" in "fmt --version"|"clippy --version") exit 0;; esac; echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'python3') body = 'if [ "$1" = -c ]; then case "$2" in "import maturin"|"import build") exit 9;; esac; exit 0; fi; echo "prerequisites passed"; exit 73';
      if (tool === 'cargo' && component) body = `if [ "$1" = "${component}" ]; then exit 9; fi; exit 0`;
      if (tool === 'perl' && module) body = `case "$1" in -M${module}) exit 9;; esac; exit 0`;
      if (tool === 'python3' && ['pytest', 'setuptools', 'wheel', 'pip', 'venv', 'mpmath'].includes(module)) body = `if [ "$2" = "import ${module}" ]; then exit 9; fi; exit 0`;
      if (tool === 'Rscript' && ['testthat', 'codetools'].includes(module)) body = `if [ "$2" = "library(${module})" ]; then exit 9; fi; exit 0`;
      if (tool === 'gprls' && module === 'AUnit') body = 'exit 9';
      if (tool === 'php' && module === 'PHP ffi') body = 'exit 9';
      if (tool === 'rustup') body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      const toolBin = localGnatcheck && tool === 'gnatcheck' ? join(root, '.local/opt/gnatcheck/gate-bin') : bin;
      mkdirSync(toolBin, { recursive: true });
      writeFileSync(join(toolBin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(toolBin, tool), 0o755);
    }
    return spawnSync('/bin/bash', [resolve('tools/gate.sh')], {
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js-tools') },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failsBeforeBuild(result, message, checkCargo = true) {
  assert.equal(result.status, 1, result.stderr + result.stdout);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (checkCargo) assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
    failsBeforeBuild(runGate({ missingTool: tool }), tool);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it fails before cargo`, () => {
    failsBeforeBuild(runGate({ missingTarget: target }), target);
  });
}
test('Given failing rustup, when the gate runs, then it reports the failure', () => {
  failsBeforeBuild(runGate({ rustupFails: true }), 'rustup target list --installed');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'setuptools', 'wheel', 'pip', 'venv', 'mpmath', 'testthat', 'codetools', 'AUnit', 'PHP ffi']) {
  test(`Given missing ${module}, when the gate runs, then it reports the module`, () => {
    failsBeforeBuild(runGate({ module }), module);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${name}, when the gate runs, then it reports the component`, () => {
    failsBeforeBuild(runGate({ component }), name);
  });
}

for (const tool of ['eslint', 'prettier']) {
  test(`Given missing ${tool}, when the gate runs, then it reports the required tool`, () => {
    failsBeforeBuild(runGate({ missingTool: tool }), tool);
  });
}
for (const missingPackage of ['@types/node', 'typescript-eslint']) {
  test(`Given missing ${missingPackage}, when the gate runs, then it reports the package`, () => {
    failsBeforeBuild(runGate({ missingPackage }), missingPackage);
  });
}

function checkWorkflow(contents) {
  const root = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
  try {
    if (contents !== null) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/ci.yml'), contents);
    }
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    assert.ok(start >= 0, 'workflow pinning step exists');
    const end = gate.indexOf('\nstep ', start + 1);
    assert.ok(end > start, 'workflow pinning step has an end');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
for (const contents of [null, `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`]) {
  test(`Given ${contents === null ? 'no workflows' : 'a pinned action'}, when checked, then it passes`, () => {
    const result = checkWorkflow(contents);
    assert.equal(result.status, 0, result.stderr);
  });
}
for (const action of [
  'actions/checkout@v4',
  `actions/checkout@${'a'.repeat(39)} # v4`,
  `actions/checkout@${'g'.repeat(40)} # v4`,
  `actions/checkout@${'a'.repeat(40)}`,
]) {
  test(`Given invalid action ${action}, when checked, then it fails`, () => {
    const result = checkWorkflow(`steps:\n  - uses: ${action}\n`);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /gate: ERROR:/);
  });
}
test('Given the gate source, when inspected, then no SKIPPED lines remain', () => {
  assert.doesNotMatch(gate, /(?:if|elif) (?:! )?have(?:_go|_xll)?\b|have(?:_go|_xll)?\(\)|CGO_ENABLED=0 go test/);
  const scripts = ['tools/gate.sh', 'tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh',
    ...readdirSync('tools/gate.d').filter((name) => name.endsWith('.sh')).map((name) => `tools/gate.d/${name}`)];
  for (const script of scripts) assert.doesNotMatch(readFileSync(script, 'utf8'), /SKIPPED/, script);
});

test('Given a PATH without gprbuild, when the Ada gate steps run, then the gate fails and names gprbuild', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-ada-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'ada'));
    symlinkSync('/usr/bin/find', join(bin, 'find'));
    const start = gate.indexOf('export RICEMATH_ADA_OBJ=');
    const end = gate.indexOf('\nstep "WebAssembly:', start);
    assert.ok(start >= 0 && end > start, 'Ada gate block exists');
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${gate.slice(start, end)}\necho "GATE GREEN"`], {
      cwd: root, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.notEqual(result.status, 0, result.stdout);
    assert.match(result.stderr, /MISSING TOOL: gprbuild/, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN|SKIPPED: gprbuild|SKIPPED: AUnit/);
    assert.deepEqual(readdirSync(join(root, 'ada')), []);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

function checkReleaseFiles(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(root, 'CITATION.cff'), citation);
    writeFileSync(join(root, '.zenodo.json'), zenodo);
    const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    assert.ok(start >= 0, 'release files step exists');
    const end = gate.indexOf('\nstep ', start + 1);
    assert.ok(end > start, 'release files step has an end');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the real release files, when the release gate step runs, then it passes with empty owner fields', () => {
  const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
  const zenodo = readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');
  const result = checkReleaseFiles(citation, zenodo);
  assert.equal(result.status, 0, result.stderr);
  const emptyFields = `${citation}\ndoi: ""\ndate-released: ""\n  orcid: ""\n`;
  const emptyResult = checkReleaseFiles(emptyFields, zenodo);
  assert.equal(emptyResult.status, 0, emptyResult.stderr);
});

test('Given invalid release metadata, when the release gate step runs, then it rejects each violation', () => {
  const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
  const zenodo = readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');
  for (const field of ['doi', 'date-released', 'orcid']) {
    const result = checkReleaseFiles(`${citation}\n${field}: "filled"\n`, zenodo);
    assert.equal(result.status, 1, `CITATION.cff ${field}: ${result.stderr}`);
  }
  const nested = checkReleaseFiles(citation.replace('    given-names:', '    orcid: "filled"\n    given-names:'), zenodo);
  assert.equal(nested.status, 1, nested.stderr);
  for (const field of ['doi', 'publication_date', 'title', 'license']) {
    const data = JSON.parse(zenodo);
    data[field] = 'filled';
    const result = checkReleaseFiles(citation, JSON.stringify(data));
    assert.equal(result.status, 1, `.zenodo.json ${field}: ${result.stderr}`);
  }
  const data = JSON.parse(zenodo);
  data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
  assert.equal(checkReleaseFiles(citation, JSON.stringify(data)).status, 1);
  assert.equal(checkReleaseFiles(citation, '{broken JSON').status, 1);
  for (const field of ['cff-version', 'title', 'license']) {
    const changed = citation.replace(new RegExp(`^${field}:.*$`, 'm'), `${field}: wrong`);
    assert.equal(checkReleaseFiles(changed, zenodo).status, 1, field);
  }
});

const packageStepName = 'step "crates.io package: file list and size"';

function packageStep() {
  const start = gate.indexOf(packageStepName);
  assert.ok(start >= 0, 'crates.io package step exists');
  const end = gate.indexOf('\nstep ', start + 1);
  assert.ok(end > start, 'crates.io package step has an end');
  return gate.slice(start, end);
}

function checkPackageList(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    mkdirSync(join(root, 'bin'));
    writeFileSync(join(root, 'list.txt'), list.join('\n') + '\n');
    writeFileSync(join(root, 'bin', 'cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`);
    chmodSync(join(root, 'bin', 'cargo'), 0o755);
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${packageStep()}`], {
      cwd: root, encoding: 'utf8', timeout: 10000,
      env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function repositoryPackageList() {
  const repo = resolve(new URL('../..', import.meta.url).pathname);
  const list = ['Cargo.toml', 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json', 'README.md',
    'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md', 'CITATION.cff'];
  for (const dir of ['src', 'tests', 'examples']) {
    for (const name of readdirSync(join(repo, dir), { recursive: true })) {
      if (statSync(join(repo, dir, name)).isFile()) list.push(`${dir}/${name}`);
    }
  }
  const extra = packageStep().match(/EXTRA = \(([^)]*)\)/);
  assert.ok(extra, 'EXTRA tuple exists');
  list.push(...[...extra[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]));
  const cargo = readFileSync(join(repo, 'Cargo.toml'), 'utf8');
  for (const path of list.filter((p) => p.startsWith('docs/'))) {
    assert.ok(cargo.includes(`"/${path}"`), `Cargo.toml include lists ${path}`);
  }
  return list;
}

test('Given the repository package list, when the crates.io package step runs, then it passes and prints the count and size', () => {
  const result = checkPackageList(repositoryPackageList());
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given a bad package list or a failing cargo, when the crates.io package step runs, then it fails with a clear message', () => {
  const list = repositoryPackageList();
  const extra = checkPackageList([...list, 'tools/gate.sh']);
  assert.equal(extra.status, 1, extra.stderr);
  assert.match(extra.stderr, /path not allowed in the package: tools\/gate\.sh/);
  const missing = checkPackageList(list.filter((p) => p !== 'LICENSE-MIT'));
  assert.equal(missing.status, 1, missing.stderr);
  assert.match(missing.stderr, /required path missing from the package: LICENSE-MIT/);
  const failing = checkPackageList(list, 1);
  assert.equal(failing.status, 1, failing.stderr);
  assert.match(failing.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.equal((workflow.match(/^on:/gm) || []).length, 1);
  assert.doesNotMatch(workflow, /secrets\./);
  const jobs = workflow.split(/^  (?=[\w-]+:\n)/m).slice(1);
  const publish = jobs.find((job) => job.startsWith('publish-crate:\n'));
  const check = jobs.find((job) => job.startsWith('check:\n'));
  assert.ok(check && publish, 'jobs check and publish-crate exist');
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /id: auth\n/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v[\d.]+/);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => /^run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1, 'exactly one cargo publish step exists');
  assert.match(publishSteps[0], /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishSteps[0], /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  const uses = workflow.match(/uses: .*/g);
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /^uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # (v[\d.]+|stable)$/, line);
}

test('Given the release workflow, when inspected, then it publishes only from a v tag with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(readFileSync(new URL('release.yml', import.meta.url), 'utf8'));
});

test('Given a stored token secret in the release workflow, when it is checked, then it fails', () => {
  const workflow = readFileSync(new URL('release.yml', import.meta.url), 'utf8');
  const tokenEnv = '          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n';
  assert.ok(workflow.includes(tokenEnv), 'publish step token exists before mutation');
  const stored = workflow.replace(tokenEnv, '          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  assert.throws(() => checkReleaseWorkflow(stored), { code: 'ERR_ASSERTION' });
});

test('Given the check job running the full gate, when the release workflow is checked, then it fails', () => {
  const workflow = readFileSync(new URL('release.yml', import.meta.url), 'utf8');
  const changed = workflow.replace('      - run: cargo package --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n');
  assert.notEqual(changed, workflow, 'check job mutated');
  assert.throws(() => checkReleaseWorkflow(changed), { code: 'ERR_ASSERTION' });
});

test('Given the publish job without id-token write, when the release workflow is checked, then it fails', () => {
  const workflow = readFileSync(new URL('release.yml', import.meta.url), 'utf8');
  const changed = workflow.replace('      id-token: write\n', '');
  assert.notEqual(changed, workflow, 'id-token line mutated');
  assert.throws(() => checkReleaseWorkflow(changed), { code: 'ERR_ASSERTION' });
});

const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c';

test('Given the CI workflow, when inspected, then it runs the gate in the shared image on pushes and pull requests', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n/m);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const position = workflow.indexOf(`run: ${command}`);
    assert.ok(position > previous, `${command} runs in order`);
    previous = position;
  }
  assert.equal(checkWorkflow(workflow).status, 0);
  assert.equal((workflow.match(/uses:/g) ?? []).length, 1);
  for (const absent of ['rustup', 'setup-node', 'setup-go', 'dtolnay', 'apt-get', 'RUSTUP_TOOLCHAIN']) {
    assert.doesNotMatch(workflow, new RegExp(absent), `${absent} must not be installed in the gate job`);
  }
});

test('Given the gate job, when inspected, then it uses the shared gate image by its sha256 digest', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^    container:\n      image: ([^\s]+)$/m);
  assert.ok(workflow.includes(`image: ${gateImage}\n`), 'digest must match the shared gate image exactly');
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.doesNotMatch(workflow, /image: [^\n]*:latest\b/);
});

test('Given the gate checkout, when inspected, then it fetches full history with fetch-depth 0', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
  const changed = workflow.replace('          fetch-depth: 0\n', '');
  assert.notEqual(changed, workflow, 'fetch-depth mutated');
  assert.equal(checkWorkflow(changed).status, 0);
  assert.doesNotMatch(changed, /fetch-depth: 0/);
});

test('Given the gate job, when inspected, then it marks the workspace as a safe git directory', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.ok(workflow.includes('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n'), 'safe.directory line exists');
  const changed = workflow.replace('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n', '');
  assert.notEqual(changed, workflow, 'safe.directory line mutated');
  assert.ok(!changed.includes('safe.directory'), 'safe.directory line removed');
});

test('Given the runner setup, when read, then it installs no tool and no language package', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  for (const installer of [/\bapt(-get)?\b/, /\brustup\b/, /\bnpm (install|i)\b/, /\bgo install\b/, /\bpip\b/, /\bsudo\b/, /\bdotnet\b/, /\bbrew\b/, /\bsnap\b/, /\bcurl\b/, /\bwget\b/, /\bpython3 -m\b/]) {
    assert.doesNotMatch(setup, installer, `setup must not install with ${installer}`);
  }
});

test('Given the runner setup, when executed with a mocked cargo, then it runs only the Cargo.lock fetches', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(bin, 'cargo'), '#!/bin/bash\nprintf \'cargo\'\nprintf \' %s\' "$@"\nprintf \'\\n\'\n');
    chmodSync(join(bin, 'cargo'), 0o755);
    const locks = spawnSync('git', ['ls-files', '*Cargo.lock'], { cwd: resolve('.'), encoding: 'utf8' }).stdout.trim().split('\n').filter(Boolean);
    assert.ok(locks.length > 0, 'the repository tracks at least one Cargo.lock');
    const result = spawnSync('/bin/bash', [resolve('.github/workflows/gate-setup.sh')], {
      env: { HOME: root, PATH: `${bin}:/usr/bin:/bin` }, encoding: 'utf8', timeout: 20000,
    });
    assert.equal(result.status, 0, result.stderr);
    const commands = result.stdout.trim().split('\n');
    assert.deepEqual(commands, locks.map((lock) => `cargo fetch --locked --manifest-path ${posix.dirname(lock)}/Cargo.toml`));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

function mavenContract(text, cRelease) {
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /^  workflow_dispatch:$/m);
  const publish = text.slice(text.indexOf('\n  publish:'));
  assert.match(publish, /needs: \[package, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /if: steps.central.outputs.exists == 'false'/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(publish, /Version already on Maven Central; publishing skipped/);
  assert.match(publish, /ERROR: maven-central secret \$name is not set/);
  assert.match(publish, /cmp java\/pom.xml distribution\/pom.xml/);
  assert.match(publish, /-DtestedArtifactsDirectory="\$PWD\/distribution\/target"/);
  assert.doesNotMatch(text.slice(0, text.indexOf('\n  publish:')), /\bdeploy\b|secrets\./);
  for (const secret of ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD', 'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE']) {
    assert.ok(publish.includes(`secrets.${secret}`), `missing secret reference ${secret}`);
  }
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*(?:- )?uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # \S/);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  const matrix = (source) => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  // The jar and package builds use the baseline C archives only, without Windows on ARM64.
  const baseline = [...cRelease.matchAll(/- target: (\S+)\n\s+os: (\S+)\n[^\n]*\n[^\n]*\n\s+level: baseline\n/g)]
    .map((match) => match.slice(1)).filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(matrix(text), baseline, 'native matrix must match the C release runners and targets');
  const replay = text.match(/os: \[([^\]]+)\]/);
  assert.ok(replay, 'replay runner matrix exists');
  assert.deepEqual(replay[1].split(', '), baseline.map(([, os]) => os));
  assert.match(text, /bash java\/check-jar.sh "distribution\/target\/ricemath-fluid-twophase-\$\{version\}.jar"/);
}

test('Given maven.yml, when checked, then only v tags publish a tested jar and all actions are pinned', () => {
  mavenContract(readFileSync(new URL('maven.yml', import.meta.url), 'utf8'),
    readFileSync(new URL('c-release.yml', import.meta.url), 'utf8'));
});

function nugetContract(text, cRelease) {
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /^  workflow_dispatch:$/m);
  assert.doesNotMatch(text, /\n  publish:/, 'no publish job');
  assert.doesNotMatch(text, /secrets\.|NUGET_API_KEY|nuget push|environment:/, 'no secret, no push');
  assert.match(text, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(text, /(?:write|admin)\b/, 'no permission above contents: read');
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*(?:- )?uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # \S/);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  const matrix = (source) => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  // The package carries the baseline C archives only, without Windows on ARM64.
  const baseline = [...cRelease.matchAll(/- target: (\S+)\n\s+os: (\S+)\n[^\n]*\n[^\n]*\n\s+level: baseline\n/g)]
    .map((match) => match.slice(1)).filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(matrix(text), baseline, 'native matrix must match the C release runners and targets');
  const replay = text.match(/os: \[([^\]]+)\]/);
  assert.ok(replay, 'replay runner matrix exists');
  assert.deepEqual(replay[1].split(', '), baseline.map(([, os]) => os));
  assert.match(text, /bash csharp\/pack.sh target\/csharp\/native/);
  assert.match(text, /name: nuget-package\n/);
}

test('Given nuget.yml, when checked, then it builds and tests the package with no publish and all actions are pinned', () => {
  nugetContract(readFileSync(new URL('nuget.yml', import.meta.url), 'utf8'),
    readFileSync(new URL('c-release.yml', import.meta.url), 'utf8'));
});

test('Given unsafe NuGet workflow edits, when checked, then the contract rejects each edit', () => {
  const workflow = readFileSync(new URL('nuget.yml', import.meta.url), 'utf8');
  const cRelease = readFileSync(new URL('c-release.yml', import.meta.url), 'utf8');
  for (const [before, after] of [
    ["tags: ['v*']", "tags: ['*']"],
    ['contents: read', 'contents: write'],
    ['  build:', '  publish:\n    runs-on: x\n  build:'],
    ['CARGO_TERM_COLOR: never', 'NUGET_API_KEY: ${{ secrets.K }}'],
    ['name: nuget-package', 'name: other'],
    ['bash csharp/pack.sh target', 'echo target'],
    ['actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@main'],
    ['actions/checkout@', 'ricemath/checkout@'],
    ['os: macos-15-intel', 'os: ubuntu-24.04'],
  ]) {
    assert.notEqual(workflow.replaceAll(before, after), workflow, `mutation applies: ${before}`);
    assert.throws(() => nugetContract(workflow.replaceAll(before, after), cRelease), undefined, before);
  }
});

test('Given unsafe Maven workflow edits, when checked, then the contract rejects each edit', () => {
  const workflow = readFileSync(new URL('maven.yml', import.meta.url), 'utf8');
  const cRelease = readFileSync(new URL('c-release.yml', import.meta.url), 'utf8');
  for (const [before, after] of [
    ["tags: ['v*']", "tags: ['*']"],
    ["github.event_name == 'push' && ", ''],
    ['environment: maven-central', 'environment: other'],
    ["if: steps.central.outputs.exists == 'false'", "if: always()"],
    ['needs: [package, replay]', 'needs: [package]'],
    ['actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@main'],
    ['actions/checkout@', 'ricemath/checkout@'],
    ['os: macos-15-intel', 'os: ubuntu-24.04'],
    ['ERROR: maven-central secret $name is not set', 'missing'],
  ]) {
    assert.notEqual(workflow.replaceAll(before, after), workflow, `mutation applies: ${before}`);
    assert.throws(() => mavenContract(workflow.replaceAll(before, after), cRelease), undefined, before);
  }
});

test('Given invalid Maven metadata, when the offline gate reads it, then each violation is rejected', () => {
  const pom = readFileSync(new URL('../../java/pom.xml', import.meta.url), 'utf8');
  const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  const start = gate.indexOf('step "Java Maven metadata and workflow contract"');
  const end = gate.indexOf('\nstep ', start + 1);
  assert.ok(start >= 0 && end > start);
  const root = mkdtempSync(join(tmpdir(), 'gate-maven-'));
  try {
    mkdirSync(join(root, 'java'));
    writeFileSync(join(root, 'Cargo.toml'), cargo);
    const variants = [
      pom,
      pom.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>'),
      pom.replace('<name>RiceMath Fluid Twophase</name>', ''),
      pom.replace('<name>MIT</name>', '<name>Other</name>'),
      pom.replace('<goal>jar-no-fork</goal>', '<goal>other</goal>'),
      pom.replace('</project>', '<dependencies><dependency/></dependencies></project>'),
      pom.replace('</project>', ''),
    ];
    for (const [index, contents] of variants.entries()) {
      writeFileSync(join(root, 'java/pom.xml'), contents);
      const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
        cwd: root, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status === 0, index === 0, `variant ${index}: ${result.stderr}`);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('Given a JDK on PATH without JAVA_HOME, when the runner selects Java, then it exports the detected home', () => {
  const root = mkdtempSync(join(tmpdir(), 'runner-jdk-'));
  try {
    const env = { ...process.env, RUNNER_OS: 'Linux', RUNNER_ARCH: process.arch === 'arm64' ? 'ARM64' : 'X64',
      GITHUB_ENV: join(root, 'env'), GITHUB_PATH: join(root, 'path') };
    for (const name of Object.keys(env).filter((name) => name.startsWith('JAVA_HOME'))) delete env[name];
    const result = spawnSync('bash', [resolve('java/runner-jdk.sh')], { env, encoding: 'utf8', timeout: 5000 });
    assert.equal(result.status, 0, result.stderr + result.stdout);
    assert.match(readFileSync(join(root, 'env'), 'utf8'), /^JAVA_HOME=.+/);
    assert.match(readFileSync(join(root, 'path'), 'utf8'), /\/bin\n$/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});


test('Given several missing tools, when prerequisites run, then all are named before any build', () => {
  const result = runGate({ missingTools: ['cc', 'java', 'ruff'] });
  for (const tool of ['cc', 'java', 'ruff']) failsBeforeBuild(result, tool);
});

test('Given prerequisites without build or maturin Python modules, when preflight runs, then it reaches generation', () => {
  const result = runGate();
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stdout, /prerequisites passed/);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});

for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`Given no ${tool}, when the ${language} gate runs, then it fails without skipping`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-language-'));
    try {
      for (const name of ['dirname', 'readlink']) symlinkSync(`/usr/bin/${name}`, join(root, name));
      const result = spawnSync('/bin/bash', [resolve(language, 'gate.sh')], {
        env: { PATH: root }, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
      assert.doesNotMatch(result.stdout, /SKIPPED/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('Given a missing tool, target, module and component, when preflight runs, then it reports every failure', () => {
  const result = runGate({ missingTool: 'cc', missingTarget: targets[0], module: 'testthat', component: 'fmt', missingPackage: '@types/node' });
  for (const name of ['cc', targets[0], 'testthat', 'rustfmt', '@types/node']) failsBeforeBuild(result, name);
});

test('Given no ruff, when the lint checker runs, then it reports a missing tool', () => {
  const result = spawnSync('/usr/bin/python3', ['-I', '-c',
    'import pathlib, runpy; m = runpy.run_path("tools/lint/check_lints.py"); faults = m["rule5"](pathlib.Path.cwd(), run_ruff=True); assert "MISSING TOOL: ruff" in faults, faults',
  ], { env: { PATH: '' }, encoding: 'utf8', timeout: 5000 });
  assert.equal(result.status, 0, result.stderr);
});

for (const tool of ['basename', 'cmp', 'ls', 'rm']) {
  test(`Given missing ${tool}, when the gate checks shell prerequisites, then it fails before generation`, () => {
    assert.ok(tools.includes(tool), `${tool} is started by the gate or its source-package scripts`);
    failsBeforeBuild(runGate({ missingTool: tool }), tool);
  });
}


test('Given gnatcheck in its installation folder only, when preflight runs, then it reaches generation', () => {
  const result = runGate({ localGnatcheck: true });
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stdout, /prerequisites passed/);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});
