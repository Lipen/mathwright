package org.mathwright.android;

/** Stable Mathwright status codes shared with the C ABI. */
public enum ErrorCode {
    OK(0, "ok"),
    INVALID_ARGUMENT(1, "invalid_argument"),
    PARSE(2, "parse"),
    UNSUPPORTED(3, "unsupported"),
    MISSING_GLYPH(4, "missing_glyph"),
    FONT(5, "font"),
    RESOURCE_LIMIT(6, "resource_limit"),
    SCENE(7, "scene"),
    RENDER(8, "render"),
    INTERNAL(9, "internal"),
    IR(10, "ir"),
    FRONTEND(11, "frontend"),
    CANCELLED(12, "cancelled"),
    IO(13, "io");

    private final int code;
    private final String kind;

    ErrorCode(int code, String kind) {
        this.code = code;
        this.kind = kind;
    }

    /** Returns the numeric C ABI status code. */
    public int code() {
        return code;
    }

    /** Returns the stable machine-readable error kind. */
    public String kind() {
        return kind;
    }

    /** Maps a non-zero C ABI status code to an error code. */
    public static ErrorCode fromStatus(int status) {
        for (ErrorCode value : values()) {
            if (value.code == status) {
                return value;
            }
        }
        return INTERNAL;
    }
}
