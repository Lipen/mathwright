package org.mathwright;

/** Immutable RGBA raster render options. */
public record RgbaOptions(double pxPerEm, int rgbaColor) {
    /** Default RGBA options. */
    public static final RgbaOptions DEFAULT = new RgbaOptions(1.0, 0x000000FF);

    /** Converts these options to generic render options. */
    public RenderOptions toRenderOptions() {
        return new RenderOptions(pxPerEm, rgbaColor);
    }
}
