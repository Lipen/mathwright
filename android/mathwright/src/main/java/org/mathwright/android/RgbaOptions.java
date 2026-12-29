package org.mathwright.android;

/** Immutable RGBA raster render options. */
public final class RgbaOptions {
    /** Default RGBA options: 1 px per em and opaque black resolved color. */
    public static final RgbaOptions DEFAULT = new RgbaOptions(1.0, 0x000000FF, 0, 0, false, null);

    private final double pxPerEm;
    private final int rgbaColor;
    private final int widthPx;
    private final int heightPx;
    private final boolean premultiplied;
    private final Integer background;

    /** Creates RGBA options with natural size, straight alpha and a {@code 0xRRGGBBAA} color. */
    public RgbaOptions(double pxPerEm, int rgbaColor) {
        this(pxPerEm, rgbaColor, 0, 0, false, null);
    }

    /** Creates fully specified RGBA options. */
    public RgbaOptions(
            double pxPerEm,
            int rgbaColor,
            int widthPx,
            int heightPx,
            boolean premultiplied,
            Integer background) {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (widthPx < 0 || heightPx < 0) {
            throw new IllegalArgumentException("raster dimensions must be non-negative");
        }
        this.pxPerEm = pxPerEm;
        this.rgbaColor = rgbaColor;
        this.widthPx = widthPx;
        this.heightPx = heightPx;
        this.premultiplied = premultiplied;
        this.background = background;
    }

    public double pxPerEm() {
        return pxPerEm;
    }

    /** Returns the resolved color as {@code 0xRRGGBBAA}. */
    public int rgbaColor() {
        return rgbaColor;
    }

    public int widthPx() {
        return widthPx;
    }

    public int heightPx() {
        return heightPx;
    }

    public boolean premultiplied() {
        return premultiplied;
    }

    public Integer background() {
        return background;
    }

    public RgbaOptions withPxPerEm(double value) {
        return new RgbaOptions(value, rgbaColor, widthPx, heightPx, premultiplied, background);
    }

    public RgbaOptions withRgbaColor(int value) {
        return new RgbaOptions(pxPerEm, value, widthPx, heightPx, premultiplied, background);
    }

    public RgbaOptions withSize(int width, int height) {
        return new RgbaOptions(pxPerEm, rgbaColor, width, height, premultiplied, background);
    }

    public RgbaOptions withPremultiplied(boolean value) {
        return new RgbaOptions(pxPerEm, rgbaColor, widthPx, heightPx, value, background);
    }

    public RgbaOptions withBackground(int value) {
        return new RgbaOptions(pxPerEm, rgbaColor, widthPx, heightPx, premultiplied, value);
    }

    public RgbaOptions withoutBackground() {
        return new RgbaOptions(pxPerEm, rgbaColor, widthPx, heightPx, premultiplied, null);
    }

    /** Converts these options to general render options with resolved color. */
    public RenderOptions toRenderOptions() {
        return new RenderOptions(pxPerEm, rgbaColor, ColorMode.RESOLVED, background, 3,
                widthPx, heightPx, premultiplied, true, true, null);
    }
}
