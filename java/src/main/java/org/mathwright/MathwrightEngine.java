package org.mathwright;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Objects;

/** Owned Mathwright engine over the native C ABI. */
public final class MathwrightEngine implements AutoCloseable {
    private final NativeBinding binding;
    private final MemorySegment handle;
    private boolean closed;

    /** Creates an engine with default limits. */
    public MathwrightEngine() throws MathwrightException {
        this(EngineOptions.DEFAULT);
    }

    /** Creates an engine with explicit construction options. */
    public MathwrightEngine(EngineOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        NativeBinding loaded = NativeBinding.load();
        MemorySegment created;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            int status = loaded.createEngine(
                    options.maxCacheEntries(), options.autoDefaultFonts(), out);
            if (status != 0) {
                MathwrightException error = NativeErrors.error(loaded, status);
                loaded.release();
                throw error;
            }
            created = out.get(ValueLayout.ADDRESS, 0);
        }
        if (NativeBinding.isNull(created)) {
            loaded.release();
            throw new MathwrightException(ErrorCode.INTERNAL, "native engine creation returned a null handle");
        }
        this.binding = loaded;
        this.handle = created;
    }

    private void ensureOpen() {
        if (closed) {
            throw new IllegalStateException("MathwrightEngine is closed");
        }
    }

    /** Returns the native C ABI version. */
    public synchronized int abiVersion() {
        ensureOpen();
        return binding.abiVersion();
    }

    /** Returns the Mathwright package version. */
    public synchronized String version() {
        ensureOpen();
        return binding.versionString();
    }

    /** Registers an OpenType math font loaded from a file path. */
    public synchronized int registerFont(String name, Path path) throws IOException, MathwrightException {
        Objects.requireNonNull(path, "path");
        return registerFont(name, Files.readAllBytes(path));
    }

    /** Returns the capabilities JSON document. */
    public synchronized String capabilities() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.capabilitiesJson(handle, outPtr, outLen);
            return finishJson(status, outPtr, outLen);
        }
    }

    /** Registers an OpenType math font and returns its font id. */
    public synchronized int registerFont(String name, byte[] data) throws MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(data, "data");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outId = arena.allocate(ValueLayout.JAVA_INT);
            int status = binding.registerFont(handle, name, data, outId);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return outId.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Selects the default math font by id. */
    public synchronized void setDefaultMathFont(int id) throws MathwrightException {
        ensureOpen();
        int status = binding.setDefaultMathFont(handle, id);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Registers a text font loaded from a file path. */
    public synchronized int registerTextFont(String name, Path path) throws IOException, MathwrightException {
        Objects.requireNonNull(path, "path");
        return registerTextFont(name, Files.readAllBytes(path));
    }

    /** Registers a text font used by `\\text{}` shaping. */
    public synchronized int registerTextFont(String name, byte[] data) throws MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(data, "data");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outId = arena.allocate(ValueLayout.JAVA_INT);
            int status = binding.registerTextFont(handle, name, data, outId);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return outId.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Selects the default text font by id. */
    public synchronized void setDefaultTextFont(int id) throws MathwrightException {
        ensureOpen();
        int status = binding.setDefaultTextFont(handle, id);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Parses UTF-8 input in TeX. */
    public String parse(String input) throws MathwrightException {
        return parse(input, InputFormat.TEX);
    }

    /** Parses UTF-8 input in an explicit format. */
    public String parse(String input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return parseInternal(format.wireName(), input.getBytes(StandardCharsets.UTF_8));
    }

    /** Parses bytes in TeX. */
    public String parse(byte[] input) throws MathwrightException {
        return parse(input, InputFormat.TEX);
    }

    /** Parses bytes in an explicit format. */
    public String parse(byte[] input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return parseInternal(format.wireName(), input);
    }

    private synchronized String parseInternal(String format, byte[] input) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.parseJson(handle, format, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen);
        }
    }

    /** Validates UTF-8 input in TeX. */
    public String validate(String input) throws MathwrightException {
        return validate(input, InputFormat.TEX);
    }

    /** Validates UTF-8 input in an explicit format. */
    public String validate(String input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return validateInternal(format.wireName(), input.getBytes(StandardCharsets.UTF_8));
    }

    /** Validates bytes in TeX. */
    public String validate(byte[] input) throws MathwrightException {
        return validate(input, InputFormat.TEX);
    }

    /** Validates bytes in an explicit format. */
    public String validate(byte[] input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return validateInternal(format.wireName(), input);
    }

    private synchronized String validateInternal(String format, byte[] input) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.validateJson(handle, format, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen);
        }
    }

    /** Inspects UTF-8 input in TeX with inline layout. */
    public String inspect(String input) throws MathwrightException {
        return inspect(input, InputFormat.TEX, false);
    }

    /** Inspects UTF-8 input in TeX with an explicit display flag. */
    public String inspect(String input, boolean display) throws MathwrightException {
        return inspect(input, InputFormat.TEX, display);
    }

    /** Inspects UTF-8 input in an explicit format with inline layout. */
    public String inspect(String input, InputFormat format) throws MathwrightException {
        return inspect(input, format, false);
    }

    /** Inspects UTF-8 input in an explicit format. */
    public String inspect(String input, InputFormat format, boolean display) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return inspectInternal(format.wireName(), input.getBytes(StandardCharsets.UTF_8), display);
    }

    /** Inspects bytes in TeX with inline layout. */
    public String inspect(byte[] input) throws MathwrightException {
        return inspect(input, InputFormat.TEX, false);
    }

    /** Inspects bytes in TeX with an explicit display flag. */
    public String inspect(byte[] input, boolean display) throws MathwrightException {
        return inspect(input, InputFormat.TEX, display);
    }

    /** Inspects bytes in an explicit format with inline layout. */
    public String inspect(byte[] input, InputFormat format) throws MathwrightException {
        return inspect(input, format, false);
    }

    /** Inspects bytes in an explicit format. */
    public String inspect(byte[] input, InputFormat format, boolean display) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return inspectInternal(format.wireName(), input, display);
    }

    private synchronized String inspectInternal(String format, byte[] input, boolean display) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.inspectJson(handle, format, input, display, outPtr, outLen);
            return finishJson(status, outPtr, outLen);
        }
    }

    /** Measures UTF-8 input in TeX with inline layout. */
    public String measure(String input) throws MathwrightException {
        return measure(input, InputFormat.TEX, false);
    }

    /** Measures UTF-8 input in TeX with an explicit display flag. */
    public String measure(String input, boolean display) throws MathwrightException {
        return measure(input, InputFormat.TEX, display);
    }

    /** Measures UTF-8 input in an explicit format with inline layout. */
    public String measure(String input, InputFormat format) throws MathwrightException {
        return measure(input, format, false);
    }

    /** Measures UTF-8 input in an explicit format. */
    public String measure(String input, InputFormat format, boolean display) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return measureInternal(format.wireName(), input.getBytes(StandardCharsets.UTF_8), display);
    }

    /** Measures bytes in TeX with inline layout. */
    public String measure(byte[] input) throws MathwrightException {
        return measure(input, InputFormat.TEX, false);
    }

    /** Measures bytes in TeX with an explicit display flag. */
    public String measure(byte[] input, boolean display) throws MathwrightException {
        return measure(input, InputFormat.TEX, display);
    }

    /** Measures bytes in an explicit format with inline layout. */
    public String measure(byte[] input, InputFormat format) throws MathwrightException {
        return measure(input, format, false);
    }

    /** Measures bytes in an explicit format. */
    public String measure(byte[] input, InputFormat format, boolean display) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return measureInternal(format.wireName(), input, display);
    }

    private synchronized String measureInternal(String format, byte[] input, boolean display) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.measureJson(handle, format, input, display, outPtr, outLen);
            return finishJson(status, outPtr, outLen);
        }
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

    private synchronized MathwrightScene layoutInternal(String tex, LayoutOptions options) throws MathwrightException {
        if (tex.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("string must not contain a NUL byte");
        }
        return layoutInput("tex", tex.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Lays out utf-8 input in an explicit format into an owned Scene. */
    public MathwrightScene layoutInput(InputFormat format, String input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        if (input.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("string must not contain a NUL byte");
        }
        return layoutInput(format.wireName(), input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Lays out bytes in an explicit format into an owned Scene. */
    public MathwrightScene layoutInput(InputFormat format, byte[] input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return layoutInput(format.wireName(), input, options);
    }

    private synchronized MathwrightScene layoutInput(String format, byte[] input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outScene = arena.allocate(ValueLayout.ADDRESS);
            int status = binding.layoutInput(handle, format, input, options.display(), outScene);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            MemorySegment scene = outScene.get(ValueLayout.ADDRESS, 0);
            if (NativeBinding.isNull(scene)) {
                throw new MathwrightException(ErrorCode.INTERNAL, "native layout returned a null scene");
            }
            return MathwrightScene.adopt(binding, scene);
        }
    }

    /** Renders any supported input format to MathML Core markup. */
    public synchronized String renderMathml(InputFormat format, String input, boolean display)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return renderMathmlInternal(format.wireName(), input.getBytes(StandardCharsets.UTF_8), display);
    }

    /** Renders input bytes to MathML Core markup. */
    public synchronized String renderMathml(InputFormat format, byte[] input, boolean display)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return renderMathmlInternal(format.wireName(), input, display);
    }

    private synchronized String renderMathmlInternal(String format, byte[] input, boolean display)
            throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            int status = binding.renderMathml(handle, format, input, display, outBuffer);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
        }
    }

    /** Returns and clears warnings collected by the last layout or MathML call. */
    public synchronized String takeWarningsJson() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            int status = binding.takeWarningsJson(handle, outBuffer);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
        }
    }

    /** Deserializes a postcard or JSON Scene using the engine fonts. */
    public synchronized MathwrightScene deserializeScene(byte[] data) throws MathwrightException {
        Objects.requireNonNull(data, "data");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outScene = arena.allocate(ValueLayout.ADDRESS);
            int status = binding.sceneDeserialize(handle, data, outScene);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            MemorySegment scene = outScene.get(ValueLayout.ADDRESS, 0);
            if (NativeBinding.isNull(scene)) {
                throw new MathwrightException(ErrorCode.INTERNAL, "native deserialize returned a null scene");
            }
            return MathwrightScene.adopt(binding, scene);
        }
    }

    /** Lays out and renders TeX to SVG with default options. */
    public String renderSvg(String tex) throws MathwrightException {
        return renderSvg(tex, LayoutOptions.DEFAULT, SvgOptions.DEFAULT);
    }

    /** Lays out and renders TeX to SVG. */
    public String renderSvg(String tex, LayoutOptions layout, SvgOptions svg) throws MathwrightException {
        Objects.requireNonNull(svg, "svg");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderSvg(svg);
        }
    }

    /** Lays out and renders TeX to straight RGBA pixels with default options. */
    public RgbaImage renderRgba(String tex) throws MathwrightException {
        return renderRgba(tex, LayoutOptions.DEFAULT, RgbaOptions.DEFAULT);
    }

    /** Lays out and renders TeX to straight RGBA pixels. */
    public RgbaImage renderRgba(String tex, LayoutOptions layout, RgbaOptions rgba) throws MathwrightException {
        Objects.requireNonNull(rgba, "rgba");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderRgba(rgba);
        }
    }

    /** Lays out and renders TeX to JSON Canvas commands with default options. */
    public String sceneToCommands(String tex) throws MathwrightException {
        return sceneToCommands(tex, LayoutOptions.DEFAULT, RenderOptions.DEFAULT);
    }

    /** Lays out and converts TeX to JSON Canvas commands. */
    public String sceneToCommands(String tex, LayoutOptions layout, RenderOptions options) throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.toCommands(options);
        }
    }

    /** Returns the active resource limits. */
    public synchronized Limits limits() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = binding.allocateLimitsBuffer(arena);
            int status = binding.getLimits(handle, segment);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
            return binding.readLimits(segment);
        }
    }

    /** Replaces resource limits and clears the layout cache. */
    public synchronized void setLimits(Limits limits) throws MathwrightException {
        Objects.requireNonNull(limits, "limits");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = binding.allocateLimits(arena, limits);
            int status = binding.setLimits(handle, segment);
            if (status != 0) {
                throw NativeErrors.error(binding, status);
            }
        }
    }

    /** Returns the compiled default resource limits. */
    public static Limits defaultLimits() throws MathwrightException {
        NativeBinding loaded = NativeBinding.load();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = loaded.allocateLimitsBuffer(arena);
            int status = loaded.defaultLimits(segment);
            if (status != 0) {
                throw NativeErrors.error(loaded, status);
            }
            return loaded.readLimits(segment);
        } finally {
            loaded.release();
        }
    }

    /** Resets resource limits to compiled defaults and clears the layout cache. */
    public synchronized void resetLimits() throws MathwrightException {
        ensureOpen();
        int status = binding.resetLimits(handle);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Clears the layout cache. */
    public synchronized void clearCache() throws MathwrightException {
        ensureOpen();
        int status = binding.clearCache(handle);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Replaces or clears the active TeX preamble. */
    public synchronized void setPreamble(String preamble) throws MathwrightException {
        Objects.requireNonNull(preamble, "preamble");
        if (preamble.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("string must not contain a NUL byte");
        }
        ensureOpen();
        int status = binding.setPreamble(handle, preamble);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    private String finishJson(int status, MemorySegment outPtr, MemorySegment outLen) throws MathwrightException {
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
        MemorySegment pointer = outPtr.get(ValueLayout.ADDRESS, 0);
        long length = outLen.get(ValueLayout.JAVA_LONG, 0);
        byte[] bytes = binding.takeBytes(pointer, length);
        binding.freeBuffer(pointer, length);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    /** Releases the native engine handle. Repeated calls are safe. */
    @Override
    public synchronized void close() {
        if (closed) {
            return;
        }
        closed = true;
        try {
            binding.destroyEngine(handle);
        } finally {
            binding.release();
        }
    }
}
