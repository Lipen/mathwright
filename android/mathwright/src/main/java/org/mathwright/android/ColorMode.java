package org.mathwright.android;

/** Render color mode shared with the C ABI. */
public enum ColorMode {
    /** Use the resolved default color. */
    RESOLVED(0, "resolved"),
    /** Use CSS {@code currentColor} for default paint. */
    CURRENT_COLOR(1, "currentColor");

    private final int code;
    private final String wireName;

    ColorMode(int code, String wireName) {
        this.code = code;
        this.wireName = wireName;
    }

    /** Returns the numeric C ABI color mode code. */
    public int code() {
        return code;
    }

    /** Returns the wire schema name. */
    public String wireName() {
        return wireName;
    }
}
