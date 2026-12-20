package org.mathwright.android;

import java.util.Objects;

/** Straight RGBA raster result with positive dimensions and exact byte count. */
public record RgbaImage(int width, int height, byte[] rgba) {
    public RgbaImage {
        if (width <= 0 || height <= 0) {
            throw new IllegalArgumentException("dimensions must be positive");
        }
        Objects.requireNonNull(rgba, "rgba");
        long expected = (long) width * (long) height * 4L;
        if (expected > Integer.MAX_VALUE) {
            throw new IllegalArgumentException(
                    "image dimensions exceed the Java array size limit: " + width + "x" + height);
        }
        if (rgba.length != (int) expected) {
            throw new IllegalArgumentException(
                    "rgba length must be " + expected + " for " + width + "x" + height
                            + ", got " + rgba.length);
        }
        rgba = rgba.clone();
    }

    /** Returns a defensive copy of the straight RGBA bytes. */
    @Override
    public byte[] rgba() {
        return rgba.clone();
    }
}
