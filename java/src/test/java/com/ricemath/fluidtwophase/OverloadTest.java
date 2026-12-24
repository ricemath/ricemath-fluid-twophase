package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/**
 * The Measured overloads and the Propagate methods, through the C library. Needs the C library: set
 * RICEMATH_FLUID_TWOPHASE_LIB or the system property of the loader.
 */
public final class OverloadTest {
    private OverloadTest() {
    }

    private static boolean close(double a, double b, double rel) {
        return Math.abs(a - b) <= rel * Math.max(Math.abs(b), 1e-300) || (a == 0.0 && b == 0.0);
    }

    private static Method named(String name, boolean measured) {
        for (Method m : FluidTwophase.class.getMethods()) {
            boolean isMeasured = m.getParameterCount() > 0 && m.getParameterTypes()[0] == Measured.class;
            if (m.getName().equals(name) && m.getParameterCount() > 0 && isMeasured == measured
                && !m.getParameterTypes()[0].equals(float.class) && m.getParameterTypes()[0] != PhasesF32.class
                && (measured || m.getReturnType() == double.class)
                && !java.util.Arrays.asList(m.getParameterTypes()).contains(PhasesF32.class)) {
                return m;
            }
        }
        throw new IllegalStateException("no method " + name);
    }

    private static MeasuredResult call(Method m, Object... args) throws ReflectiveOperationException {
        try {
            return (MeasuredResult) m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    /** Replays the reference table through the Propagate method, the Measured overload and the plain method. */
    private static void replay() throws IOException, ReflectiveOperationException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"), StandardCharsets.UTF_8);
        int rows = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] f = line.split("\t");
            int n = Integer.parseInt(f[1]);
            double[] x = new double[n];
            double[] s = new double[n];
            for (int i = 0; i < n; i++) {
                x[i] = Double.parseDouble(f[2 + i]);
                s[i] = Math.abs(x[i] * 0.01);
            }
            String java = CoverageTest.camel(f[0]);
            Method propagate = FluidTwophase.class.getMethod(java + "Propagate", double[].class, double[].class,
                double[][].class);
            MeasuredResult r = call(propagate, x, s, null);
            Measured[] in = new Measured[n];
            for (int i = 0; i < n; i++) {
                in[i] = new Measured(x[i], s[i]);
            }
            MeasuredResult viaMeasured = call(named(java, true), (Object[]) in);
            Check.that(r.gradient().length == n, f[0] + " gradient has one entry per input");
            Check.that(close(r.value(), Double.parseDouble(f[2 + n]), 1e-9), f[0] + " value " + r.value());
            double variance = 0.0;
            for (int i = 0; i < n; i++) {
                double g = Double.parseDouble(f[3 + n + i]);
                Check.that(close(r.gradient()[i], g, 1e-9), f[0] + " d" + i + " " + r.gradient()[i] + " want " + g);
                variance += (g * s[i]) * (g * s[i]);
            }
            Check.that(close(r.stdDev(), Math.sqrt(variance), 1e-9), f[0] + " std_dev " + r.stdDev());
            Check.that(Double.doubleToLongBits(viaMeasured.value()) == Double.doubleToLongBits(r.value())
                && Double.doubleToLongBits(viaMeasured.stdDev()) == Double.doubleToLongBits(r.stdDev()),
                f[0] + " the Measured overload and the Propagate method agree");
            Method plain = named(java, false);
            Object[] args = new Object[plain.getParameterCount()];
            int at = 0;
            for (int p = 0; p < args.length; p++) {
                if (plain.getParameterTypes()[p] == Phases.class) {
                    args[p] = new Phases(x[at], x[at + 1], x[at + 2], x[at + 3]);
                    at += 4;
                } else {
                    args[p] = x[at++];
                }
            }
            double nominal = (Double) plain.invoke(null, args);
            Check.that(Double.doubleToLongBits(nominal) == Double.doubleToLongBits(r.value()),
                f[0] + " nominal bits equal the plain result: " + nominal + " vs " + r.value());
            rows++;
        }
        Check.that(rows >= 100, "rows replayed: " + rows);
    }

    private static void plainCalls() {
        double a = FluidTwophase.thomVoidFraction(0.3, 20.0);
        float b = FluidTwophase.thomVoidFraction(0.3f, 20.0f);
        Check.that(Math.abs(a - 0.8955223880597015) < 1e-12 && Math.abs(b - 0.8955224f) < 1e-6, "plain calls: " + a + " " + b);
        MeasuredResult r = FluidTwophase.thomVoidFraction(Measured.exact(0.3), Measured.exact(20.0));
        Check.that(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(a), "exact overload keeps the bits");
        try {
            FluidTwophase.thomVoidFraction(1.5, 20.0);
            Check.that(false, "plain call must reject x = 1.5");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "plain error kind");
        }
    }

    private static void correlation() throws ReflectiveOperationException {
        double[] x = {0.3, 20.0};
        double[] u = {0.003, 0.2};
        MeasuredResult base = FluidTwophase.thomVoidFractionPropagate(x, u, null);
        double[] g = base.gradient();
        double[][] identity = {{1.0, 0.0}, {0.0, 1.0}};
        Check.that(base.stdDev() == FluidTwophase.thomVoidFractionPropagate(x, u, identity).stdDev(),
            "omitted correlation is the identity matrix");
        for (double rho : new double[] {0.0, 0.5, -0.9, 1.0}) {
            double[][] corr = {{1.0, rho}, {rho, 1.0}};
            double variance = 0.0;
            for (int i = 0; i < 2; i++) {
                for (int j = 0; j < 2; j++) {
                    variance += g[i] * g[j] * u[i] * u[j] * corr[i][j];
                }
            }
            double got = FluidTwophase.thomVoidFractionPropagate(x, u, corr).stdDev();
            Check.that(close(got, Math.sqrt(Math.max(variance, 0.0)), 1e-9), "correlation " + rho + ": " + got);
        }
        double[] partly = {0.0, 0.2};
        double[][] corr = {{1.0, 0.5}, {0.5, 1.0}};
        Check.that(close(FluidTwophase.thomVoidFractionPropagate(x, partly, corr).stdDev(), Math.abs(g[1] * 0.2), 1e-9),
            "an exact input contributes zero");
        Check.that(FluidTwophase.thomVoidFractionPropagate(x, new double[] {0.0, 0.0}, corr).stdDev() == 0.0,
            "entirely exact inputs give zero");
        Check.that(FluidTwophase.thomVoidFraction(Measured.exact(0.3), Measured.exact(20.0)).stdDev() == 0.0,
            "entirely exact Measured inputs give zero");
        try {
            FluidTwophase.thomVoidFractionPropagate(x, u, new double[][] {{1.0}});
            Check.that(false, "a matrix of the wrong size must fail");
        } catch (FluidTwophaseException e) {
            Check.that(e.field().equals("corr"), "error names corr");
        }
        try {
            FluidTwophase.thomVoidFractionPropagate(x, u, new double[][] {{1.0, 2.0}, {2.0, 1.0}});
            Check.that(false, "a matrix that is not a correlation matrix must fail");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "bad corr kind");
        }
    }

    private static void limits() {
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
            try {
                FluidTwophase.thomVoidFraction(new Measured(1.5, 0.01), new Measured(20.0, 0.1));
                Check.that(false, "x = 1.5 must be rejected");
            } catch (FluidTwophaseException e) {
                Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.getMessage().contains("x"), "nominal error: " + e.getMessage());
            }
            Check.that(seen.isEmpty(), "no warning for an invalid nominal input");
            MeasuredResult r = FluidTwophase.thomVoidFraction(new Measured(0.99, 0.01), new Measured(20.0, 0.1));
            Check.that(r.isAvailable() && r.gradient().length == 2 && r.stdDev() > 0.0, "full result near a limit");
            Check.that(r.warnings().size() == 1 && r.warnings().get(0).name().equals("near_limit")
                && r.warnings().get(0).input().equals("x"), "near_limit names x: " + r.warnings());
            Check.that(seen.size() == 1 && seen.get(0).getLevel() == Level.WARNING, "one WARNING: " + seen.size());
        } finally {
            logger.removeHandler(handler);
            logger.setUseParentHandlers(true);
        }
    }

    private static void seams() {
        MeasuredResult exact = FluidTwophase.chisholmBCoefficient(Measured.exact(5.0), Measured.exact(500.0));
        Check.that(exact.stdDev() == 0.0 && Double.isFinite(exact.value()), "exact inputs at a corner seam");
        MeasuredResult plain = FluidTwophase.chisholmBCoefficient(new Measured(5.0, 0.05), new Measured(500.0, 0.0));
        MeasuredResult corner = FluidTwophase.chisholmBCoefficient(new Measured(5.0, 0.05), new Measured(500.0, 10.0));
        Check.that(corner.isAvailable() && corner.warnings().stream().anyMatch(w -> w.name().equals("near_limit")),
            "corner seam gives near_limit: " + corner.warnings());
        double[] g = corner.gradient();
        double independent = Math.hypot(g[0] * 0.05, g[1] * 10.0);
        Check.that(corner.stdDev() >= independent * (1.0 - 1e-12) && Double.isFinite(corner.stdDev()),
            "seam std_dev is at least the plain one: " + corner.stdDev() + " vs " + independent);
        Check.that(plain.isAvailable(), "an exact seam input keeps the output");
        try {
            FluidTwophase.chisholmBCoefficient(new Measured(9.5, 0.1), new Measured(1000.0, 1.0));
            Check.that(false, "a jump must make the only output unavailable");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.UNAVAILABLE, "jump error kind " + e.kind());
        }
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws IOException when the reference table cannot be read
     * @throws ReflectiveOperationException when a method is missing
     */
    public static void main(String[] args) throws IOException, ReflectiveOperationException {
        long start = System.nanoTime();
        replay();
        plainCalls();
        correlation();
        limits();
        seams();
        Check.that(System.nanoTime() - start < 60_000_000_000L, "the test runs in under one minute");
        Check.finish("OverloadTest");
    }
}
