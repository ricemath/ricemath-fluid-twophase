// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const python = process.env.ASSISTANT_PYTHON || 'python3';
function run(args) {
  const result = spawnSync(python, args, { encoding: 'utf8', timeout: 15000 });
  assert.equal(result.status, 0, result.stderr || String(result.error));
  return result.stdout;
}

test('missing entries, wrong examples and unmatched questions fail', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmathfluidtwophase', '--self-test']), /assistant: good/);
});

test('all questions find their function and all examples reproduce their result', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmathfluidtwophase']), /assistant: good/);
});

test('the imported package resource equals the documented catalog', () => {
  run(['-c', `from importlib.resources import files
from pathlib import Path
assert files('pyrmathfluidtwophase').joinpath('assistant.json').read_bytes() == Path('docs/assistant/functions.json').read_bytes()
`]);
});
