import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));

for (const [project, properties] of [
  ['csharp/src/RiceMath.FluidTwophase.csproj', []],
  ['csharp/tests/RiceMath.FluidTwophase.Tests.csproj', []],
  ['csharp/tests/RiceMath.FluidTwophase.Tests.csproj', ['-p:UsePackage=true']],
]) {
  test(`Given ${project} ${properties.join(' ')}, when MSBuild evaluates it, then shared compilation is disabled`, () => {
    // Given either reference mode, when MSBuild evaluates it, then compilation stays local.
    const result = spawnSync('dotnet', [
      'msbuild', project, ...properties, '-nologo', '-getProperty:UseSharedCompilation',
    ], { cwd: root, encoding: 'utf8', timeout: 15_000 });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.trim(), 'false',
      'A shared compiler can retain a sandbox that cannot write this checkout.');
  });
}
