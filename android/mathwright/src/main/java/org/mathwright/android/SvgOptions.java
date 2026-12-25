package org.mathwright.android;

/** Immutable SVG render options. */
public final class SvgOptions {
    /** Default SVG options: 1 px per em, currentColor and title/ARIA markup enabled. */
    public static final SvgOptions DEFAULT =
            new SvgOptions(1.0, 0x000000FF, ColorMode.CURRENT_COLOR, null, 3, true, true);

    private final double pxPerEm;
    private final int rgbaColor;
    private final ColorMode colorMode;
    private final Integer background;
    private final int precisionDigits;
    private final boolean includeTitleTex;
    private final boolean roleImgAria;

    /** Creates SVG options with currentColor and three precision digits. */
    public SvgOptions(double pxPerEm, int rgbaColor) {
        this(pxPerEm, rgbaColor, ColorMode.CURRENT_COLOR, null, 3, true, true);
    }

    /** Creates fully specified SVG options. */
    public SvgOptions(
            double pxPerEm,
            int rgbaColor,
            ColorMode colorMode,
            Integer background,
            int precisionDigits,
            boolean includeTitleTex,
            boolean roleImgAria) {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (colorMode == null) {
            throw new NullPointerException("colorMode");
        }
        if (precisionDigits < 0) {
            throw new IllegalArgumentException("precisionDigits must be non-negative");
        }
        this.pxPerEm = pxPerEm;
        this.rgbaColor = rgbaColor;
        this.colorMode = colorMode;
        this.background = background;
        this.precisionDigits = precisionDigits;
        this.includeTitleTex = includeTitleTex;
        this.roleImgAria = roleImgAria;
    }

    public double pxPerEm() {
        return pxPerEm;
    }

    public int rgbaColor() {
        return rgbaColor;
    }

    public ColorMode colorMode() {
        return colorMode;
    }

    public Integer background() {
        return background;
    }

    public int precisionDigits() {
        return precisionDigits;
    }

    public boolean includeTitleTex() {
        return includeTitleTex;
    }

    public boolean roleImgAria() {
        return roleImgAria;
    }

    public SvgOptions withPxPerEm(double value) {
        return new SvgOptions(value, rgbaColor, colorMode, background, precisionDigits,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withRgbaColor(int value) {
        return new SvgOptions(pxPerEm, value, colorMode, background, precisionDigits,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withColorMode(ColorMode value) {
        return new SvgOptions(pxPerEm, rgbaColor, value, background, precisionDigits,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withBackground(int value) {
        return new SvgOptions(pxPerEm, rgbaColor, colorMode, value, precisionDigits,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withoutBackground() {
        return new SvgOptions(pxPerEm, rgbaColor, colorMode, null, precisionDigits,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withPrecisionDigits(int value) {
        return new SvgOptions(pxPerEm, rgbaColor, colorMode, background, value,
                includeTitleTex, roleImgAria);
    }

    public SvgOptions withIncludeTitleTex(boolean value) {
        return new SvgOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                value, roleImgAria);
    }

    public SvgOptions withRoleImgAria(boolean value) {
        return new SvgOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                includeTitleTex, value);
    }

    /** Converts these options to general render options. */
    public RenderOptions toRenderOptions() {
        return new RenderOptions(pxPerEm, rgbaColor, colorMode, background, precisionDigits,
                0, 0, false, includeTitleTex, roleImgAria, null);
    }
}
