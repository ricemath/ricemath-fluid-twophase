<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** The kind of an error. The numbers are the kind numbers of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case Unavailable = 6;
    /** The C library cannot be loaded (not a status of the C library). */
    case Library = 100;

    /** Return the kind of a C status number. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status & 255) ?? self::UnknownError;
    }
}
