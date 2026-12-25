package org.mathwright.android;

/** Coordinate units for {@code draw-commands/1}. */
public enum DrawUnits {
    /** Device pixels at {@code pxPerEm}. */
    PX(0, "px"),
    /** Root em units. */
    EM(1, "em");

    private final int code;
    private final String wireName;

    DrawUnits(int code, String wireName) {
        this.code = code;
        this.wireName = wireName;
    }

    /** Returns the numeric C ABI units code. */
    public int code() {
        return code;
    }

    /** Returns the wire schema name. */
    public String wireName() {
        return wireName;
    }
}
