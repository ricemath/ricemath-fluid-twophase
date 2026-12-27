<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** The density and the viscosity of the liquid and of the gas. The C library checks them. */
final readonly class Phases
{
    public function __construct(
        public float $rhoLiquid,
        public float $rhoGas,
        public float $muLiquid,
        public float $muGas,
    ) {
    }
}
