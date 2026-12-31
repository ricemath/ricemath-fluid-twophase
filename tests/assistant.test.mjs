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
import os
import sys
import pyrmathfluidtwophase as package
if os.environ.get('ASSISTANT_PYTHON'):
    assert package.BACKEND == 'pyo3'
    assert Path(package.__file__).is_relative_to(Path(sys.prefix))
assert files('pyrmathfluidtwophase').joinpath('assistant.json').read_bytes() == Path('docs/assistant/functions.json').read_bytes()
`]);
});

test('public discovery includes compiled functions and folds available forms', () => {
  run(['-c', `import math
import runpy
from types import ModuleType
check = runpy.run_path('tools/check_assistant.py')
package = ModuleType('sample')
package.sine = math.sin
package.sine_f32 = math.sin
package.sine_u = math.sin
package.sine_propagate = math.sin
package.sine_exact = math.sin
package._private = math.cos
assert list(check['public'](package)) == ['sine']
assert check['same']({'value': [1.0]}, {'value': [1.0 + 1e-14]})
assert not check['same']({'value': [1.0]}, {'value': [1.1]})
assert not check['same']([1.0], [])
`]);
});
