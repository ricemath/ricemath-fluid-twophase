<?php
declare(strict_types=1);
error_reporting(E_ALL);
require __DIR__ . '/../src/autoload.php';
use RiceMath\FluidTwophase\{FluidTwophase, Measured, MeasuredPhases};
$w = FluidTwophase::phasesNew(1000.0, 1.0, 1e-3, 1e-5);
printf("%.6f\n", FluidTwophase::homogeneousVoidFraction(0.5, $w));
printf("%.6f\n", FluidTwophase::homogeneousVoidFractionF32(0.5, $w));
$m = new Measured(1000.0, 1.0);
$r = FluidTwophase::homogeneousVoidFractionMeasured(new Measured(0.5,0.01), new MeasuredPhases($m,new Measured(1.0,0.01),new Measured(1e-3,1e-5),new Measured(1e-5,1e-7)));
var_dump($r);
$r = FluidTwophase::homogeneousVoidFractionPropagate([0.5,1000,1,1e-3,1e-5],[0.01,1,0.01,1e-5,1e-7], null, true);
var_dump($r->value, $r->gradient);
echo \RiceMath\FluidTwophase\Native::version(), "\n";
try { FluidTwophase::homogeneousVoidFraction(1.5, $w); } catch (Throwable $e) { echo get_class($e), $e->getMessage(), $e->field, $e->inputPosition, "\n"; }
