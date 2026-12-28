<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\FluidTwophase\ErrorKind;
use RiceMath\FluidTwophase\FluidTwophase;
use RiceMath\FluidTwophase\FluidTwophaseException;
use RiceMath\FluidTwophase\Measured;
use RiceMath\FluidTwophase\MeasuredPhases;
use RiceMath\FluidTwophase\Native;

$water = FluidTwophase::phasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
check($water->rhoLiquid === 1000.0 && $water->muGas === 1.0e-5, 'phasesNew gives the four numbers back');
check(Native::version() !== '', 'the library has a version text');

try {
    FluidTwophase::homogeneousVoidFraction(1.5, $water);
    check(false, 'quality 1.5 must throw');
} catch (FluidTwophaseException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($e->field === 'x' && $e->inputPosition === 0, 'the error names the input x at position 0');
    check($e->getMessage() !== '', 'the error has a message');
}
try {
    FluidTwophase::phasesNew(1.0, 1000.0, 1.0e-3, 1.0e-5);
    check(false, 'a liquid lighter than the gas must throw');
} catch (FluidTwophaseException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'phasesNew: kind is InvalidInput');
}
try {
    FluidTwophase::homogeneousVoidFractionF32(NAN, $water);
    check(false, 'NaN must throw');
} catch (FluidTwophaseException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'float form: kind is InvalidInput');
}

// The measured form and the propagate form give the same value as the plain call.
$plain = FluidTwophase::homogeneousVoidFraction(0.5, $water);
$phases = new MeasuredPhases(
    new Measured(1000.0, 1.0),
    new Measured(1.0, 0.01),
    new Measured(1.0e-3, 1.0e-5),
    new Measured(1.0e-5, 1.0e-7),
);
$m = FluidTwophase::homogeneousVoidFractionMeasured(new Measured(0.5, 0.01), $phases);
check(pack('E', $m->value) === pack('E', $plain), 'measured value has the bits of the plain value');
check($m->stdDev > 0.0 && $m->note === 0 && $m->noteText === null, 'measured result has a deviation and no note');
$p = FluidTwophase::homogeneousVoidFractionPropagate(
    [0.5, 1000.0, 1.0, 1.0e-3, 1.0e-5],
    [0.01, 1.0, 0.01, 1.0e-5, 1.0e-7],
    null,
    true,
);
check(pack('E', $p->value) === pack('E', $plain), 'propagate value has the bits of the plain value');
check(is_array($p->gradient) && count($p->gradient) === 5, 'propagate gives five gradient numbers');
$mf = FluidTwophase::homogeneousVoidFractionMeasuredF32(new Measured(0.5, 0.01), $phases);
check(abs($mf->value - $plain) < 1.0e-6, 'measured float form is near the plain value');

try {
    FluidTwophase::homogeneousVoidFractionPropagate([0.5], [0.01]);
    check(false, 'a wrong count of values must throw');
} catch (FluidTwophaseException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'wrong count: kind is InvalidInput');
}
try {
    FluidTwophase::homogeneousVoidFractionPropagate(
        [0.5, 1000.0, 1.0, 1.0e-3, 1.0e-5],
        [-1.0, 1.0, 0.01, 1.0e-5, 1.0e-7],
    );
    check(false, 'a negative standard deviation must throw');
} catch (FluidTwophaseException $e) {
    check($e->field === 'std_dev', 'a bad deviation names the field std_dev');
}
finish('errors');
