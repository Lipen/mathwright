package org.mathwright;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

/** Owned native Scene handle with immutable geometry, trace and rendering methods. */
public final class MathwrightScene implements AutoCloseable {
    private final NativeBinding binding;
    private final MemorySegment handle;
    private final String source;
    private boolean closed;

    private MathwrightScene(NativeBinding binding, MemorySegment handle, String source) {
        this.binding = binding;
        this.handle = handle;
        this.source = source;
    }

    static MathwrightScene adopt(NativeBinding binding, MemorySegment handle, String source) {
        return new MathwrightScene(binding.retain(), handle, source);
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
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment width = arena.allocate(ValueLayout.JAVA_DOUBLE);
            MemorySegment ascent = arena.allocate(ValueLayout.JAVA_DOUBLE);
            MemorySegment descent = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = binding.sceneMetrics(handle, width, ascent, descent);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new SceneMetrics(
                    width.get(ValueLayout.JAVA_DOUBLE, 0),
                    ascent.get(ValueLayout.JAVA_DOUBLE, 0),
                    descent.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /** Returns the number of paint items in the Scene. */
    public synchronized long itemCount() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment count = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sceneItemCount(handle, count);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return count.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Serializes the Scene to postcard or JSON. */
    public synchronized byte[] serialize(SceneFormat format) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sceneSerialize(handle, format, outPtr, outLen);
            return takeBuffer(status, outPtr, outLen);
        }
    }

    /** Returns warnings attached to this laid-out scene as JSON. */
    public synchronized String warningsJson() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            int status = binding.sceneWarningsJson(handle, outBuffer);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
        }
    }

    /** Returns the compact {@code trace/1} editor trace with default filter. */
    public String traceJson() throws MathwrightException {
        return traceJson(TraceFilter.DEFAULT);
    }

    /** Returns the compact {@code trace/1} editor trace with an explicit filter. */
    public synchronized String traceJson(TraceFilter filter) throws MathwrightException {
        Objects.requireNonNull(filter, "filter");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            int status = binding.sceneTraceJson(handle, filter, outBuffer);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
        }
    }

    /** Hit-tests a scene-space point in em with y pointing up. */
    public synchronized HitTestResult hitTest(double x, double y) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment block = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment spanStart = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment spanEnd = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sceneHitTest(handle, x, y, block, spanStart, spanEnd);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            long blockId = Integer.toUnsignedLong(block.get(ValueLayout.JAVA_INT, 0));
            if (blockId == HitTestResult.MISS_BLOCK_ID) {
                return HitTestResult.miss();
            }
            long byteStart = spanStart.get(ValueLayout.JAVA_LONG, 0);
            long byteEnd = spanEnd.get(ValueLayout.JAVA_LONG, 0);
            ByteSpan byteSpan = byteStart >= 0 && byteEnd >= byteStart
                    ? new ByteSpan(byteStart, byteEnd)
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
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sceneSelectionRects(handle, byteSpan[0], byteSpan[1], outPtr, outLen);
            byte[] bytes = takeBuffer(status, outPtr, outLen);
            return new String(bytes, StandardCharsets.UTF_8);
        }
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
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            int status = binding.renderSvg(handle, options, outBuffer);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
        }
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
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outImage = binding.allocateImage(arena);
            int status = binding.renderRgba(handle, options, outImage);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            NativeBinding.ImageData image = binding.takeImage(outImage);
            return new RgbaImage(
                    image.width(),
                    image.height(),
                    image.rowStride(),
                    image.pixelFormat(),
                    image.colorSpace(),
                    image.premultiplied(),
                    image.pixels());
        }
    }

    /** Converts the Scene to JSON draw commands with default options. */
    public String toCommands() throws MathwrightException {
        return toCommands(DrawOptions.DEFAULT);
    }

    /** Converts the Scene to JSON draw commands with explicit draw options. */
    public synchronized String toCommands(DrawOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sceneToCommands(handle, options, outPtr, outLen);
            byte[] bytes = takeBuffer(status, outPtr, outLen);
            return new String(bytes, StandardCharsets.UTF_8);
        }
    }

    private byte[] takeBuffer(int status, MemorySegment outPtr, MemorySegment outLen) throws MathwrightException {
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
        MemorySegment pointer = outPtr.get(ValueLayout.ADDRESS, 0);
        long length = outLen.get(ValueLayout.JAVA_LONG, 0);
        byte[] bytes = binding.takeBytes(pointer, length);
        binding.freeBuffer(pointer, length);
        return bytes;
    }

    /** Releases the native Scene handle. Repeated calls are safe. */
    @Override
    public synchronized void close() {
        if (closed) {
            return;
        }
        closed = true;
        try {
            binding.destroyScene(handle);
        } finally {
            binding.release();
        }
    }
}
