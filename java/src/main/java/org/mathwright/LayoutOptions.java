package org.mathwright;

/** Layout options for a TeX formula. */
public record LayoutOptions(boolean display) {
    /** Default inline layout options. */
    public static final LayoutOptions DEFAULT = new LayoutOptions(false);

    /** Display-style layout options. */
    public static final LayoutOptions DISPLAY = new LayoutOptions(true);

    public LayoutOptions {
        // Display is a boolean flag; no validation is required.
    }
}
