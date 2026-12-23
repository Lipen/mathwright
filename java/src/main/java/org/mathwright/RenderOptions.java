package org.mathwright;

/** Immutable render options mapped to the C ABI render options. */
public record RenderOptions(
        double pxPerEm,
        int rgbaColor,
        boolean hasViewport,
        double viewportX,
        double viewportY,
        double viewportWidth,
        double viewportHeight) {
    /** Default render options: 1 pixel per em and opaque black. */
    public static final RenderOptions DEFAULT = new RenderOptions(1.0, 0x000000FF);

    /** Creates options without a viewport clip. */
    public RenderOptions(double pxPerEm, int rgbaColor) {
        this(pxPerEm, rgbaColor, false, 0.0, 0.0, 0.0, 0.0);
    }

    public RenderOptions {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (hasViewport && !(Double.isFinite(viewportX)
                && Double.isFinite(viewportY)
                && Double.isFinite(viewportWidth)
                && Double.isFinite(viewportHeight)
                && viewportWidth > 0.0
                && viewportHeight > 0.0)) {
            throw new IllegalArgumentException("viewport must be finite with positive size");
        }
    }

    /** Returns options with a new scale. */
    public RenderOptions withPxPerEm(double value) {
        return new RenderOptions(value, rgbaColor, hasViewport, viewportX, viewportY, viewportWidth, viewportHeight);
    }

    /** Returns options with a new 0xRRGGBBAA default color. */
    public RenderOptions withRgbaColor(int value) {
        return new RenderOptions(pxPerEm, value, hasViewport, viewportX, viewportY, viewportWidth, viewportHeight);
    }

    /** Returns options clipped to a pixel viewport rectangle. */
    public RenderOptions withViewport(double x, double y, double width, double height) {
        return new RenderOptions(pxPerEm, rgbaColor, true, x, y, width, height);
    }
}
