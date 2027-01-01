<?php

declare(strict_types=1);

// Helpers for the plain test programs. Each test requires this file.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});

require __DIR__ . '/../src/autoload.php';

$GLOBALS['failures'] = 0;

function check(bool $condition, string $message): void
{
    if (!$condition) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: $message\n");
    }
}

function finish(string $name): never
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, "$name: {$GLOBALS['failures']} failures\n");
        exit(1);
    }
    echo "$name: ok\n";
    exit(0);
}

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** @return list<array{string, string}> the C function names of both headers, with the file */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_fluidtwophase.h', 'ricemath_fluid_twophase_uncertain.h'] as $file) {
        $text = file_get_contents(repoRoot() . '/capi/include/' . $file);
        preg_match_all('/^(?:int32_t|const char \*)\s*(rm_\w+)\(/m', $text, $m);
        foreach ($m[1] as $name) {
            $names[] = $name;
        }
    }
    return $names;
}

/** A deferred number form must have its plain C function and a documented reason. */
function deferredNumberForm(string $name, array $names): bool
{
    $base = preg_replace('/_(ratio|i64)$/', '', $name);
    if ($base === $name || !in_array($base, $names, true)) {
        return false;
    }
    $entry = $name . "\tthe forms of this language come with its own task";
    check(in_array($entry, file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES), true),
        "deferred number form $name has its reason in not-in-this-package.tsv");
    return true;
}

/** Return [base, form] of a C name, as tools/gen_php.py does. */
function classify(string $name): array
{
    $bare = preg_replace('/^rm_fluid_?twophase_/', '', $name);
    foreach (['_propagate_f32' => 'PropagateF32', '_propagate' => 'Propagate',
        '_f32_u' => 'MeasuredF32', '_u' => 'Measured', '_f32' => 'F32'] as $suffix => $form) {
        if (str_ends_with($bare, $suffix)) {
            return [substr($bare, 0, -strlen($suffix)), $form];
        }
    }
    return [$bare, ''];
}

function camel(string $snake): string
{
    $parts = explode('_', $snake);
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** Run PHP code in a child process. Return [exit code, output]. A null env value unsets it. */
function runPhp(array $args, array $env): array
{
    $vars = getenv();
    foreach ($env as $key => $value) {
        if ($value === null) {
            unset($vars[$key]);
        } else {
            $vars[$key] = $value;
        }
    }
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=E_ALL', ...$args];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $vars);
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [proc_close($process), $out];
}

function libraryPath(): string
{
    $path = getenv('RICEMATH_FLUID_TWOPHASE_LIB');
    return $path === false ? '' : $path;
}
