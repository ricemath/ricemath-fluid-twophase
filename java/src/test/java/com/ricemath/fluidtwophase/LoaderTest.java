package com.ricemath.fluidtwophase;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Tests jar extraction, platform errors and cleanup in fresh processes. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the loader scenarios.
     * @param args child probe, or no arguments for all scenarios
     * @throws IOException when a child or temporary folder cannot be made
     * @throws InterruptedException when a child is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length > 0) {
            // Initialize FFM with the real host before simulating a different platform.
            Native.fileName();
            if (args[0].equals("missing")) {
                System.setProperty("os.name", "AbsentOS");
                System.setProperty("os.arch", "absentCPU");
                try {
                    FluidTwophase.version();
                    throw new AssertionError("an absent platform loaded");
                } catch (IllegalStateException e) {
                    if (!e.getMessage().contains("absentos-absentcpu")
                        || !e.getMessage().contains(Native.PROPERTY)) {
                        throw new AssertionError(e.getMessage(), e);
                    }
                    System.out.println("missing platform: ok");
                }
            } else {
                Check.that(!FluidTwophase.version().isEmpty(), "jar library loads");
                Path root = Path.of(System.getProperty("java.io.tmpdir"));
                try (var dirs = Files.list(root)) {
                    List<Path> extracted = dirs.toList();
                    Check.that(extracted.size() == 1, "one private directory: " + extracted);
                    for (Path dir : extracted) {
                        Check.that(Files.isRegularFile(dir.resolve(Native.fileName())), "library extracted");
                        if (Files.getFileStore(dir).supportsFileAttributeView("posix")) {
                            Check.that(Files.getPosixFilePermissions(dir).equals(
                                PosixFilePermissions.fromString("rwx------")), "private directory permissions");
                        }
                    }
                }
                Check.finish("extracted library");
            }
            return;
        }
        String originalOs = System.getProperty("os.name");
        String originalArch = System.getProperty("os.arch");
        Native.fileName();
        try {
            for (String[] platform : new String[][] {
                {"Linux", "amd64", "linux-x86_64", ".so"},
                {"Linux", "aarch64", "linux-aarch64", ".so"},
                {"Mac OS X", "x86_64", "macos-x86_64", ".dylib"},
                {"Darwin", "arm64", "macos-aarch64", ".dylib"},
                {"Windows 11", "amd64", "windows-x86_64", ".dll"},
                {"Windows 11", "aarch64", "windows-aarch64", ".dll"}
            }) {
                System.setProperty("os.name", platform[0]);
                System.setProperty("os.arch", platform[1]);
                Check.that(Native.platform().equals(platform[2]), "platform alias " + platform[2]);
                Check.that(Native.fileName().endsWith(platform[3]), "platform library extension");
            }
        } finally {
            System.setProperty("os.name", originalOs);
            System.setProperty("os.arch", originalArch);
        }
        for (String scenario : List.of("missing", "extract")) {
            Path root = Files.createTempDirectory("jar-loader-test-");
            try {
                String java = ProcessHandle.current().info().command().orElseThrow();
                ProcessBuilder builder = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED",
                    "-Djava.io.tmpdir=" + root, "-Djava.library.path=", "-cp",
                    System.getProperty("java.class.path"), LoaderTest.class.getName(), scenario);
                for (String key : List.of(Native.ENVIRONMENT, "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                    "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                    builder.environment().remove(key);
                }
                Process child = builder.redirectErrorStream(true).start();
                if (!child.waitFor(20, TimeUnit.SECONDS)) {
                    child.destroyForcibly();
                    throw new AssertionError("loader probe timed out");
                }
                String output = new String(child.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
                Check.that(child.exitValue() == 0, scenario + ": " + output);
                try (var entries = Files.list(root)) {
                    Check.that(entries.findAny().isEmpty(), "shutdown removes extracted files and directory");
                }
            } finally {
                Files.deleteIfExists(root);
            }
        }
        Check.finish("LoaderTest");
    }
}
