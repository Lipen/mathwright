package org.mathwright.android;

/** Half-open UTF-8 byte span in the original source. */
public record ByteSpan(long start, long end) {
    public ByteSpan {
        if (start < 0 || end < start) {
            throw new IllegalArgumentException("byte span must be non-negative with start <= end");
        }
    }

    /** Returns the byte length of the span. */
    public long length() {
        return end - start;
    }
}
