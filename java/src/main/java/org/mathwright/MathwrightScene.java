package org.mathwright;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

/** Owned native Scene handle with immutable geometry and rendering methods. */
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
