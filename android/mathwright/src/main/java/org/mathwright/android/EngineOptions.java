package org.mathwright.android;

/** Engine construction options mapped to the C ABI engine options. */
public record EngineOptions(int maxCacheEntries, boolean autoDefaultFonts) {
    /** Default engine options. */
    public static final EngineOptions DEFAULT = new EngineOptions(0, false);

    /** Creates options with explicit defaults and no automatic font selection. */
    public EngineOptions(int maxCacheEntries) {
        this(maxCacheEntries, false);
    }

    public EngineOptions {
        if (maxCacheEntries < 0) {
            throw new IllegalArgumentException("maxCacheEntries must be non-negative");
        }
    }

    /** Returns options selecting the first registered math and text fonts. */
    public EngineOptions withAutoDefaultFonts(boolean value) {
        return new EngineOptions(maxCacheEntries, value);
    }
}
