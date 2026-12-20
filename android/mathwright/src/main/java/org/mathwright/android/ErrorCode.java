package org.mathwright.android;

/** Stable Mathwright status codes shared with the C ABI. */
public enum ErrorCode {
    OK(0, "ok", "host"),
    INVALID_ARGUMENT(1, "invalid_argument", "host"),
    PARSE(2, "parse", "input"),
    UNSUPPORTED(3, "unsupported", "input"),
    MISSING_GLYPH(4, "missing_glyph", "font"),
    FONT(5, "font", "font"),
    RESOURCE_LIMIT(6, "resource_limit", null),
    SCENE(7, "scene", "scene"),
    RENDER(8, "render", "render"),
    INTERNAL(9, "internal", "host"),
    IR(10, "ir", "ir"),
    FRONTEND(11, "frontend", "input");

    private final int code;
    private final String kind;
    private final String stage;

    ErrorCode(int code, String kind, String stage) {
        this.code = code;
        this.kind = kind;
        this.stage = stage;
    }

    /** Returns the numeric C ABI status code. */
    public int code() {
        return code;
    }

    /** Returns the stable machine-readable error kind. */
    public String kind() {
        return kind;
    }

    /** Returns the processing stage when it can be derived from the status code. */
    public String stage() {
        return stage;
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
