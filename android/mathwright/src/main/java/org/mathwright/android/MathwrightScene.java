package org.mathwright.android;

import java.util.Objects;

/** Owned native Scene handle with immutable geometry and rendering methods. */
public final class MathwrightScene implements AutoCloseable {
    private long handle;
    private boolean closed;

    private MathwrightScene(long handle) {
        if (handle == 0L) {
            throw new IllegalArgumentException("scene handle must be non-zero");
        }
        this.handle = handle;
    }

    static MathwrightScene adopt(long handle) {
        return new MathwrightScene(handle);
    }

    private void ensureOpen() {
        if (closed) {
            throw new IllegalStateException("MathwrightScene is closed");
        }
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

    /** Renders the Scene to SVG with default options. */
    public String renderSvg() throws MathwrightException {
        return renderSvg(RenderOptions.DEFAULT);
    }

    /** Renders the Scene to SVG with explicit options. */
    public synchronized String renderSvg(RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.renderSvg(
                current,
                options.pxPerEm(),
                options.rgbaColor()));
    }

    /** Renders the Scene to straight RGBA pixels with default options. */
    public RgbaImage renderRgba() throws MathwrightException {
        return renderRgba(RenderOptions.DEFAULT);
    }

    /** Renders the Scene to straight RGBA pixels with explicit options. */
    public synchronized RgbaImage renderRgba(RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        int[] dimensions = new int[2];
        byte[] bytes = NativeErrors.call(() -> NativeBridge.renderRgba(
                current,
                options.pxPerEm(),
                options.rgbaColor(),
                dimensions));
        return new RgbaImage(dimensions[0], dimensions[1], bytes);
    }

    /** Converts the Scene to JSON draw commands for Canvas and Path2D with default options. */
    public String toCommands() throws MathwrightException {
        return toCommands(RenderOptions.DEFAULT);
    }

    /** Converts the Scene to JSON draw commands for Canvas and Path2D. */
    public synchronized String toCommands(RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.sceneToCommands(
                current,
                options.pxPerEm(),
                options.rgbaColor()));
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
