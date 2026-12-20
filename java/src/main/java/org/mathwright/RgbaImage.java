package org.mathwright;

/** Straight RGBA raster result. */
public record RgbaImage(int width, int height, byte[] rgba) {
    public RgbaImage {
        if (width < 0 || height < 0) {
            throw new IllegalArgumentException("dimensions must be non-negative");
        }
        if (rgba == null) {
            throw new NullPointerException("rgba");
        }
        rgba = rgba.clone();
    }

    /** Returns a defensive copy of the straight RGBA bytes. */
    @Override
    public byte[] rgba() {
        return rgba.clone();
    }
}
