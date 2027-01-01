package org.mathwright.android;

/** Horizontal alignment of wrapped display lines. */
public enum WrapAlign {
    /** Center every visual line inside the widest line. */
    CENTER(0),
    /** Place every visual line at the left edge. */
    LEFT(1);

    private final int wireValue;

    WrapAlign(int wireValue) {
        this.wireValue = wireValue;
    }

    /** Numeric value passed to the native request options. */
    public int wireValue() {
        return wireValue;
    }
}
