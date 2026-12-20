package org.mathwright.android;

/** Immutable render options mapped to the C ABI render options. */
public record RenderOptions(double pxPerEm, int rgbaColor) {
    /** Default render options: 1 pixel per em and opaque black. */
    public static final RenderOptions DEFAULT = new RenderOptions(1.0, 0x000000FF);

    /** Returns options with a new scale. */
    public RenderOptions withPxPerEm(double value) {
        return new RenderOptions(value, rgbaColor);
    }

    /** Returns options with a new {@code 0xRRGGBBAA} default color. */
    public RenderOptions withRgbaColor(int value) {
        return new RenderOptions(pxPerEm, value);
    }
}
