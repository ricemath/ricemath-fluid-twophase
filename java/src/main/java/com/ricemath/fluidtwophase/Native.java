package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Objects;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and makes the calls. Each call has its own confined arena. */
final class Native {
    /** The system property that names the library file. */
    static final String PROPERTY = "ricemath.fluid-twophase.lib";
    /** The environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_FLUID_TWOPHASE_LIB";

    private static final String BASE = "ricemath_fluid_twophase_capi";
    private static final String PREFIX = "rm_fluidtwophase_";
    private static final long DETAIL_SIZE = 208;
    // Delay the platform linker until a native call, so an absent jar platform
    // gets the loader diagnostic even when FFM does not support that host.
    private static final class NativeLinker {
        private static final Linker INSTANCE = Linker.nativeLinker();
    }
    // Resolve the restricted FFM entry points once. Native access is still checked
    // by the JVM; callers must use --enable-native-access=ALL-UNNAMED.
    private static final MethodHandle FILE_LOOKUP = entryPoint(SymbolLookup.class, "libraryLookup",
        MethodType.methodType(SymbolLookup.class, Path.class, Arena.class), true);
    private static final MethodHandle DOWNCALL = entryPoint(Linker.class, "downcallHandle",
        MethodType.methodType(MethodHandle.class, MemorySegment.class, FunctionDescriptor.class,
            Linker.Option[].class), false).asFixedArity();
    private static final MethodHandle REINTERPRET = entryPoint(MemorySegment.class, "reinterpret",
        MethodType.methodType(MemorySegment.class, long.class), false);
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    private static MethodHandle entryPoint(Class<?> owner, String name, MethodType type, boolean isStatic) {
        try {
            MethodHandles.Lookup access = MethodHandles.lookup();
            return isStatic ? access.findStatic(owner, name, type) : access.findVirtual(owner, name, type);
        } catch (ReflectiveOperationException e) {
            throw new ExceptionInInitializerError(e);
        }
    }

    private static Object invoke(MethodHandle method, Object... args) {
        try {
            return method.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("the native entry point failed", t);
        }
    }

    private static MethodHandle downcall(MemorySegment address, FunctionDescriptor descriptor) {
        return (MethodHandle) invoke(DOWNCALL, NativeLinker.INSTANCE, address, descriptor, new Linker.Option[0]);
    }

    /** Reads the output of a call before its arena closes. */
    private interface Reader<T> {
        T read(MemorySegment out);
    }

    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("mac") || os.contains("darwin")) {
            return "lib" + BASE + ".dylib";
        }
        if (os.contains("win")) {
            return BASE + ".dll";
        }
        return "lib" + BASE + ".so";
    }

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (Native.class) {
                found = lookup;
                if (found == null) {
                    found = load();
                    lookup = found;
                }
            }
        }
        return found;
    }

    private static SymbolLookup fromFile(String origin, String file, List<String> tried) {
        try {
            return (SymbolLookup) invoke(FILE_LOOKUP, Path.of(file), Arena.global());
        } catch (RuntimeException e) {
            tried.add(origin + " " + file + ": " + e.getMessage());
            return null;
        }
    }

    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("mac") || os.contains("darwin")) {
            os = "macos";
        } else if (os.contains("win")) {
            os = "windows";
        } else if (os.contains("linux")) {
            os = "linux";
        }
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static void cleanup(Arena arena, Path file, Path dir) {
        try {
            arena.close();
        } finally {
            try {
                Files.deleteIfExists(file);
                Files.deleteIfExists(dir);
            } catch (IOException e) {
                System.err.println("cannot remove extracted C library: " + e.getMessage());
            }
        }
    }

    private static SymbolLookup fromJar(List<String> tried) {
        String resource = "/native/" + platform() + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                tried.add("jar has no " + resource);
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-fluid-twophase-");
            Path file = dir.resolve(fileName());
            Arena arena = Arena.ofShared();
            try {
                Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
                SymbolLookup loaded = (SymbolLookup) invoke(FILE_LOOKUP, file, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> cleanup(arena, file, dir),
                    "ricemath-native-cleanup"));
                return loaded;
            } catch (IOException | RuntimeException | Error e) {
                cleanup(arena, file, dir);
                throw e;
            }
        } catch (IOException | RuntimeException e) {
            tried.add("jar " + resource + ": " + e.getMessage());
            return null;
        }
    }

    private static SymbolLookup load() {
        List<String> tried = new ArrayList<>();
        SymbolLookup found = null;
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            found = fromFile("property", property, tried);
        }
        String variable = System.getenv(ENVIRONMENT);
        if (found == null && variable != null && !variable.isEmpty()) {
            found = fromFile("environment", variable, tried);
        }
        if (found == null) {
            found = fromJar(tried);
        }
        if (found == null) {
            throw new IllegalStateException("cannot load the C library for platform " + platform() + "; set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file "
                + fileName() + " (tried: " + String.join("; ", tried) + ")");
        }
        return found;
    }

    private static MethodHandle handle(String symbol, int inputs, Object[] args) {
        MethodHandle known = HANDLES.get(symbol);
        if (known != null) {
            return known;
        }
        MemoryLayout[] layouts = new MemoryLayout[inputs + 2];
        for (int i = 0; i < inputs; i++) {
            Object a = args[i];
            if (a instanceof Double) {
                layouts[i] = ValueLayout.JAVA_DOUBLE;
            } else if (a instanceof Float) {
                layouts[i] = ValueLayout.JAVA_FLOAT;
            } else {
                layouts[i] = ValueLayout.ADDRESS;
            }
        }
        layouts[inputs] = ValueLayout.ADDRESS;
        layouts[inputs + 1] = ValueLayout.ADDRESS;
        MemorySegment address = lookup().find(symbol)
            .orElseThrow(() -> new IllegalStateException("the C library has no function " + symbol));
        MethodHandle made = downcall(address, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        MethodHandle old = HANDLES.putIfAbsent(symbol, made);
        return old == null ? made : old;
    }

    private static <T> T run(String name, long outSize, Reader<T> reader, Object... args) {
        String symbol = PREFIX + name;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(outSize, 8);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            int n = args.length;
            Object[] c = new Object[n + 2];
            for (int i = 0; i < n; i++) {
                Object a = args[i];
                if (a instanceof Phases p) {
                    MemorySegment s = arena.allocate(32, 8);
                    s.set(ValueLayout.JAVA_DOUBLE, 0, p.rhoLiquid());
                    s.set(ValueLayout.JAVA_DOUBLE, 8, p.rhoGas());
                    s.set(ValueLayout.JAVA_DOUBLE, 16, p.muLiquid());
                    s.set(ValueLayout.JAVA_DOUBLE, 24, p.muGas());
                    c[i] = s;
                } else if (a instanceof PhasesF32 p) {
                    MemorySegment s = arena.allocate(16, 4);
                    s.set(ValueLayout.JAVA_FLOAT, 0, p.rhoLiquid());
                    s.set(ValueLayout.JAVA_FLOAT, 4, p.rhoGas());
                    s.set(ValueLayout.JAVA_FLOAT, 8, p.muLiquid());
                    s.set(ValueLayout.JAVA_FLOAT, 12, p.muGas());
                    c[i] = s;
                } else {
                    c[i] = Objects.requireNonNull(a, "argument");
                }
            }
            c[n] = out;
            c[n + 1] = detail;
            int status;
            try {
                status = (Integer) handle(symbol, n, args).invokeWithArguments(c);
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable t) {
                throw new IllegalStateException("the call of " + symbol + " failed", t);
            }
            if (status != 0) {
                throw FluidTwophaseException.fromDetail(status, detail);
            }
            return reader.read(out);
        }
    }

    static double real(String name, Object... args) {
        return run(name, 8, o -> o.get(ValueLayout.JAVA_DOUBLE, 0), args);
    }

    static float realF32(String name, Object... args) {
        return run(name, 8, o -> o.get(ValueLayout.JAVA_FLOAT, 0), args);
    }

    static Phases phases(String name, Object... args) {
        return run(name, 32, o -> new Phases(o.get(ValueLayout.JAVA_DOUBLE, 0), o.get(ValueLayout.JAVA_DOUBLE, 8),
            o.get(ValueLayout.JAVA_DOUBLE, 16), o.get(ValueLayout.JAVA_DOUBLE, 24)), args);
    }

    static PhasesF32 phasesF32(String name, Object... args) {
        return run(name, 16, o -> new PhasesF32(o.get(ValueLayout.JAVA_FLOAT, 0), o.get(ValueLayout.JAVA_FLOAT, 4),
            o.get(ValueLayout.JAVA_FLOAT, 8), o.get(ValueLayout.JAVA_FLOAT, 12)), args);
    }

    /** Calls rm_fluidtwophase_&lt;name&gt;_propagate with independent inputs. */
    static MeasuredResult propagate(String name, String[] inputNames, Measured[] inputs, boolean withGradient) {
        double[] v = new double[inputs.length];
        double[] s = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            v[i] = inputs[i].value();
            s[i] = inputs[i].stdDev();
        }
        return propagate(name, inputNames, v, s, null, withGradient);
    }

    /** Calls rm_fluidtwophase_&lt;name&gt;_propagate; corr is null or an n by n matrix. */
    static MeasuredResult propagate(String name, String[] inputNames, double[] nominal, double[] deviations,
        double[][] corr, boolean withGradient) {
        int n = nominal.length;
        if (deviations.length != n) {
            throw FluidTwophaseException.invalid(1, "std_devs", "expected " + n + " standard deviations");
        }
        if (corr != null) {
            boolean square = corr.length == n;
            for (int i = 0; square && i < n; i++) {
                square = corr[i] != null && corr[i].length == n;
            }
            if (!square) {
                throw FluidTwophaseException.invalid(2, "corr", "expected a " + n + " by " + n + " matrix");
            }
        }
        String symbol = PREFIX + name + "_propagate";
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment values = arena.allocate(8L * n, 8);
            MemorySegment devs = arena.allocate(8L * n, 8);
            for (int i = 0; i < n; i++) {
                values.setAtIndex(ValueLayout.JAVA_DOUBLE, i, nominal[i]);
                devs.setAtIndex(ValueLayout.JAVA_DOUBLE, i, deviations[i]);
            }
            MemorySegment matrix = MemorySegment.NULL;
            if (corr != null) {
                matrix = arena.allocate(8L * n * n, 8);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) {
                        matrix.setAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j, corr[i][j]);
                    }
                }
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment grad = withGradient ? arena.allocate(8L * n, 8) : MemorySegment.NULL;
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            MethodHandle h = HANDLES.get(symbol);
            if (h == null) {
                MemorySegment address = lookup().find(symbol)
                    .orElseThrow(() -> new IllegalStateException("the C library has no function " + symbol));
                MemoryLayout[] layouts = new MemoryLayout[8];
                java.util.Arrays.fill(layouts, ValueLayout.ADDRESS);
                MethodHandle made = downcall(address, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
                MethodHandle old = HANDLES.putIfAbsent(symbol, made);
                h = old == null ? made : old;
            }
            int status;
            try {
                status = (Integer) h.invokeWithArguments(values, devs, matrix, out.asSlice(0, 8),
                    out.asSlice(8, 8), out.asSlice(16, 4), grad, detail);
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable t) {
                throw new IllegalStateException("the call of " + symbol + " failed", t);
            }
            if (status != 0) {
                throw FluidTwophaseException.fromDetail(status, detail);
            }
            double[] g = null;
            if (withGradient) {
                g = new double[n];
                for (int i = 0; i < n; i++) {
                    g[i] = grad.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
                }
            }
            return MeasuredResult.fromNote(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                out.get(ValueLayout.JAVA_INT, 16), g, inputNames, name);
        }
    }

    static String version() {
        MemorySegment address = lookup().find(PREFIX + "version")
            .orElseThrow(() -> new IllegalStateException("the C library has no function version"));
        MethodHandle h = downcall(address, FunctionDescriptor.of(ValueLayout.ADDRESS));
        try {
            MemorySegment text = (MemorySegment) h.invokeWithArguments();
            return ((MemorySegment) invoke(REINTERPRET, text, 256L)).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("the call of version failed", t);
        }
    }
}
