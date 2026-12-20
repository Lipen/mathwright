package org.mathwright;

/** Immutable SVG render options. */
public record SvgOptions(double pxPerEm, int rgbaColor) {
    /** Default SVG options. */
    public static final SvgOptions DEFAULT = new SvgOptions(1.0, 0x000000FF);

    /** Converts these options to generic render options. */
    public RenderOptions toRenderOptions() {
        return new RenderOptions(pxPerEm, rgbaColor);
    }
}
