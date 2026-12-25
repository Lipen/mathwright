package org.mathwright.android;

/** Immutable options for {@code draw-commands/1}. */
public final class DrawOptions {
    /** Default pixel, resolved-color commands with six fractional digits and no culling. */
    public static final DrawOptions DEFAULT = new DrawOptions(
            1.0,
            0x000000FF,
            DrawUnits.PX,
            DrawPaint.RESOLVED,
            6,
            false,
            null);

    private final double pxPerEm;
    private final int rgbaColor;
    private final DrawUnits units;
    private final DrawPaint paint;
    private final int precisionDigits;
    private final boolean cull;
    private final Viewport viewport;

    /** Creates options with pixel units, resolved paint and six fractional digits. */
    public DrawOptions(double pxPerEm, int rgbaColor) {
        this(pxPerEm, rgbaColor, DrawUnits.PX, DrawPaint.RESOLVED, 6, false, null);
    }

    /** Creates fully specified draw options. */
    public DrawOptions(
            double pxPerEm,
            int rgbaColor,
            DrawUnits units,
            DrawPaint paint,
            int precisionDigits,
            boolean cull,
            Viewport viewport) {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (units == null) {
            throw new NullPointerException("units");
        }
        if (paint == null) {
            throw new NullPointerException("paint");
        }
        if (precisionDigits < 0) {
            throw new IllegalArgumentException("precisionDigits must be non-negative");
        }
        this.pxPerEm = pxPerEm;
        this.rgbaColor = rgbaColor;
        this.units = units;
        this.paint = paint;
        this.precisionDigits = precisionDigits;
        this.cull = cull;
        this.viewport = viewport;
    }

    public double pxPerEm() {
        return pxPerEm;
    }

    public int rgbaColor() {
        return rgbaColor;
    }

    public DrawUnits units() {
        return units;
    }

    public DrawPaint paint() {
        return paint;
    }

    public int precisionDigits() {
        return precisionDigits;
    }

    public boolean cull() {
        return cull;
    }

    public Viewport viewport() {
        return viewport;
    }

    public DrawOptions withPxPerEm(double value) {
        return new DrawOptions(value, rgbaColor, units, paint, precisionDigits, cull, viewport);
    }

    public DrawOptions withRgbaColor(int value) {
        return new DrawOptions(pxPerEm, value, units, paint, precisionDigits, cull, viewport);
    }

    public DrawOptions withUnits(DrawUnits value) {
        return new DrawOptions(pxPerEm, rgbaColor, value, paint, precisionDigits, cull, viewport);
    }

    public DrawOptions withPaint(DrawPaint value) {
        return new DrawOptions(pxPerEm, rgbaColor, units, value, precisionDigits, cull, viewport);
    }

    public DrawOptions withPrecisionDigits(int value) {
        return new DrawOptions(pxPerEm, rgbaColor, units, paint, value, cull, viewport);
    }

    public DrawOptions withCull(boolean value) {
        return new DrawOptions(pxPerEm, rgbaColor, units, paint, precisionDigits, value, viewport);
    }

    public DrawOptions withViewport(Viewport value) {
        return new DrawOptions(pxPerEm, rgbaColor, units, paint, precisionDigits, cull, value);
    }

    public DrawOptions withViewport(double x, double y, double width, double height) {
        return withViewport(new Viewport(x, y, width, height));
    }
}
