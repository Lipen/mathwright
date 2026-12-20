package org.mathwright.android;

import android.content.res.AssetManager;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

/** Owned Mathwright engine over the native C ABI through JNI. */
public final class MathwrightEngine implements AutoCloseable {
    private long handle;
    private boolean closed;

    /** Creates an engine with default limits. */
    public MathwrightEngine() throws MathwrightException {
        this(EngineOptions.DEFAULT);
    }

    /** Creates an engine with explicit construction options. */
    public MathwrightEngine(EngineOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        NativeBridge.ensureLoaded();
        this.handle = NativeErrors.call(() -> NativeBridge.createEngine(options.maxCacheEntries()));
        if (this.handle == 0L) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native engine creation returned a null handle");
        }
    }

    private void ensureOpen() {
        if (closed) {
            throw new IllegalStateException("MathwrightEngine is closed");
        }
    }

    /** Returns the native C ABI version. */
    public synchronized int abiVersion() {
        ensureOpen();
        return NativeBridge.nativeAbiVersion();
    }

    /** Returns the Mathwright package version. */
    public synchronized String version() {
        ensureOpen();
        return NativeBridge.nativeVersionString();
    }

    /** Returns the capabilities JSON document. */
    public synchronized Capabilities capabilities() throws MathwrightException {
        ensureOpen();
        long current = handle;
        return new Capabilities(NativeErrors.call(() -> NativeBridge.capabilitiesJson(current)));
    }

    /** Registers an OpenType math font from bytes and returns its font id. */
    public synchronized int registerFont(String name, byte[] data) throws MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(data, "data");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.registerFont(current, name, data));
    }

    /** Registers an OpenType math font from a file accessible to the application. */
    public synchronized int registerFont(String name, File file) throws IOException, MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(file, "file");
        return registerFont(name, FontLoader.readFile(file));
    }

    /** Registers an OpenType math font from an application asset. */
    public synchronized int registerFont(String name, AssetManager assets, String assetPath)
            throws IOException, MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(assets, "assets");
        Objects.requireNonNull(assetPath, "assetPath");
        return registerFont(name, FontLoader.readAsset(assets, assetPath));
    }

    /** Selects the default math font by id. */
    public synchronized void setDefaultMathFont(int fontId) throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.setDefaultMathFont(current, fontId);
            return null;
        });
    }

    /** Parses any supported input format into the parsed JSON envelope. */
    public String parse(String format, byte[] input) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return parseInternal(format, input);
    }

    /** Parses input with auto-detected format. */
    public String parse(byte[] input) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        return parseInternal(null, input);
    }

    /** Parses UTF-8 input with an explicit format. */
    public String parse(String format, String input) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return parseInternal(format, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Parses UTF-8 input with auto-detected format. */
    public String parse(String input) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        return parseInternal(null, input.getBytes(StandardCharsets.UTF_8));
    }

    private synchronized String parseInternal(String format, byte[] input) throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.parseJson(current, format, input));
    }

    /** Validates input in an explicit format and returns the validation JSON report. */
    public String validate(String format, byte[] input) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return validateInternal(format, input);
    }

    /** Validates input with auto-detected format. */
    public String validate(byte[] input) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        return validateInternal(null, input);
    }

    /** Validates UTF-8 input in an explicit format. */
    public String validate(String format, String input) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return validateInternal(format, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Validates UTF-8 input with auto-detected format. */
    public String validate(String input) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        return validateInternal(null, input.getBytes(StandardCharsets.UTF_8));
    }

    private synchronized String validateInternal(String format, byte[] input) throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.validateJson(current, format, input));
    }

    /** Inspects input in an explicit format without rendering. */
    public String inspect(String format, byte[] input, boolean display) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return inspectInternal(format, input, display);
    }

    /** Inspects input in an explicit format with inline layout. */
    public String inspect(String format, byte[] input) throws MathwrightException {
        return inspect(format, input, false);
    }

    /** Inspects UTF-8 input in an explicit format. */
    public String inspect(String format, String input, boolean display) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return inspectInternal(format, input.getBytes(StandardCharsets.UTF_8), display);
    }

    /** Inspects UTF-8 input in an explicit format with inline layout. */
    public String inspect(String format, String input) throws MathwrightException {
        return inspect(format, input, false);
    }

    private synchronized String inspectInternal(String format, byte[] input, boolean display)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.inspectJson(
                current,
                format,
                input,
                display ? 1 : 0));
    }

    /** Measures input in an explicit format without rendering. */
    public String measure(String format, byte[] input, boolean display) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return measureInternal(format, input, display);
    }

    /** Measures input in an explicit format with inline layout. */
    public String measure(String format, byte[] input) throws MathwrightException {
        return measure(format, input, false);
    }

    /** Measures UTF-8 input in an explicit format. */
    public String measure(String format, String input, boolean display) throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return measureInternal(format, input.getBytes(StandardCharsets.UTF_8), display);
    }

    /** Measures UTF-8 input in an explicit format with inline layout. */
    public String measure(String format, String input) throws MathwrightException {
        return measure(format, input, false);
    }

    private synchronized String measureInternal(String format, byte[] input, boolean display)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.measureJson(
                current,
                format,
                input,
                display ? 1 : 0));
    }

    /** Lays out a TeX formula into an owned Scene. */
    public MathwrightScene layout(String tex, LayoutOptions options) throws MathwrightException {
        Objects.requireNonNull(tex, "tex");
        Objects.requireNonNull(options, "options");
        return layoutInternal(tex, options);
    }

    /** Lays out a TeX formula with default inline options. */
    public MathwrightScene layout(String tex) throws MathwrightException {
        Objects.requireNonNull(tex, "tex");
        return layoutInternal(tex, LayoutOptions.DEFAULT);
    }

    private synchronized MathwrightScene layoutInternal(String tex, LayoutOptions options)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        long sceneHandle = NativeErrors.call(() -> NativeBridge.layout(
                current,
                tex,
                options.display() ? 1 : 0));
        return MathwrightScene.adopt(sceneHandle);
    }

    /** Deserializes a postcard or JSON Scene using the engine fonts. */
    public synchronized MathwrightScene deserializeScene(byte[] data) throws MathwrightException {
        Objects.requireNonNull(data, "data");
        ensureOpen();
        long current = handle;
        long sceneHandle = NativeErrors.call(() -> NativeBridge.sceneDeserialize(current, data));
        return MathwrightScene.adopt(sceneHandle);
    }

    /** Lays out and renders TeX to SVG with default options. */
    public String renderSvg(String tex) throws MathwrightException {
        return renderSvg(tex, LayoutOptions.DEFAULT, RenderOptions.DEFAULT);
    }

    /** Lays out and renders TeX to SVG. */
    public String renderSvg(String tex, LayoutOptions layout, RenderOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderSvg(options);
        }
    }

    /** Lays out and renders TeX to straight RGBA pixels with default options. */
    public RgbaImage renderRgba(String tex) throws MathwrightException {
        return renderRgba(tex, LayoutOptions.DEFAULT, RenderOptions.DEFAULT);
    }

    /** Lays out and renders TeX to straight RGBA pixels. */
    public RgbaImage renderRgba(String tex, LayoutOptions layout, RenderOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderRgba(options);
        }
    }

    /** Lays out and renders TeX to JSON Canvas commands with default options. */
    public String sceneToCommands(String tex) throws MathwrightException {
        return sceneToCommands(tex, LayoutOptions.DEFAULT, RenderOptions.DEFAULT);
    }

    /** Lays out and converts TeX to JSON Canvas commands. */
    public String sceneToCommands(String tex, LayoutOptions layout, RenderOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.toCommands(options);
        }
    }

    /** Returns the active resource limits. */
    public synchronized Limits limits() throws MathwrightException {
        ensureOpen();
        long current = handle;
        long[] values = NativeErrors.call(() -> NativeBridge.getLimits(current));
        return decodeLimits(values);
    }

    /** Replaces resource limits and clears the layout cache. */
    public synchronized void setLimits(Limits limits) throws MathwrightException {
        Objects.requireNonNull(limits, "limits");
        ensureOpen();
        long current = handle;
        long[] values = encodeLimits(limits);
        NativeErrors.call(() -> {
            NativeBridge.setLimits(current, values);
            return null;
        });
    }

    /** Clears the layout cache. */
    public synchronized void clearCache() throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.clearCache(current);
            return null;
        });
    }

    private static long[] encodeLimits(Limits limits) {
        return new long[] {
                limits.maxInputBytes(),
                limits.maxSceneItems(),
                limits.maxRecursionDepth(),
                limits.maxDepth(),
                limits.maxNodes(),
                limits.maxSourceMapEntries(),
                limits.maxFonts(),
                limits.maxFontBytes(),
                limits.maxGridRows(),
                limits.maxGridColumns(),
                limits.maxOutputBytes(),
                limits.maxAssemblyExtenders(),
                limits.maxDimensionPx(),
                limits.maxPixels(),
                limits.maxFontSizePx(),
                limits.maxCacheEntries(),
        };
    }

    private static Limits decodeLimits(long[] values) throws MathwrightException {
        if (values.length != 16) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native limits array width mismatch");
        }
        return new Limits(
                values[0],
                values[1],
                values[2],
                values[3],
                values[4],
                values[5],
                values[6],
                values[7],
                values[8],
                values[9],
                values[10],
                values[11],
                values[12],
                values[13],
                values[14],
                values[15]);
    }

    /** Releases the native engine handle. Repeated calls are safe. */
    @Override
    public synchronized void close() {
        if (closed) {
            return;
        }
        closed = true;
        long current = handle;
        handle = 0L;
        NativeBridge.destroyEngine(current);
    }
}
