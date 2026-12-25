package com.ricemath.fluidtwophase;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Measured inputs, propagation results, warnings and errors. Needs no C library. */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static void validInputs() {
        Measured m = new Measured(2.5, 0.25);
        Check.that(m.value() == 2.5 && m.stdDev() == 0.25, "value and std_dev kept");
        Check.that(new Measured(1.0, 0.0).stdDev() == 0.0, "zero std_dev accepted");
        Measured e = Measured.exact(7.0);
        Check.that(e.value() == 7.0 && e.stdDev() == 0.0, "exact has zero std_dev");
    }

    private static void invalidInputs() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                Check.that(false, "std_dev " + bad + " must be rejected");
            } catch (FluidTwophaseException ex) {
                Check.that(ex.field().equals("std_dev") && ex.getMessage().contains("std_dev")
                    && ex.kind() == ErrorKind.INVALID_INPUT, "error names std_dev for " + bad);
            }
        }
    }

    private static void warningResult() {
        List<LogRecord> seen = new ArrayList<>();
        Logger logger = Logger.getLogger("com.ricemath.fluidtwophase");
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord r) {
                seen.add(r);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        logger.addHandler(handler);
        logger.setUseParentHandlers(false);
        try {
            String[] names = {"x", "rho_liquid"};
            int note = 1 + 256 * 2;
            MeasuredResult r = MeasuredResult.fromNote(0.5, 0.01, note, new double[] {1.0, -2.0}, names, "f");
            Check.that(r.value() == 0.5 && r.stdDev() == 0.01, "value and std_dev kept");
            Check.that(r.gradient().length == 2 && r.gradient()[1] == -2.0, "gradient kept");
            Check.that(r.warnings().size() == 1 && r.warnings().get(0).name().equals("near_limit")
                && r.warnings().get(0).input().equals("rho_liquid"), "named warning: " + r.warnings());
            Check.that(r.toString().contains("near_limit") && r.toString().contains("rho_liquid"), "toString: " + r);
            Check.that(seen.size() == 1 && seen.get(0).getLevel() == Level.WARNING, "one WARNING: " + seen.size());
            MeasuredResult plain = MeasuredResult.fromNote(1.0, 0.0, 0, null, names, "f");
            Check.that(plain.warnings().isEmpty() && plain.gradient() == null && seen.size() == 1, "no warning");
        } finally {
            logger.removeHandler(handler);
            logger.setUseParentHandlers(true);
        }
    }

    private static void errorsAndUnavailable() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment d = arena.allocate(208, 8);
            d.setString(48, "std_dev");
            d.setString(80, "std_dev must be finite");
            FluidTwophaseException e = FluidTwophaseException.fromDetail(1 + 256 * 3, d);
            Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.inputPosition() == 2, "kind and position");
            Check.that(e.field().equals("std_dev") && e.reason().equals("std_dev must be finite"), "name, reason kept");
            Check.that(FluidTwophaseException.fromDetail(6, d).kind() == ErrorKind.UNAVAILABLE, "status 6");
            d.set(ValueLayout.JAVA_INT, 4, 0);
        }
        String[] names = {"x", "rho_liquid"};
        MeasuredResult u = MeasuredResult.fromNote(Double.NaN, Double.NaN, 2 + 256 * 1, null, names, "void");
        Check.that(!u.isAvailable(), "unavailable output reports false");
        try {
            u.value();
            Check.that(false, "reading an unavailable value must fail");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.UNAVAILABLE && e.field().equals("void")
                && e.reason().contains("x"), "unavailable error: " + e.getMessage());
        }
        MeasuredResult ok = MeasuredResult.fromNote(1.5, 0.1, 0, null, names, "void");
        Check.that(ok.isAvailable() && ok.value() == 1.5 && ok.stdDev() == 0.1, "available output readable");
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        validInputs();
        invalidInputs();
        warningResult();
        errorsAndUnavailable();
        Check.finish("MeasuredTest");
    }
}
