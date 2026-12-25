package org.mathwright.android;

import java.util.Objects;

/** Owned native Scene handle with immutable geometry and rendering methods. */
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
