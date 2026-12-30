package org.mathwright.android;

/** Immutable settings for formula image exports. */
public record FormulaExportOptions(Integer backgroundRgba, double pxPerEm, double marginEm) {
    /** White background in {@code 0xRRGGBBAA} form. */
    public static final int WHITE = 0xFFFFFFFF;
    /** Paper background in {@code 0xRRGGBBAA} form. */
    public static final int PAPER = 0xF6F1E7FF;
    /** Default export: white background, 48 pixels per em and half-em margins. */
    public static final FormulaExportOptions DEFAULT = new FormulaExportOptions(WHITE, 48.0, 0.5);

    /** Validates export dimensions and margins. */
    public FormulaExportOptions {
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (!(Double.isFinite(marginEm) && marginEm >= 0.0)) {
            throw new IllegalArgumentException("marginEm must be finite and non-negative");
        }
    }

    /** Returns options with the given {@code 0xRRGGBBAA} background, or null for transparent. */
    public FormulaExportOptions withBackgroundRgba(Integer value) {
        return new FormulaExportOptions(value, pxPerEm, marginEm);
    }

    /** Returns options with a transparent background. */
    public FormulaExportOptions transparent() {
        return withBackgroundRgba(null);
    }

    /** Returns options with another pixel scale. */
    public FormulaExportOptions withPxPerEm(double value) {
        return new FormulaExportOptions(backgroundRgba, value, marginEm);
    }

    /** Returns options with another margin in em units. */
    public FormulaExportOptions withMarginEm(double value) {
        return new FormulaExportOptions(backgroundRgba, pxPerEm, value);
    }
}
