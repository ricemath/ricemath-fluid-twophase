<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** The one exception of the package. It has the fields of the C error detail. */
final class FluidTwophaseException extends \RuntimeException
{
    /**
     * @param ErrorKind $kind the kind of the error
     * @param int $inputPosition the zero-based position of the input, or -1 for none
     * @param string $field the name of the input field, or an empty text
     * @param string $reason the reason text of the C library, or an empty text
     * @param int|null $expected the expected number, when the C library gives it
     * @param int|null $found the number that was found, when the C library gives it
     * @param int|null $index the index, when the C library gives it
     * @param float|null $expectedValue the expected value, when the C library gives it
     * @param float|null $foundValue the value that was found, when the C library gives it
     */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $inputPosition = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $kind->value);
    }
}
