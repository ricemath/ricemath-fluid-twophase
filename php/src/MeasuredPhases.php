<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** The four numbers of a Phases value, each with a standard deviation. */
final readonly class MeasuredPhases
{
    public function __construct(
        public Measured $rhoLiquid,
        public Measured $rhoGas,
        public Measured $muLiquid,
        public Measured $muGas,
    ) {
    }
}
