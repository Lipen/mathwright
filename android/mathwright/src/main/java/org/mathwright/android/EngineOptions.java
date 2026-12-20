package org.mathwright.android;

/** Engine construction options mapped to the C ABI engine options. */
public record EngineOptions(int maxCacheEntries) {
    /** Default engine options. */
    public static final EngineOptions DEFAULT = new EngineOptions(0);

    public EngineOptions {
        if (maxCacheEntries < 0) {
            throw new IllegalArgumentException("maxCacheEntries must be non-negative");
        }
    }
}
