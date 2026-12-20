package org.mathwright.android;

/** Scene serialization format. */
public enum SceneFormat {
    /** Compact postcard binary format. */
    POSTCARD(0),
    /** JSON scene representation. */
    JSON(1);

    private final int code;

    SceneFormat(int code) {
        this.code = code;
    }

    /** Returns the numeric C ABI format code. */
    public int code() {
        return code;
    }
}
