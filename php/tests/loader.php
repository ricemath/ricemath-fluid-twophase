<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\FluidTwophase\Native;

$lib = libraryPath();
check($lib !== '' && is_file($lib), 'RICEMATH_FLUID_TWOPHASE_LIB names the built library');
$code = 'require ' . var_export(__DIR__ . '/../src/autoload.php', true) . ';'
    . 'try { echo RiceMath\FluidTwophase\Native::version(), "\n"; }'
    . 'catch (RiceMath\FluidTwophase\FluidTwophaseException $e) { echo $e->getMessage(); exit(3); }';

[$exit, $out] = runPhp(['-r', $code], ['RICEMATH_FLUID_TWOPHASE_LIB' => $lib]);
check($exit === 0 && trim($out) !== '', 'the library loads from the environment variable');

$bad = '/nonexistent/' . Native::fileName();
[$exit, $out] = runPhp(['-r', $code], ['RICEMATH_FLUID_TWOPHASE_LIB' => $bad]);
if (is_file(dirname(__DIR__) . '/lib/' . Native::fileName())) {
    check($exit === 0, 'a bad variable falls back to php/lib/');
} else {
    check($exit === 3, 'with a bad variable and no other library, the loader throws');
    check(str_contains($out, $bad), 'the error names the variable value that was tried');
    check(str_contains($out, 'php/lib'), 'the error names the folder php/lib');
    check(str_contains($out, 'system search'), 'the error names the system search');
}

// The order of the places.
putenv('RICEMATH_FLUID_TWOPHASE_LIB=' . $lib);
$places = array_keys(Native::candidates());
check(count($places) === 3, 'three places: the variable, php/lib and the system search');
check(str_starts_with($places[0], 'RICEMATH_FLUID_TWOPHASE_LIB='), 'the variable is first');
check(str_starts_with($places[1], 'php/lib'), 'php/lib is second');
check(str_starts_with($places[2], 'system search'), 'the system search is last');
finish('loader');
