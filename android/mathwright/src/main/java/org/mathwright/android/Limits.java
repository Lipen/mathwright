package org.mathwright.android;

/** Active resource limits mirrored from the C ABI. */
public record Limits(
        long maxInputBytes,
        long maxSceneItems,
        long maxRecursionDepth,
        long maxDepth,
        long maxNodes,
        long maxSourceMapEntries,
        long maxFonts,
        long maxFontBytes,
        long maxGridRows,
        long maxGridColumns,
        long maxOutputBytes,
        long maxAssemblyExtenders,
        long maxDimensionPx,
        long maxPixels,
        long maxFontSizePx,
        long maxCacheEntries) {

    public Limits {
        if (maxInputBytes < 0
                || maxSceneItems < 0
                || maxRecursionDepth < 0
                || maxDepth < 0
                || maxNodes < 0
                || maxSourceMapEntries < 0
                || maxFonts < 0
                || maxFontBytes < 0
                || maxGridRows < 0
                || maxGridColumns < 0
                || maxOutputBytes < 0
                || maxAssemblyExtenders < 0
                || maxDimensionPx < 0
                || maxPixels < 0
                || maxFontSizePx < 0
                || maxCacheEntries < 0) {
            throw new IllegalArgumentException("limits must be non-negative");
        }
    }

    /** Returns a copy with a new input byte limit. */
    public Limits withMaxInputBytes(long value) {
        return new Limits(
                value,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                maxFontBytes,
                maxGridRows,
                maxGridColumns,
                maxOutputBytes,
                maxAssemblyExtenders,
                maxDimensionPx,
                maxPixels,
                maxFontSizePx,
                maxCacheEntries);
    }

    /** Returns a copy with a new font byte limit. */
    public Limits withMaxFontBytes(long value) {
        return new Limits(
                maxInputBytes,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                value,
                maxGridRows,
                maxGridColumns,
                maxOutputBytes,
                maxAssemblyExtenders,
                maxDimensionPx,
                maxPixels,
                maxFontSizePx,
                maxCacheEntries);
    }

    /** Returns a copy with a new raster pixel limit. */
    public Limits withMaxPixels(long value) {
        return new Limits(
                maxInputBytes,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                maxFontBytes,
                maxGridRows,
                maxGridColumns,
                maxOutputBytes,
                maxAssemblyExtenders,
                maxDimensionPx,
                value,
                maxFontSizePx,
                maxCacheEntries);
    }

    /** Returns a copy with a new raster dimension limit. */
    public Limits withMaxDimensionPx(long value) {
        return new Limits(
                maxInputBytes,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                maxFontBytes,
                maxGridRows,
                maxGridColumns,
                maxOutputBytes,
                maxAssemblyExtenders,
                value,
                maxPixels,
                maxFontSizePx,
                maxCacheEntries);
    }

    /** Returns a copy with a new serialized output byte limit. */
    public Limits withMaxOutputBytes(long value) {
        return new Limits(
                maxInputBytes,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                maxFontBytes,
                maxGridRows,
                maxGridColumns,
                value,
                maxAssemblyExtenders,
                maxDimensionPx,
                maxPixels,
                maxFontSizePx,
                maxCacheEntries);
    }

    /** Returns a copy with a new layout cache limit. */
    public Limits withMaxCacheEntries(long value) {
        return new Limits(
                maxInputBytes,
                maxSceneItems,
                maxRecursionDepth,
                maxDepth,
                maxNodes,
                maxSourceMapEntries,
                maxFonts,
                maxFontBytes,
                maxGridRows,
                maxGridColumns,
                maxOutputBytes,
                maxAssemblyExtenders,
                maxDimensionPx,
                maxPixels,
                maxFontSizePx,
                value);
    }
}
