package org.mathwright.android;

/** Paint mode for {@code draw-commands/1}. */
public enum DrawPaint {
    /** Explicit resolved CSS colors. */
    RESOLVED(0, "resolved"),
    /** Default paint uses {@code currentColor}. */
    THEME(1, "theme");

    private final int code;
    private final String wireName;

    DrawPaint(int code, String wireName) {
        this.code = code;
        this.wireName = wireName;
    }

    /** Returns the numeric C ABI paint mode code. */
    public int code() {
        return code;
    }

    /** Returns the wire schema name. */
    public String wireName() {
        return wireName;
    }
}
