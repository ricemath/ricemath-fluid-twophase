package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the native result stream through the Java methods. Results must agree bit for bit. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double real(String bits) {
        return Double.longBitsToDouble(Long.parseUnsignedLong(bits, 16));
    }

    /** Returns null when the row agrees, else the difference. */
    private static String compare(String[] c) throws ReflectiveOperationException {
        boolean single = c[1].equals("f32");
        String[] entry = ReplayTable.ENTRIES[Integer.parseInt(c[2])].split(":");
        String[] input = c[4].isEmpty() ? new String[0] : c[4].split(" ");
        int next = 0;
        java.util.ArrayList<Class<?>> types = new java.util.ArrayList<>();
        java.util.ArrayList<Object> values = new java.util.ArrayList<>();
        for (char kind : entry[1].toCharArray()) {
            if (kind == 'd') {
                double v = real(input[next++]);
                types.add(single ? float.class : double.class);
                values.add(single ? (Object) Float.valueOf((float) v) : (Object) Double.valueOf(v));
            } else {
                double[] p = new double[4];
                for (int i = 0; i < 4; i++) {
                    p[i] = real(input[next++]);
                }
                if (single) {
                    types.add(PhasesF32.class);
                    values.add(new PhasesF32((float) p[0], (float) p[1], (float) p[2], (float) p[3]));
                } else {
                    types.add(Phases.class);
                    values.add(new Phases(p[0], p[1], p[2], p[3]));
                }
            }
        }
        if (next != input.length) {
            return "extra arguments";
        }
        Method method = FluidTwophase.class.getMethod(entry[0], types.toArray(new Class<?>[0]));
        long status = Long.parseLong(c[6]);
        String field = c[7].equals("-") ? "" : c[7];
        Object result = null;
        FluidTwophaseException error = null;
        try {
            result = method.invoke(null, values.toArray());
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof FluidTwophaseException f) {
                error = f;
            } else {
                throw e;
            }
        }
        if (status != 0) {
            if (error == null) {
                return "want an error, got a result";
            }
            if (error.kind() != ErrorKind.fromStatus((int) status)
                || error.inputPosition() != (int) (status >>> 8) - 1 || !error.field().equals(field)) {
                return "want status " + status + " field " + field + ", got " + error.kind() + " "
                    + error.inputPosition() + " " + error.field();
            }
            return null;
        }
        if (error != null) {
            return "unexpected error " + error.getMessage();
        }
        if (c[5].equals("-")) {
            return null;
        }
        double expected = real(c[5]);
        if (single) {
            return Float.floatToRawIntBits((Float) result) == Float.floatToRawIntBits((float) expected) ? null
                : "f32 result bits differ";
        }
        return Double.doubleToRawLongBits((Double) result) == Double.doubleToRawLongBits(expected) ? null
            : "f64 result bits differ: " + result + " vs " + expected;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws IOException when the stream cannot be read
     * @throws ReflectiveOperationException when a method is missing
     */
    public static void main(String[] args) throws IOException, ReflectiveOperationException {
        String path = System.getenv("RICEMATH_FLUID_TWOPHASE_RESULTS");
        Check.that(path != null && !path.isEmpty(), "RICEMATH_FLUID_TWOPHASE_RESULTS names the results file");
        if (path == null || path.isEmpty()) {
            Check.finish("ReplayTest");
            return;
        }
        List<String> lines = Files.readAllLines(Path.of(path), StandardCharsets.UTF_8);
        int rows = 0;
        int differences = 0;
        int end = -1;
        boolean[][] seen = new boolean[2][ReplayTable.ENTRIES.length];
        for (String line : lines) {
            if (line.startsWith("END ")) {
                end = Integer.parseInt(line.substring(4).trim());
                continue;
            }
            String[] c = line.split("\t", -1);
            Check.that(c.length == 8 && c[0].equals("R"), "a result line has eight columns: " + line);
            rows++;
            seen[c[1].equals("f32") ? 1 : 0][Integer.parseInt(c[2])] = true;
            String problem = compare(c);
            if (problem != null) {
                differences++;
                if (differences <= 10) {
                    System.err.println(c[3] + " " + c[1] + " " + ReplayTable.ENTRIES[Integer.parseInt(c[2])] + ": "
                        + problem);
                }
            }
        }
        Check.that(rows > 0, "the stream has result lines");
        Check.that(rows == end, "the row count " + rows + " equals END " + end);
        Check.that(differences == 0, differences + " rows differ from the native results");
        for (int p = 0; p < 2; p++) {
            for (int id = 0; id < ReplayTable.ENTRIES.length; id++) {
                Check.that(seen[p][id], "precision " + p + " covers " + ReplayTable.ENTRIES[id]);
            }
        }
        System.out.println("replayed " + rows + " rows");
        Check.finish("ReplayTest");
    }
}
