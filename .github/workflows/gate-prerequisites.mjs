import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

test('Given the gate cross targets, when Rust selects the project toolchain, then every target is declared for installation', () => {
  const toolchain = readFileSync(new URL('../../rust-toolchain.toml', import.meta.url), 'utf8');
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, 'rust-toolchain.toml must install the gate cross targets');
  for (const target of targets) {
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
test('Given the gate source, when inspected, then only repository-file skips remain', () => {
  assert.doesNotMatch(gate, /(?:if|elif) (?:! )?have(?:_go|_xll)?\b|have(?:_go|_xll)?\(\)|CGO_ENABLED=0 go test/);
  for (const line of gate.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/);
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

test('Given the CI workflow, when inspected, then it installs prerequisites and runs the gate on pushes and pull requests', () => {
  const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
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
      'build-essential', 'clang-tidy', 'cppcheck', 'gcc-mingw-w64-x86-64',
      'libffi-platypus-perl', 'liboctave-dev', 'libperl-critic-perl',
      'libtest2-suite-perl', 'octave', 'perltidy', 'wine', 'wine64',
    ]) {
      assert.ok(apt?.split(' ').includes(packageName), packageName);
    }
    assert.ok(commands.includes(`rustup target add ${targets.join(' ')}`));
    assert.ok(commands.includes('sudo npm install --global typescript@5.9.3'));
    assert.ok(commands.includes('python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44'));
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
    assert.equal(commands.length, 13, 'only installation and fetch commands run');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
