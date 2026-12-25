package org.mathwright.android;

/** Straight RGBA raster result with pixel metadata. */
public record RgbaImage(
        int width,
        int height,
        int rowStride,
        int pixelFormat,
        int colorSpace,
        boolean premultiplied,
        byte[] rgba) {
    /** Straight RGBA8 pixel format code shared with the C ABI. */
    public static final int PIXEL_FORMAT_RGBA8 = 1;
    /** sRGB color space code shared with the C ABI. */
    public static final int COLOR_SPACE_SRGB = 1;

    public RgbaImage {
        if (width < 0 || height < 0) {
            throw new IllegalArgumentException("dimensions must be non-negative");
        }
        if (rowStride < width * 4) {
            throw new IllegalArgumentException("rowStride is smaller than width * 4");
        }
        if (rgba == null) {
            throw new NullPointerException("rgba");
        }
        long expected = (long) rowStride * height;
        if (rgba.length != expected) {
            throw new IllegalArgumentException(
                    "rgba length must be " + expected + ", got " + rgba.length);
        }
        rgba = rgba.clone();
    }

    /** Returns a defensive copy of the straight RGBA bytes. */
    @Override
    public byte[] rgba() {
        return rgba.clone();
    }
}
