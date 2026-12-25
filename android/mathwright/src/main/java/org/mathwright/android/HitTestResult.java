package org.mathwright.android;

/** Result of hit-testing a scene-space point. */
public record HitTestResult(
        boolean hit,
        long blockId,
        Long offset,
        Long span,
        ByteSpan byteSpan) {
    /** Block id returned when the point misses every block. */
    public static final long MISS_BLOCK_ID = 0xFFFF_FFFFL;

    /** Creates a miss result. */
    public static HitTestResult miss() {
        return new HitTestResult(false, MISS_BLOCK_ID, null, null, null);
    }
}
