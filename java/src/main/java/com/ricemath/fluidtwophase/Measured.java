package com.ricemath.fluidtwophase;

/**
 * A measured input: a value and its standard deviation.
 *
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw FluidTwophaseException.invalid(-1, "std_dev", "std_dev must be finite and not negative");
        }
    }

    /**
     * Makes an input with no uncertainty.
     *
     * @param x the exact value
     * @return the input with zero standard deviation
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
