import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, symlinkSync, rmSync, readdirSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = 'aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cobc cppcheck dotnet fpm g++ gcc gfortran go gofumpt goimports golangci-lint jar java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const toolchainTargets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const targets = ['aarch64-unknown-linux-gnu', ...toolchainTargets];
const optionalAdaTools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'];

test('Given the gate cross targets, when Rust selects the project toolchain, then every target is declared for installation', () => {
  const toolchain = readFileSync(new URL('../../rust-toolchain.toml', import.meta.url), 'utf8');
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, 'rust-toolchain.toml must install the gate cross targets');
  for (const target of toolchainTargets) {
    assert.ok(declared[1].includes(`"${target}"`), `${target} must be installed by the project toolchain`);
  }
});

function runGate({ missingTool, missingTarget, rustupFails = false, module, component, missingPackage } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const packageName of ['@types/node', 'typescript-eslint']) {
      if (packageName !== missingPackage) mkdirSync(join(root, 'js-tools/node_modules', packageName), { recursive: true });
    }
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of [...tools, 'eslint', 'prettier']) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'cargo' && (missingPackage || ['eslint', 'prettier'].includes(missingTool))) body = 'case "$1 $2" in "fmt --version"|"clippy --version") exit 0;; esac; echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'cargo' && component) body = `if [ "$1" = "${component}" ]; then exit 9; fi; exit 0`;
      if (tool === 'perl' && module) body = `case "$1" in -M${module}) exit 9;; esac; exit 0`;
      if (tool === 'python3' && module === 'pytest') body = 'exit 9';
      if (tool === 'rustup') body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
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
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  if (checkCargo) assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
    failsBeforeBuild(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when the gate runs, then it fails before cargo`, () => {
    failsBeforeBuild(runGate({ missingTarget: target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate runs, then it reports the failure', () => {
  failsBeforeBuild(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`Given missing ${module}, when the gate runs, then it reports the module`, () => {
    const language = module === 'pytest' ? 'Python' : 'Perl';
    failsBeforeBuild(runGate({ module }), `required ${language} module ${module} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${name}, when the gate runs, then it reports the component`, () => {
    failsBeforeBuild(runGate({ component }), `required Rust component ${name} is not installed`);
  });
}

for (const tool of ['eslint', 'prettier']) {
  test(`Given missing ${tool}, when the gate runs, then it reports the required tool`, () => {
    failsBeforeBuild(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const missingPackage of ['@types/node', 'typescript-eslint']) {
  test(`Given missing ${missingPackage}, when the gate runs, then it reports the package`, () => {
    failsBeforeBuild(runGate({ missingPackage }), `required JavaScript package ${missingPackage} is not installed`);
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
test('Given the gate source, when inspected, then only repository-file and optional Ada tool skips remain', () => {
  assert.doesNotMatch(gate, /(?:if|elif) (?:! )?have(?:_go|_xll)?\b|have(?:_go|_xll)?\(\)|CGO_ENABLED=0 go test/);
  for (const line of gate.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    if (optionalAdaTools.some((tool) => line.trim() === `echo "SKIPPED: ${tool}"`)) continue;
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/);
  }
});

test('Given no Ada tools, when the Ada gate steps run, then each tool is skipped and the tree stays clean', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-ada-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'ada'));
    symlinkSync('/usr/bin/find', join(bin, 'find'));
    const start = gate.indexOf('export RICEMATH_ADA_OBJ=');
    const end = gate.indexOf('\nstep "WebAssembly:', start);
    assert.ok(start >= 0 && end > start, 'Ada gate block exists');
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\nfail() { echo "$*" >&2; exit 1; }\n${gate.slice(start, end)}\necho "GATE GREEN"`], {
      cwd: root, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split('\n'), [
      ...optionalAdaTools.map((tool) => `SKIPPED: ${tool}`), 'GATE GREEN',
    ]);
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

test('Given the CI workflow, when inspected, then it installs prerequisites and runs the gate on pushes and pull requests', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(workflow, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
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
  assert.equal((workflow.match(/uses:/g) ?? []).length, 3);
});

test('Given the runner setup, when executed with mocked installers, then it prepares every gate prerequisite without running the gate', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
      writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s' '${tool}'\nprintf ' %s' "$@"\nprintf '\\n'\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const result = spawnSync('/bin/bash', [resolve('.github/workflows/gate-setup.sh')], {
      env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    const commands = result.stdout.trim().split('\n');
    const apt = commands.find((line) => line.startsWith('sudo apt-get install -y '));
    assert.ok(commands.includes('sudo apt-get update'));
    for (const packageName of [
      'gcc-aarch64-linux-gnu', 'qemu-user', 'build-essential', 'clang-tidy', 'cppcheck', 'gcc-mingw-w64-x86-64',
      'libffi-platypus-perl', 'octave-dev', 'libperl-critic-perl',
      'libtest2-suite-perl', 'octave', 'perltidy', 'wine', 'wine64', 'gfortran', 'gnucobol3', 'openjdk-25-jdk-headless',
    ]) {
      assert.ok(apt?.split(' ').includes(packageName), packageName);
    }
    assert.ok(commands.includes(`rustup target add ${targets.join(' ')}`));
    assert.ok(commands.includes('sudo npm install --global typescript@5.9.3'));
    assert.ok(commands.includes('python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.9.4 setuptools==80.9.0 wheel==0.45.1 fpm==0.14.0'));
    const npm = commands.find((line) => line.startsWith(`npm install --prefix ${root}/.local/share/ricemath-js-tools `));
    for (const packageName of ['eslint', 'prettier', 'typescript-eslint', '@types/node']) {
      assert.ok(npm?.split(' ').some((arg) => arg.startsWith(`${packageName}@`)), packageName);
    }
    for (const tool of [
      'mvdan.cc/gofumpt@v0.8.0',
      'golang.org/x/tools/cmd/goimports@v0.31.0',
      'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
      'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
    ]) {
      assert.ok(commands.includes(`go install -p 2 ${tool}`), tool);
    }
    assert.ok(commands.includes('cargo fetch --locked'));
    for (const [, manifest] of gate.matchAll(/--manifest-path ([^\s]+)/g)) {
      assert.ok(commands.includes(`cargo fetch --locked --manifest-path ${manifest}`), manifest);
    }
    assert.equal(commands.length, 13,'only installation and fetch commands run');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('Given every tool that the gate requires, when the setup is read, then each tool is installed there or part of the runner image', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const image = new Set(['c++', 'cc', 'g++', 'gcc', 'cargo', 'rustup', 'go', 'node', 'python3', 'perl', 'prove', 'podchecker']);
  const provider = {
    'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'qemu-aarch64': 'qemu-user',
    'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', gofumpt: 'mvdan.cc/gofumpt', goimports: 'cmd/goimports',
    'golangci-lint': 'golangci-lint', staticcheck: 'cmd/staticcheck', mh_lint: 'miss_hit', mh_metric: 'miss_hit',
    mh_style: 'miss_hit', mkoctfile: 'octave-dev', octave: 'octave', perlcritic: 'libperl-critic-perl',
    perltidy: 'perltidy', ruff: 'ruff==', tsc: 'typescript@', wine: 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
    eslint: 'eslint@', prettier: 'prettier@', maturin: 'maturin==', gfortran: 'gfortran', cobc: 'gnucobol3', fpm: 'fpm==',
    dotnet: 'dotnet-sdk-10.0',
    jar: 'openjdk-25-jdk-headless', java: 'openjdk-25-jdk-headless', javac: 'openjdk-25-jdk-headless', javadoc: 'openjdk-25-jdk-headless',
  };
  const needed = new Set();
  for (const [, list] of gate.matchAll(/for tool in ([^;]+); do/g)) {
    for (const t of list.replace(/\\\n/g, ' ').split(/\s+/).filter(Boolean)) needed.add(t);
  }
  for (const [, t] of gate.matchAll(/require_tool (\w+)/g)) needed.add(t);
  for (const tool of needed) {
    if (image.has(tool)) continue;
    assert.ok(provider[tool], `no setup entry known for tool ${tool}`);
    assert.ok(setup.includes(provider[tool]), `setup does not install tool ${tool}`);
  }
  for (const module of ['setuptools', 'wheel']) {
    assert.ok(setup.includes(`${module}==`), `setup does not install module ${module}`);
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
    assert.match(line, /^\s*- uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # \S/);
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
  const publish = text.slice(text.indexOf('\n  publish:'));
  assert.match(publish, /needs: \[package, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: nuget\n/);
  assert.match(publish, /if: steps.nuget.outputs.exists == 'false'/);
  assert.match(publish, /Version already on NuGet; publishing skipped/);
  assert.match(publish, /ERROR: nuget secret NUGET_API_KEY is not set/);
  assert.doesNotMatch(text.slice(0, text.indexOf('\n  publish:')), /nuget push|secrets\./);
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /^\s*- uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # \S/);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  const matrix = (source) => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  // The jar and package builds use the baseline C archives only, without Windows on ARM64.
  const baseline = [...cRelease.matchAll(/- target: (\S+)\n\s+os: (\S+)\n[^\n]*\n[^\n]*\n\s+level: baseline\n/g)]
    .map((match) => match.slice(1)).filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual(matrix(text), baseline, 'native matrix must match the C release runners and targets');
  assert.match(text, /bash csharp\/replay_package.sh /);
}

test('Given nuget.yml, when checked, then only v tags publish a tested package and all actions are pinned', () => {
  nugetContract(readFileSync(new URL('nuget.yml', import.meta.url), 'utf8'),
    readFileSync(new URL('c-release.yml', import.meta.url), 'utf8'));
});

test('Given unsafe NuGet workflow edits, when checked, then the contract rejects each edit', () => {
  const workflow = readFileSync(new URL('nuget.yml', import.meta.url), 'utf8');
  const cRelease = readFileSync(new URL('c-release.yml', import.meta.url), 'utf8');
  for (const [before, after] of [
    ["tags: ['v*']", "tags: ['*']"],
    ["github.event_name == 'push' && ", ''],
    ['environment: nuget\n', 'environment: other\n'],
    ["if: steps.nuget.outputs.exists == 'false'", 'if: always()'],
    ['actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@main'],
    ['actions/checkout@', 'ricemath/checkout@'],
    ['os: macos-15-intel', 'os: ubuntu-24.04'],
    ['ERROR: nuget secret NUGET_API_KEY is not set', 'missing'],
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
