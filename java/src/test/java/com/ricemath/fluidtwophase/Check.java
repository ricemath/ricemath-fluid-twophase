package com.ricemath.fluidtwophase;

/** A tiny check helper for the plain Java test programs. */
final class Check {
    private static int failures;

    private Check() {
    }

    /** Records a failure with its message when the condition is false. */
    static synchronized void that(boolean condition, String message) {
        if (!condition) {
            failures++;
            System.err.println("FAIL: " + message);
        }
    }

    /** Ends the program with a non-zero code when a check failed. */
    static synchronized void finish(String name) {
        if (failures != 0) {
            System.err.println(name + ": " + failures + " check(s) failed");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }
}
