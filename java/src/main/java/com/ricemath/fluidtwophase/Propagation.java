package com.ricemath.fluidtwophase;

import java.util.Objects;

/** Calls the C propagation functions with measured inputs. */
public final class Propagation {
    private Propagation() {
    }

    /**
     * Propagates uncertainty through one C function.
     *
     * @param function the function name without prefix, for example "zivi_void_fraction"
     * @param inputNames the names of the inputs in call order (a phases value is four inputs)
     * @param inputs the measured inputs, one for each name
     * @param withGradient true to ask for the gradient
     * @return the result
     * @throws FluidTwophaseException when the C library rejects an input or the only output is unavailable
     */
    public static MeasuredResult propagate(String function, String[] inputNames, Measured[] inputs,
        boolean withGradient) {
        Objects.requireNonNull(function, "function");
        if (inputNames.length != inputs.length) {
            throw FluidTwophaseException.invalid(-1, "inputs", "expected " + inputNames.length + " inputs");
        }
        return Native.propagate(function, inputNames.clone(), inputs.clone(), withGradient);
    }
}
