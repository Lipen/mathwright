package org.mathwright.android;

/** Immutable render options mapped to the C ABI render options. */
public final class RenderOptions {
    /** Default render options matching the C ABI init: currentColor, title and ARIA enabled. */
    public static final RenderOptions DEFAULT = new RenderOptions(
            1.0,
            0x000000FF,
            ColorMode.CURRENT_COLOR,
            null,
            3,
            0,
            0,
            false,
            true,
            true,
            null);

    private final double pxPerEm;
    private final int rgbaColor;
    private final ColorMode colorMode;
    private final Integer background;
    private final int precisionDigits;
    private final int widthPx;
    private final int heightPx;
    private final boolean premultiplied;
    private final boolean includeTitleTex;
    private final boolean roleImgAria;
    private final Viewport viewport;

    /** Creates options with resolved default color and no background or viewport. */
    public RenderOptions(double pxPerEm, int rgbaColor) {
        this(pxPerEm, rgbaColor, ColorMode.RESOLVED, null, 3, 0, 0, false, true, true, null);
    }

    /** Creates fully specified render options. */
    public RenderOptions(
            double pxPerEm,
            int rgbaColor,
            ColorMode colorMode,
            Integer background,
            int precisionDigits,
            int widthPx,
            int heightPx,
            boolean premultiplied,
            boolean includeTitleTex,
            boolean roleImgAria,
            Viewport viewport) {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (colorMode == null) {
            throw new NullPointerException("colorMode");
        }
        if (precisionDigits < 0) {
            throw new IllegalArgumentException("precisionDigits must be non-negative");
        }
        if (widthPx < 0 || heightPx < 0) {
            throw new IllegalArgumentException("raster dimensions must be non-negative");
        }
        this.pxPerEm = pxPerEm;
        this.rgbaColor = rgbaColor;
        this.colorMode = colorMode;
        this.background = background;
        this.precisionDigits = precisionDigits;
        this.widthPx = widthPx;
        this.heightPx = heightPx;
        this.premultiplied = premultiplied;
        this.includeTitleTex = includeTitleTex;
        this.roleImgAria = roleImgAria;
        this.viewport = viewport;
    }

    public double pxPerEm() {
        return pxPerEm;
    }

    /** Returns the resolved color as {@code 0xRRGGBBAA}. */
    public int rgbaColor() {
        return rgbaColor;
    }

    public ColorMode colorMode() {
        return colorMode;
    }

    /** Returns the background color as {@code 0xRRGGBBAA}, or null when transparent. */
    public Integer background() {
        return background;
    }

    public boolean hasBackground() {
        return background != null;
    }

    public int precisionDigits() {
        return precisionDigits;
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

    public boolean includeTitleTex() {
        return includeTitleTex;
    }

    public boolean roleImgAria() {
        return roleImgAria;
    }

    public Viewport viewport() {
        return viewport;
    }

    public boolean hasViewport() {
        return viewport != null;
    }

    public RenderOptions withPxPerEm(double value) {
        return new RenderOptions(value, rgbaColor, colorMode, background, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withRgbaColor(int value) {
        return new RenderOptions(pxPerEm, value, colorMode, background, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withColorMode(ColorMode value) {
        return new RenderOptions(pxPerEm, rgbaColor, value, background, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withBackground(int value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, value, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withoutBackground() {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, null, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withPrecisionDigits(int value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, value,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withRasterSize(int width, int height) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                width, height, premultiplied, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withPremultiplied(boolean value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                widthPx, heightPx, value, includeTitleTex, roleImgAria, viewport);
    }

    public RenderOptions withIncludeTitleTex(boolean value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                widthPx, heightPx, premultiplied, value, roleImgAria, viewport);
    }

    public RenderOptions withRoleImgAria(boolean value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, value, viewport);
    }

    public RenderOptions withViewport(Viewport value) {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                widthPx, heightPx, premultiplied, includeTitleTex, roleImgAria, value);
    }

    public RenderOptions withViewport(double x, double y, double width, double height) {
        return withViewport(new Viewport(x, y, width, height));
    }

    public RenderOptions withoutViewport() {
        return withViewport(null);
    }
}
