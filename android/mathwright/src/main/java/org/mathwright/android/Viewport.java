package org.mathwright.android;

/** Pixel viewport rectangle with the origin at the scene top-left. */
public record Viewport(double x, double y, double width, double height) {
    public Viewport {
        if (!(Double.isFinite(x)
                && Double.isFinite(y)
                && Double.isFinite(width)
                && Double.isFinite(height)
                && width > 0.0
                && height > 0.0)) {
            throw new IllegalArgumentException("viewport must be finite with positive size");
        }
    }
}
