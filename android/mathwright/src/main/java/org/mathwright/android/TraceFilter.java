package org.mathwright.android;

/** Optional detail filter for editor trace output. */
public record TraceFilter(boolean includeItems, boolean includeTextRuns) {
    /** Includes per-item bounds and text runs. */
    public static final TraceFilter DEFAULT = new TraceFilter(true, true);

    /** Returns a filter with the item bounds array toggled. */
    public TraceFilter withIncludeItems(boolean value) {
        return new TraceFilter(value, includeTextRuns);
    }

    /** Returns a filter with text runs toggled. */
    public TraceFilter withIncludeTextRuns(boolean value) {
        return new TraceFilter(includeItems, value);
    }
}
