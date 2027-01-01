<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\FluidTwophase\ErrorKind;
use RiceMath\FluidTwophase\FluidTwophase;
use RiceMath\FluidTwophase\FluidTwophaseException;
use RiceMath\FluidTwophase\Phases;

// The order of the functions in the result stream is the table of the Java test.
$javaTable = file_get_contents(
    repoRoot() . '/java/src/test/java/com/ricemath/fluidtwophase/ReplayTable.java'
);
preg_match_all('/"(\w+):([dp]+)"/', $javaTable, $m, PREG_SET_ORDER);
check(count($m) > 0, 'the Java replay table has entries');
$entries = array_map(static fn (array $e): array => [$e[1], $e[2]], $m);

function realBits(string $hex): string
{
    return pack('H*', str_pad($hex, 16, '0', STR_PAD_LEFT));
}

/** Return null when the row agrees, else the difference. */
function compare(array $c, array $entries): ?string
{
    $single = $c[1] === 'f32';
    [$method, $kinds] = $entries[(int) $c[2]];
    $input = $c[4] === '' ? [] : explode(' ', $c[4]);
    $next = 0;
    $args = [];
    foreach (str_split($kinds) as $kind) {
        if ($kind === 'd') {
            $args[] = unpack('E', realBits($input[$next++]))[1];
        } else {
            $p = [];
            for ($i = 0; $i < 4; $i++) {
                $p[] = unpack('E', realBits($input[$next++]))[1];
            }
            $args[] = new Phases(...$p);
        }
    }
    if ($next !== count($input)) {
        return 'extra arguments';
    }
    $status = (int) $c[6];
    $field = $c[7] === '-' ? '' : $c[7];
    try {
        $result = FluidTwophase::{$single ? $method . 'F32' : $method}(...$args);
    } catch (FluidTwophaseException $e) {
        if ($status === 0) {
            return 'unexpected error ' . $e->getMessage();
        }
        if ($e->kind !== ErrorKind::fromStatus($status) || $e->inputPosition !== ($status >> 8) - 1
            || $e->field !== $field) {
            return "want status $status field $field, got {$e->kind->name} {$e->inputPosition} {$e->field}";
        }
        return null;
    }
    if ($status !== 0) {
        return 'want an error, got a result';
    }
    if ($c[5] === '-') {
        return null;
    }
    $expected = unpack('E', realBits($c[5]))[1];
    $format = $single ? 'G' : 'E';
    return pack($format, $result) === pack($format, $expected) ? null : "result bits differ: $result vs $expected";
}

$path = getenv('RICEMATH_FLUID_TWOPHASE_RESULTS');
check($path !== false && $path !== '', 'RICEMATH_FLUID_TWOPHASE_RESULTS names the results file');
if ($path === false || $path === '') {
    finish('replay');
}
$rows = 0;
$differences = 0;
$end = -1;
$seen = [[], []];
foreach (file($path, FILE_IGNORE_NEW_LINES) as $line) {
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
        continue;
    }
    $c = explode("\t", $line);
    check(count($c) === 8 && $c[0] === 'R', "a result line has eight columns: $line");
    $rows++;
    $seen[$c[1] === 'f32' ? 1 : 0][(int) $c[2]] = true;
    $problem = compare($c, $entries);
    if ($problem !== null) {
        $differences++;
        if ($differences <= 10) {
            fwrite(STDERR, "{$c[3]} {$c[1]} {$entries[(int) $c[2]][0]}: $problem\n");
        }
    }
}
check($rows > 0, 'the stream has result lines');
check($rows === $end, "the row count $rows equals END $end");
check($differences === 0, "$differences rows differ from the native results");
foreach ([0, 1] as $p) {
    foreach ($entries as $id => [$method]) {
        check(isset($seen[$p][$id]), "precision $p covers $method");
    }
}
// A function with no replay data is named here with the reason. It is not a failure.
$replayed = [];
foreach ($entries as [$method]) {
    $replayed[$method] = true;
    $replayed[$method . 'F32'] = true;
}
$names = array_unique(headerFunctions());
foreach ($names as $name) {
    if (deferredNumberForm($name, $names)) {
        continue;
    }
    [$base, $form] = classify($name);
    $method = camel($base);
    if (!isset($replayed[$method . $form]) && in_array($form, ['', 'F32'], true)) {
        echo "NO-REPLAY: $method$form: the result stream has no rows for this function\n";
    } elseif (in_array($form, ['Measured', 'MeasuredF32', 'Propagate', 'PropagateF32'], true)) {
        echo "NO-REPLAY: $method$form: the stream has only plain calls; errors.php compares it with the plain call\n";
    }
}
echo "replayed $rows rows\n";
finish('replay');
