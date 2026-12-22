package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Locale;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method or an entry in the exception list of the README. */
public final class CoverageTest {
    private static final Set<String> EXCEPTIONS = Set.of("error_kind", "error_kind_name");

    private CoverageTest() {
    }

    static String camel(String snake) {
        String[] parts = snake.split("_");
        StringBuilder out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            out.append(parts[i].substring(0, 1).toUpperCase(Locale.ROOT)).append(parts[i].substring(1));
        }
        return out.toString();
    }

    private static boolean single(Method m) {
        return Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t == PhasesF32.class);
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws IOException when the header or the README cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_fluidtwophase.h"), StandardCharsets.UTF_8);
        String readme = Files.readString(Path.of("java/README.md"), StandardCharsets.UTF_8);
        Matcher m = Pattern.compile("rm_fluidtwophase_(\\w+)\\(").matcher(header);
        Set<String> names = new TreeSet<>();
        while (m.find()) {
            names.add(m.group(1));
        }
        Check.that(names.size() > 50, "the header lists many functions, found " + names.size());
        Set<String> expectedMethods = new TreeSet<>();
        for (String name : names) {
            if (EXCEPTIONS.contains(name)) {
                String entry = "`" + camel(name) + "`";
                Check.that(readme.contains(entry), "java/README.md names the function " + name + " with a reason");
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String java = camel(f32 ? name.substring(0, name.length() - 4) : name);
            expectedMethods.add(java);
            boolean found = false;
            for (Method method : FluidTwophase.class.getMethods()) {
                if (method.getName().equals(java) && Modifier.isStatic(method.getModifiers())
                    && (f32 == single(method))) {
                    found = true;
                }
            }
            Check.that(found, "Java method " + java + (f32 ? " (float form)" : " (double form)") + " for " + name);
        }
        for (Method method : FluidTwophase.class.getDeclaredMethods()) {
            if (Modifier.isPublic(method.getModifiers())) {
                Check.that(expectedMethods.contains(method.getName()),
                    "public method " + method.getName() + " has a function in the header");
            }
        }
        Check.finish("CoverageTest");
    }
}
