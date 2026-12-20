package org.mathwright;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Properties;

/** Resolves and stages the native Mathwright C ABI library. */
final class NativeLibraryLoader {
    static final String PROPERTY = "mathwright.native.library";
    static final String ENV = "MATHWRIGHT_NATIVE_LIBRARY";

    record ResolvedLibrary(Path path, boolean temporary, List<String> searched, String platform) {
    }

    private NativeLibraryLoader() {
    }

    static String osToken() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(Locale.ROOT);
        if (os.contains("linux")) {
            return "linux";
        }
        if (os.contains("mac") || os.contains("darwin")) {
            return "macos";
        }
        if (os.contains("windows")) {
            return "windows";
        }
        return os.replaceAll("[^a-z0-9]+", "-");
    }

    static String archToken() {
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(Locale.ROOT);
        return switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "aarch64", "arm64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9_]+", "-");
        };
    }

    static String platformId() {
        return osToken() + "-" + archToken();
    }

    static String libraryFileName() {
        return switch (osToken()) {
            case "linux" -> "libmathwright_ffi.so";
            case "macos" -> "libmathwright_ffi.dylib";
            case "windows" -> "mathwright_ffi.dll";
            default -> "";
        };
    }

    static String classpathResource() {
        String library = libraryFileName();
        return library.isEmpty()
                ? ""
                : "org/mathwright/native/" + platformId() + "/" + library;
    }

    static ResolvedLibrary resolve(Properties properties, Map<String, String> environment) {
        String platform = platformId();
        List<String> searched = new ArrayList<>();
        String library = libraryFileName();
        if (library.isEmpty()) {
            throw new MathwrightLoadException(
                    "Unsupported Mathwright JVM platform " + platform + " (os=" + System.getProperty("os.name")
                            + ", arch=" + System.getProperty("os.arch") + ")",
                    searched,
                    platform,
                    null);
        }

        String property = properties.getProperty(PROPERTY);
        if (property != null && !property.isBlank()) {
            Path candidate = Path.of(property);
            searched.add("property " + PROPERTY + "=" + candidate.toAbsolutePath());
            if (!Files.isRegularFile(candidate)) {
                throw new MathwrightLoadException(
                        "Mathwright native library from property " + PROPERTY + " does not exist: "
                                + candidate.toAbsolutePath() + " (platform " + platform + ")",
                        searched,
                        platform,
                        null);
            }
            return new ResolvedLibrary(candidate.toAbsolutePath(), false, List.copyOf(searched), platform);
        }

        String environmentPath = environment.get(ENV);
        if (environmentPath != null && !environmentPath.isBlank()) {
            Path candidate = Path.of(environmentPath);
            searched.add("env " + ENV + "=" + candidate.toAbsolutePath());
            if (!Files.isRegularFile(candidate)) {
                throw new MathwrightLoadException(
                        "Mathwright native library from environment " + ENV + " does not exist: "
                                + candidate.toAbsolutePath() + " (platform " + platform + ")",
                        searched,
                        platform,
                        null);
            }
            return new ResolvedLibrary(candidate.toAbsolutePath(), false, List.copyOf(searched), platform);
        }

        String resource = classpathResource();
        searched.add("classpath:" + resource);
        ClassLoader context = Thread.currentThread().getContextClassLoader();
        java.net.URL url = context == null ? null : context.getResource(resource);
        if (url == null) {
            url = NativeLibraryLoader.class.getClassLoader().getResource(resource);
        }
        if (url == null) {
            throw new MathwrightLoadException(
                    "Mathwright native library is not configured and classpath resource "
                            + resource + " was not found for platform " + platform
                            + ". Set " + PROPERTY + " or " + ENV + ".",
                    searched,
                    platform,
                    null);
        }
        try {
            Path temp = Files.createTempFile("mathwright-ffi-", "-" + library);
            temp.toFile().deleteOnExit();
            try (InputStream stream = url.openStream()) {
                Files.copy(stream, temp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            }
            return new ResolvedLibrary(temp, true, List.copyOf(searched), platform);
        } catch (IOException error) {
            throw new MathwrightLoadException(
                    "Failed to extract Mathwright native library from classpath resource "
                            + resource + " for platform " + platform + ": " + error.getMessage(),
                    searched,
                    platform,
                    error);
        }
    }
}
