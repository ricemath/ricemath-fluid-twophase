package com.ricemath.fluidtwophase;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** The C library rejected an input. It carries the error kind and the fields of the C error detail. */
public final class FluidTwophaseException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int SET_EXPECTED = 1;
    private static final int SET_FOUND = 2;
    private static final int SET_INDEX = 4;
    private static final int SET_EXPECTED_VALUE = 8;
    private static final int SET_FOUND_VALUE = 16;

    /** The category reported by the C library. */
    private final ErrorKind kind;
    /** The zero-based argument position, or -1 when no argument is named. */
    private final int inputPosition;
    /** The input field name, or an empty string. */
    private final String field;
    /** The explanation from the C library, or an empty string. */
    private final String reason;
    /** The expected count or size, or null when absent. */
    private final Long expected;
    /** The observed count or size, or null when absent. */
    private final Long found;
    /** The failing element index, or null when absent. */
    private final Long index;
    /** The expected real value, or null when absent. */
    private final Double expectedValue;
    /** The observed real value, or null when absent. */
    private final Double foundValue;

    private FluidTwophaseException(ErrorKind kind, int inputPosition, String field, String reason, Long expected,
        Long found, Long index, Double expectedValue, Double foundValue) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.inputPosition = inputPosition;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /** Makes an INVALID_INPUT error for a value checked in Java. */
    static FluidTwophaseException invalid(int position, String field, String reason) {
        return new FluidTwophaseException(ErrorKind.INVALID_INPUT, position, field, reason, null, null, null, null,
            null);
    }

    /** Makes the error of a read of an unavailable output; the field is the output, the reason names the input. */
    static FluidTwophaseException unavailable(String output, String input) {
        return new FluidTwophaseException(ErrorKind.UNAVAILABLE, -1, output,
            input.isEmpty() ? "output is unavailable" : "output is unavailable because of " + input, null, null,
            null, null, null);
    }

    /** Reads the C error detail (208 bytes) and the status of a failed call. */
    static FluidTwophaseException fromDetail(int status, MemorySegment detail) {
        ErrorKind kind = ErrorKind.fromStatus(status);
        int position = (status >>> 8) - 1;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        Long expected = (set & SET_EXPECTED) != 0 ? detail.get(ValueLayout.JAVA_LONG, 8) : null;
        Long found = (set & SET_FOUND) != 0 ? detail.get(ValueLayout.JAVA_LONG, 16) : null;
        Long index = (set & SET_INDEX) != 0 ? detail.get(ValueLayout.JAVA_LONG, 24) : null;
        Double expectedValue = (set & SET_EXPECTED_VALUE) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 32) : null;
        Double foundValue = (set & SET_FOUND_VALUE) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 40) : null;
        String field = detail.getString(48);
        String reason = detail.getString(80);
        return new FluidTwophaseException(kind, position, field, reason, expected, found, index, expectedValue,
            foundValue);
    }

    /**
     * Gives the kind of the error.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the zero-based place of the bad input.
     *
     * @return the place, or -1 when the library names no input
     */
    public int inputPosition() {
        return inputPosition;
    }

    /**
     * Gives the name of the bad value.
     *
     * @return the field name, empty when the library gives none
     */
    public String field() {
        return field;
    }

    /**
     * Gives the short reason of the library.
     *
     * @return the reason, empty when the library gives none
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected count or size.
     *
     * @return the unsigned 64-bit value read as a long, or null when it is not set
     */
    public Long expected() {
        return expected;
    }

    /**
     * Gives the found count or size.
     *
     * @return the unsigned 64-bit value read as a long, or null when it is not set
     */
    public Long found() {
        return found;
    }

    /**
     * Gives the index of the bad element.
     *
     * @return the unsigned 64-bit value read as a long, or null when it is not set
     */
    public Long index() {
        return index;
    }

    /**
     * Gives the expected real value.
     *
     * @return the value, or null when it is not set
     */
    public Double expectedValue() {
        return expectedValue;
    }

    /**
     * Gives the found real value.
     *
     * @return the value, or null when it is not set
     */
    public Double foundValue() {
        return foundValue;
    }
}
