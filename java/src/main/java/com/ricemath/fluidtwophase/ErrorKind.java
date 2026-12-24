package com.ricemath.fluidtwophase;

/** The kind of an error of the C library. */
public enum ErrorKind {
    /** An input is not finite or is outside its range. */
    INVALID_INPUT,
    /** The result cannot be given as a number. */
    NO_VALUE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library caught a panic. */
    PANIC,
    /** The only output of a propagation call is unavailable, or an unavailable output was read. */
    UNAVAILABLE,
    /** The library gave a kind that this package does not know. */
    UNKNOWN_ERROR;

    /** Turns a status of the C library into a kind. The status is not given to the caller. */
    static ErrorKind fromStatus(int status) {
        return switch (status & 255) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            case 6 -> UNAVAILABLE;
            default -> UNKNOWN_ERROR;
        };
    }
}
