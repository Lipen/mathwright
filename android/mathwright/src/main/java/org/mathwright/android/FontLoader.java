package org.mathwright.android;

import android.content.res.AssetManager;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.Objects;

/** Reads math font bytes from Android assets, files or explicit paths. */
public final class FontLoader {
    private static final int BUFFER_SIZE = 8192;

    private FontLoader() {
    }

    /** Reads a font from an application asset. */
    public static byte[] readAsset(AssetManager assets, String assetPath) throws IOException {
        Objects.requireNonNull(assets, "assets");
        Objects.requireNonNull(assetPath, "assetPath");
        try (InputStream input = assets.open(assetPath)) {
            return readAll(input);
        }
    }

    /** Reads a font from a file accessible to the application. */
    public static byte[] readFile(File file) throws IOException {
        Objects.requireNonNull(file, "file");
        try (InputStream input = new FileInputStream(file)) {
            return readAll(input);
        }
    }

    /** Reads a font from a filesystem path accessible to the application. */
    public static byte[] readPath(String path) throws IOException {
        Objects.requireNonNull(path, "path");
        return readFile(new File(path));
    }

    private static byte[] readAll(InputStream input) throws IOException {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        byte[] buffer = new byte[BUFFER_SIZE];
        int read;
        while ((read = input.read(buffer)) != -1) {
            output.write(buffer, 0, read);
        }
        return output.toByteArray();
    }
}
