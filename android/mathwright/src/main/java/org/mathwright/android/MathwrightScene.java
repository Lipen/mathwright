package org.mathwright.android;

import java.util.Objects;

/** Owned native Scene handle with immutable geometry, trace and rendering methods. */
public final class MathwrightScene implements AutoCloseable {
    private long handle;
    private final String source;
    private boolean closed;

    private MathwrightScene(long handle, String source) {
        if (handle == 0L) {
            throw new IllegalArgumentException("scene handle must be non-zero");
        }
        this.handle = handle;
        this.source = source;
    }

    static MathwrightScene adopt(long handle, String source) {
        return new MathwrightScene(handle, source);
    }

    private void ensureOpen() {
        if (closed) {
            throw new IllegalStateException("MathwrightScene is closed");
        }
    }

    /** Returns the original source text when the scene was laid out from text, or null. */
    public String source() {
        return source;
    }

    /** Returns width, ascent and descent in em. */
    public synchronized SceneMetrics metrics() throws MathwrightException {
        ensureOpen();
        long current = handle;
        double[] values = NativeErrors.call(() -> NativeBridge.sceneMetrics(current));
        if (values.length != 3) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native scene metrics width mismatch");
        }
        return new SceneMetrics(values[0], values[1], values[2]);
    }

    /** Returns the number of paint items in the Scene. */
    public synchronized long itemCount() throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneItemCount(current));
    }

    /** Serializes the Scene to postcard or JSON. */
    public synchronized byte[] serialize(SceneFormat format) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneSerialize(current, format.code()));
    }

    /** Returns warnings attached to this laid-out scene as JSON. */
    public synchronized String warningsJson() throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneWarningsJson(current));
    }

    /** Returns the compact {@code trace/1} editor trace with default filter. */
    public String traceJson() throws MathwrightException {
        return traceJson(TraceFilter.DEFAULT);
    }

    /** Returns the compact {@code trace/1} editor trace with an explicit filter. */
    public synchronized String traceJson(TraceFilter filter) throws MathwrightException {
        Objects.requireNonNull(filter, "filter");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneTraceJson(
                current,
                filter.includeItems(),
                filter.includeTextRuns()));
    }

    /** Hit-tests a scene-space point in em with y pointing up. */
    public synchronized HitTestResult hitTest(double x, double y) throws MathwrightException {
        ensureOpen();
        long current = handle;
        long[] values = NativeErrors.call(() -> NativeBridge.sceneHitTest(current, x, y));
        if (values.length != 3) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native hit-test result width mismatch");
        }
        long blockId = values[0];
        if (blockId == HitTestResult.MISS_BLOCK_ID) {
            return HitTestResult.miss();
        }
        ByteSpan byteSpan = values[1] >= 0 && values[2] >= values[1]
                ? new ByteSpan(values[1], values[2])
                : null;
        Long offset = null;
        Long span = null;
        if (byteSpan != null) {
            long[] utf16 = SourceSpans.utf16Span(source, byteSpan.start(), byteSpan.end());
            if (utf16 != null) {
                offset = utf16[0];
                span = utf16[1];
            } else {
                offset = byteSpan.start();
                span = byteSpan.length();
            }
        }
        return new HitTestResult(true, blockId, offset, span, byteSpan);
    }

    /**
     * Returns highlight rectangles for a UTF-16 source range in the original source text.
     */
    public synchronized String selectionRects(long offset, long span) throws MathwrightException {
        ensureOpen();
        if (source == null) {
            throw new IllegalStateException("selectionRects requires a scene laid out from source text");
        }
        if (offset < 0 || span < 0) {
            throw new IllegalArgumentException("selection offset and span must be non-negative");
        }
        long[] byteSpan = SourceSpans.utf8Span(source, offset, span);
        if (byteSpan == null) {
            throw new IllegalArgumentException("selection range is out of bounds");
        }
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneSelectionRects(
                current,
                byteSpan[0],
                byteSpan[1]));
    }

    /** Renders the Scene to SVG with default currentColor options. */
    public String renderSvg() throws MathwrightException {
        return renderSvg(SvgOptions.DEFAULT);
    }

    /** Renders the Scene to SVG with explicit SVG options. */
    public String renderSvg(SvgOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        return renderSvg(options.toRenderOptions());
    }

    /** Renders the Scene to SVG with general render options. */
    public synchronized String renderSvg(RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        Viewport viewport = options.viewport();
        int background = options.background() == null ? 0 : options.background();
        return NativeErrors.call(() -> NativeBridge.renderSvg(
                current,
                options.pxPerEm(),
                options.rgbaColor(),
                options.colorMode().code(),
                background,
                options.hasBackground(),
                options.precisionDigits(),
                options.includeTitleTex(),
                options.roleImgAria(),
                viewport != null,
                viewport == null ? 0.0 : viewport.x(),
                viewport == null ? 0.0 : viewport.y(),
                viewport == null ? 0.0 : viewport.width(),
                viewport == null ? 0.0 : viewport.height()));
    }

    /** Renders the Scene to straight RGBA pixels with default resolved options. */
    public RgbaImage renderRgba() throws MathwrightException {
        return renderRgba(RgbaOptions.DEFAULT);
    }

    /** Renders the Scene to straight RGBA pixels with explicit raster options. */
    public RgbaImage renderRgba(RgbaOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        return renderRgba(options.toRenderOptions());
    }

    /** Renders the Scene to straight RGBA pixels with general render options. */
    public synchronized RgbaImage renderRgba(RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        Viewport viewport = options.viewport();
        int background = options.background() == null ? 0 : options.background();
        int[] metadata = new int[6];
        byte[] pixels = NativeErrors.call(() -> NativeBridge.renderRgba(
                current,
                options.pxPerEm(),
                options.rgbaColor(),
                options.colorMode().code(),
                background,
                options.hasBackground(),
                options.precisionDigits(),
                options.premultiplied(),
                options.widthPx(),
                options.heightPx(),
                options.includeTitleTex(),
                options.roleImgAria(),
                viewport != null,
                viewport == null ? 0.0 : viewport.x(),
                viewport == null ? 0.0 : viewport.y(),
                viewport == null ? 0.0 : viewport.width(),
                viewport == null ? 0.0 : viewport.height(),
                metadata));
        return new RgbaImage(
                metadata[0],
                metadata[1],
                metadata[2],
                metadata[3],
                metadata[4],
                metadata[5] != 0,
                pixels);
    }

    /** Converts the Scene to JSON draw commands with default options. */
    public String toCommands() throws MathwrightException {
        return toCommands(DrawOptions.DEFAULT);
    }

    /** Converts the Scene to JSON draw commands with explicit draw options. */
    public synchronized String toCommands(DrawOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        Viewport viewport = options.viewport();
        return NativeErrors.call(() -> NativeBridge.sceneToCommands(
                current,
                options.pxPerEm(),
                options.units().code(),
                options.paint().code(),
                options.rgbaColor(),
                options.precisionDigits(),
                options.cull(),
                viewport != null,
                viewport == null ? 0.0 : viewport.x(),
                viewport == null ? 0.0 : viewport.y(),
                viewport == null ? 0.0 : viewport.width(),
                viewport == null ? 0.0 : viewport.height()));
    }

    /** Releases the native Scene handle. Repeated calls are safe. */
    @Override
    public synchronized void close() {
        if (closed) {
            return;
        }
        closed = true;
        long current = handle;
        handle = 0L;
        NativeBridge.destroyScene(current);
    }
}
