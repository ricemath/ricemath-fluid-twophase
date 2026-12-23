package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Errors, threads and the loader message. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void rejects() {
        Phases water = FluidTwophase.phasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        try {
            FluidTwophase.homogeneousVoidFraction(2.0, water);
            Check.that(false, "quality 2 must be rejected");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind of a bad quality: " + e.kind());
            Check.that(e.inputPosition() == 0, "the bad quality is input 0: " + e.inputPosition());
        }
        try {
            FluidTwophase.phasesNew(-1.0, 1.0, 1.0e-3, 1.0e-5);
            Check.that(false, "a negative density must be rejected");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind of a bad density: " + e.kind());
            Check.that(e.getMessage().contains("INVALID_INPUT"), "the message names the kind");
        }
        PhasesF32 air = new PhasesF32(1000.0f, 1.0f, 1.0e-3f, 1.0e-5f);
        try {
            FluidTwophase.homogeneousVoidFraction(Float.NaN, air);
            Check.that(false, "a NaN quality must be rejected");
        } catch (FluidTwophaseException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind of a NaN quality: " + e.kind());
        }
        double ok = FluidTwophase.homogeneousVoidFraction(0.5, water);
        Check.that(ok > 0.99 && ok < 1.0, "the process goes on after an error: " + ok);
        Check.that(!FluidTwophase.version().isEmpty(), "the library gives a version");
    }

    private static void threads() throws InterruptedException {
        Phases water = FluidTwophase.phasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        int count = 2000;
        double[] want = new double[count];
        for (int i = 0; i < count; i++) {
            want[i] = FluidTwophase.homogeneousDensity((i + 1) / (count + 2.0), water);
        }
        AtomicInteger bad = new AtomicInteger();
        List<Thread> workers = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread worker = new Thread(() -> {
                for (int i = 0; i < count; i++) {
                    double got = FluidTwophase.homogeneousDensity((i + 1) / (count + 2.0), water);
                    if (Double.doubleToRawLongBits(got) != Double.doubleToRawLongBits(want[i])) {
                        bad.incrementAndGet();
                    }
                    if (i % 500 == 0) {
                        try {
                            FluidTwophase.homogeneousDensity(2.0, water);
                            bad.incrementAndGet();
                        } catch (FluidTwophaseException e) {
                            if (e.kind() != ErrorKind.INVALID_INPUT) {
                                bad.incrementAndGet();
                            }
                        }
                    }
                }
            });
            workers.add(worker);
            worker.start();
        }
        for (Thread worker : workers) {
            worker.join();
        }
        Check.that(bad.get() == 0, "4 threads agree with one thread: " + bad.get() + " differences");
    }

    private static void loaderMessage() throws IOException, InterruptedException {
        String java = ProcessHandle.current().info().command().orElse("java");
        ProcessBuilder builder = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.fluid-twophase.lib=/nonexistent/none.so", "-cp", System.getProperty("java.class.path"),
            "com.ricemath.fluidtwophase.ErrorTest", "probe");
        builder.environment().remove("RICEMATH_FLUID_TWOPHASE_LIB");
        builder.redirectErrorStream(true);
        Process process = builder.start();
        String text = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        process.waitFor();
        if (text.contains("loaded")) {
            return;
        }
        Check.that(text.contains("ricemath.fluid-twophase.lib"), "the message names the property: " + text);
        Check.that(text.contains("ricemath_fluid_twophase_capi"), "the message names the file: " + text);
    }

    /**
     * Runs the test.
     *
     * @param args "probe" tries to load the library and prints the message
     * @throws IOException when the probe cannot start
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length > 0 && args[0].equals("probe")) {
            try {
                FluidTwophase.version();
                System.out.println("loaded");
            } catch (IllegalStateException e) {
                System.out.println(e.getMessage());
            }
            return;
        }
        rejects();
        threads();
        loaderMessage();
        Check.finish("ErrorTest");
    }
}
