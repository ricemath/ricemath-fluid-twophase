package com.ricemath.fluidtwophase;

import java.lang.System.Logger;
import java.util.List;

/**
 * The result of a propagation call.
 *
 * @param rawValue the value, NaN when the output is unavailable
 * @param rawStdDev the standard deviation, NaN when the output is unavailable
 * @param gradient the derivative of the output by each input, or null when it was not asked for
 * @param warnings the warnings of the call
 * @param output the name of the output, used in messages
 */
public record MeasuredResult(double rawValue, double rawStdDev, double[] gradient, List<Warning> warnings,
    String output) {
    private static final Logger LOG = System.getLogger("com.ricemath.fluidtwophase");

    /** Copies the mutable parts. */
    public MeasuredResult {
        gradient = gradient == null ? null : gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Turns the outputs of a C call into a result and logs one WARNING when there is a warning.
     *
     * @param value the C out_value
     * @param stdDev the C out_std_dev
     * @param note the C out_note: 0, or kind + 256 * (input position + 1)
     * @param gradient the C out_grad, or null
     * @param inputNames the names of the inputs in call order
     * @param output the name of the output
     * @return the result
     */
    static MeasuredResult fromNote(double value, double stdDev, int note, double[] gradient, String[] inputNames,
        String output) {
        List<Warning> list = List.of();
        if (note != 0) {
            int kind = note & 255;
            int position = (note >>> 8) - 1;
            String input = position >= 0 && position < inputNames.length ? inputNames[position] : "";
            String name = switch (kind) {
                case 1 -> "near_limit";
                case 2 -> "unavailable";
                default -> "note_" + kind;
            };
            list = List.of(new Warning(name, input));
            LOG.log(Logger.Level.WARNING, "{0}: {1}", output, list.get(0));
        }
        return new MeasuredResult(value, stdDev, gradient, list, output);
    }

    /**
     * Tells whether the output has a value.
     *
     * @return false when the C library marked the output unavailable
     */
    public boolean isAvailable() {
        return warnings.stream().noneMatch(w -> w.name().equals("unavailable"));
    }

    private void require() {
        if (!isAvailable()) {
            Warning w = warnings.stream().filter(x -> x.name().equals("unavailable")).findFirst().orElseThrow();
            throw FluidTwophaseException.unavailable(output, w.input());
        }
    }

    /**
     * Gives the value.
     *
     * @return the value
     * @throws FluidTwophaseException with kind UNAVAILABLE when the output is unavailable
     */
    public double value() {
        require();
        return rawValue;
    }

    /**
     * Gives the standard deviation.
     *
     * @return the standard deviation
     * @throws FluidTwophaseException with kind UNAVAILABLE when the output is unavailable
     */
    public double stdDev() {
        require();
        return rawStdDev;
    }

    @Override
    public String toString() {
        String text = isAvailable() ? rawValue + " ± " + rawStdDev : "unavailable";
        return warnings.isEmpty() ? text : text + " warnings=" + warnings;
    }
}
