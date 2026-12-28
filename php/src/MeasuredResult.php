<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** A result with its standard deviation and its note. */
final readonly class MeasuredResult
{
    /**
     * @param float $value the result
     * @param float $stdDev the standard deviation of the result
     * @param int $note 0 when there is nothing to report, else the note number
     * @param string|null $noteText the text of the note, or null when the note is 0
     * @param list<float>|null $gradient the output by each input, when you ask for it
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public ?string $noteText = null,
        public ?array $gradient = null,
    ) {
    }
}
