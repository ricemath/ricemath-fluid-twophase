package com.ricemath.fluidtwophase;

/**
 * A warning of a propagation result.
 *
 * @param name the warning name: "near_limit" or "unavailable"
 * @param input the name of the input that causes it, or an empty string when the C library names none
 */
public record Warning(String name, String input) {
    @Override
    public String toString() {
        return input.isEmpty() ? name : name + " (" + input + ")";
    }
}
