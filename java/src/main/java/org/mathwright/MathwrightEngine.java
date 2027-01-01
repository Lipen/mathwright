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
            int status = loaded.createEngine(options.autoDefaultFonts(), out);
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
        if (options.maxCacheEntries() > 0) {
            try {
                setLimits(limits().withMaxCacheEntries(options.maxCacheEntries()));
            } catch (MathwrightException error) {
                close();
                throw error;
            }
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
            return finishJson(status, outPtr, outLen, null);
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

    /** Adds a text font at the end of the fallback chain. */
    public synchronized void addTextFontFallback(int id) throws MathwrightException {
        ensureOpen();
        int status = binding.addTextFontFallback(handle, id);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Replaces the text fallback chain with an ordered list of text font ids. */
    public synchronized void setTextFontFallbacks(int... ids) throws MathwrightException {
        Objects.requireNonNull(ids, "ids");
        ensureOpen();
        int status = binding.setTextFontFallbacks(handle, ids);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Clears the explicit text fallback chain. */
    public synchronized void clearTextFontFallbacks() throws MathwrightException {
        ensureOpen();
        int status = binding.clearTextFontFallbacks(handle);
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Returns the compact {@code fonts/1} report as JSON. */
    public synchronized String fonts() throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.fontsJson(handle, outPtr, outLen);
            return finishJson(status, outPtr, outLen, null);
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
        return parse(input, new RequestOptions(format));
    }

    /** Parses UTF-8 input with request options. */
    public String parse(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return parseInternal(options, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Parses bytes in TeX. */
    public String parse(byte[] input) throws MathwrightException {
        return parse(input, InputFormat.TEX);
    }

    /** Parses bytes in an explicit format. */
    public String parse(byte[] input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return parseInternal(new RequestOptions(format), input);
    }

    /** Parses bytes with request options. */
    public String parse(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return parseInternal(options, input);
    }

    private synchronized String parseInternal(RequestOptions options, byte[] input) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.parseJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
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
        return validate(input, new RequestOptions(format));
    }

    /** Validates UTF-8 input with request options. */
    public String validate(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return validateInternal(options, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Validates bytes in TeX. */
    public String validate(byte[] input) throws MathwrightException {
        return validate(input, InputFormat.TEX);
    }

    /** Validates bytes in an explicit format. */
    public String validate(byte[] input, InputFormat format) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(format, "format");
        return validateInternal(new RequestOptions(format), input);
    }

    /** Validates bytes with request options. */
    public String validate(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return validateInternal(options, input);
    }

    private synchronized String validateInternal(RequestOptions options, byte[] input) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.validateJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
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
        return inspect(input, new RequestOptions(format, display, null, null));
    }

    /** Inspects UTF-8 input with request options and a default filter. */
    public String inspect(String input, RequestOptions options) throws MathwrightException {
        return inspect(input, options, InspectOptions.DEFAULT);
    }

    /** Inspects UTF-8 input in TeX with an inspection filter. */
    public String inspect(String input, InspectOptions filter) throws MathwrightException {
        return inspect(input, RequestOptions.DEFAULT, filter);
    }

    /** Inspects UTF-8 input with request options and an inspection filter. */
    public String inspect(String input, RequestOptions options, InspectOptions filter)
            throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        Objects.requireNonNull(filter, "filter");
        return inspectInternal(options, filter, input.getBytes(StandardCharsets.UTF_8));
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
        return inspect(input, new RequestOptions(format, display, null, null));
    }

    /** Inspects bytes with request options and a default filter. */
    public String inspect(byte[] input, RequestOptions options) throws MathwrightException {
        return inspect(input, options, InspectOptions.DEFAULT);
    }

    /** Inspects bytes in TeX with an inspection filter. */
    public String inspect(byte[] input, InspectOptions filter) throws MathwrightException {
        return inspect(input, RequestOptions.DEFAULT, filter);
    }

    /** Inspects bytes with request options and an inspection filter. */
    public String inspect(byte[] input, RequestOptions options, InspectOptions filter)
            throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        Objects.requireNonNull(filter, "filter");
        return inspectInternal(options, filter, input);
    }

    private synchronized String inspectInternal(
            RequestOptions options, InspectOptions filter, byte[] input)
            throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = filter.isDefault()
                    ? binding.inspectJson(handle, options, input, outPtr, outLen)
                    : binding.inspectJsonFiltered(handle, options, filter, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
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
        return measure(input, new RequestOptions(format, display, null, null));
    }

    /** Measures UTF-8 input with request options. */
    public String measure(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return measureInternal(options, input.getBytes(StandardCharsets.UTF_8));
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
        return measureInternal(new RequestOptions(format, display, null, null), input);
    }

    /** Measures bytes with request options. */
    public String measure(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return measureInternal(options, input);
    }

    private synchronized String measureInternal(RequestOptions options, byte[] input) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.measureJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
        }
    }

    /** Computes absolute source regions for UTF-8 input as JSON with request options. */
    public String sourceRegions(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return sourceRegionsInternal(options, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Computes absolute source regions for input bytes as JSON with request options. */
    public String sourceRegions(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return sourceRegionsInternal(options, input);
    }

    private synchronized String sourceRegionsInternal(RequestOptions options, byte[] input)
            throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.sourceRegionsJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
        }
    }

    /** Lays out UTF-8 input as self-contained breakable inline fragments JSON. */
    public String inlineFragments(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return inlineFragments(input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Lays out input bytes as self-contained breakable inline fragments JSON. */
    public synchronized String inlineFragments(byte[] input, RequestOptions options)
            throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.inlineFragmentsJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
        }
    }

    /** Lays out a TeX formula into an owned Scene. */
    public MathwrightScene layout(String tex, LayoutOptions options) throws MathwrightException {
        Objects.requireNonNull(tex, "tex");
        Objects.requireNonNull(options, "options");
        return layout(tex, new RequestOptions(InputFormat.TEX, options.display(), null, null));
    }

    /** Lays out a TeX formula with default inline options. */
    public MathwrightScene layout(String tex) throws MathwrightException {
        return layout(tex, LayoutOptions.DEFAULT);
    }

    /** Lays out UTF-8 text with request options. */
    public MathwrightScene layout(String text, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(text, "text");
        Objects.requireNonNull(options, "options");
        if (text.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("string must not contain a NUL byte");
        }
        return layoutInternal(options, text.getBytes(StandardCharsets.UTF_8), text);
    }

    /** Lays out bytes with request options. */
    public MathwrightScene layout(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layoutInternal(options, input, SourceSpans.decodeUtf8(input));
    }

    /** Lays out UTF-8 input in an explicit format into an owned Scene. */
    public MathwrightScene layoutInput(InputFormat format, String input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layout(input, new RequestOptions(format, options.display(), null, null));
    }

    /** Lays out bytes in an explicit format into an owned Scene. */
    public MathwrightScene layoutInput(InputFormat format, byte[] input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layout(input, new RequestOptions(format, options.display(), null, null));
    }

    private synchronized MathwrightScene layoutInternal(
            RequestOptions options, byte[] input, String source) throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outScene = arena.allocate(ValueLayout.ADDRESS);
            int status = binding.layoutInput(handle, options, input, outScene);
            if (status != 0) {
                throw NativeErrors.error(binding, status, input);
            }
            MemorySegment scene = outScene.get(ValueLayout.ADDRESS, 0);
            if (NativeBinding.isNull(scene)) {
                throw new MathwrightException(ErrorCode.INTERNAL, "native layout returned a null scene");
            }
            return MathwrightScene.adopt(binding, scene, source);
        }
    }

    /** Renders any supported input format to MathML Core markup with default request options. */
    public MathmlResult renderMathml(InputFormat format, String input, boolean display)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return renderMathml(input, new RequestOptions(format, display, null, null));
    }

    /** Renders input bytes to MathML Core markup with default request options. */
    public MathmlResult renderMathml(InputFormat format, byte[] input, boolean display)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return renderMathml(input, new RequestOptions(format, display, null, null));
    }

    /** Renders UTF-8 text to MathML Core markup with request options. */
    public MathmlResult renderMathml(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return renderMathmlInternal(options, input.getBytes(StandardCharsets.UTF_8));
    }

    /** Renders bytes to MathML Core markup with request options. */
    public MathmlResult renderMathml(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return renderMathmlInternal(options, input);
    }

    private synchronized MathmlResult renderMathmlInternal(RequestOptions options, byte[] input)
            throws MathwrightException {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outBuffer = binding.allocateBuffer(arena);
            MemorySegment outWarnings = binding.allocateBuffer(arena);
            int status = binding.renderMathml(handle, options, input, outBuffer, outWarnings);
            if (status != 0) {
                throw NativeErrors.error(binding, status, input);
            }
            String markup = new String(binding.takeBuffer(outBuffer), StandardCharsets.UTF_8);
            String warnings = new String(binding.takeBuffer(outWarnings), StandardCharsets.UTF_8);
            return new MathmlResult(markup, warnings);
        }
    }

    /** Exports UTF-8 input to canonical tex, unicodemath or omml JSON with request options. */
    public String exportText(String target, String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(target, "target");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return exportText(target, input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Exports input bytes to canonical tex, unicodemath or omml JSON with request options. */
    public synchronized String exportText(String target, byte[] input, RequestOptions options)
            throws MathwrightException {
        Objects.requireNonNull(target, "target");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.exportTextJson(handle, options, target, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
        }
    }

    /** Builds a neutral speech/1 plan and basic English speech text as JSON. */
    public String speech(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return speech(input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Builds a neutral speech/1 plan and basic English speech text as JSON from bytes. */
    public synchronized String speech(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outPtr = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment outLen = arena.allocate(ValueLayout.JAVA_LONG);
            int status = binding.speechJson(handle, options, input, outPtr, outLen);
            return finishJson(status, outPtr, outLen, input);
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
                throw NativeErrors.error(binding, status, data);
            }
            MemorySegment scene = outScene.get(ValueLayout.ADDRESS, 0);
            if (NativeBinding.isNull(scene)) {
                throw new MathwrightException(ErrorCode.INTERNAL, "native deserialize returned a null scene");
            }
            return MathwrightScene.adopt(binding, scene, null);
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

    /** Lays out with request options and renders to SVG. */
    public String renderSvg(String tex, RequestOptions request, SvgOptions svg) throws MathwrightException {
        Objects.requireNonNull(svg, "svg");
        try (MathwrightScene scene = layout(tex, request)) {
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

    /** Lays out with request options and renders to straight RGBA pixels. */
    public RgbaImage renderRgba(String tex, RequestOptions request, RgbaOptions rgba) throws MathwrightException {
        Objects.requireNonNull(rgba, "rgba");
        try (MathwrightScene scene = layout(tex, request)) {
            return scene.renderRgba(rgba);
        }
    }

    /** Lays out and renders TeX to JSON draw commands with default options. */
    public String sceneToCommands(String tex) throws MathwrightException {
        return sceneToCommands(tex, LayoutOptions.DEFAULT, DrawOptions.DEFAULT);
    }

    /** Lays out and converts TeX to JSON draw commands. */
    public String sceneToCommands(String tex, LayoutOptions layout, DrawOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.toCommands(options);
        }
    }

    /** Lays out with request options and converts to JSON draw commands. */
    public String sceneToCommands(String tex, RequestOptions request, DrawOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, request)) {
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

    /** Applies a named limits profile and clears the layout cache. */
    public synchronized void setLimitsProfile(LimitsProfile profile) throws MathwrightException {
        Objects.requireNonNull(profile, "profile");
        ensureOpen();
        int status = binding.setLimitsProfile(handle, profile.wireName());
        if (status != 0) {
            throw NativeErrors.error(binding, status);
        }
    }

    /** Returns the limits for a named profile. */
    public static Limits limitsForProfile(LimitsProfile profile) throws MathwrightException {
        Objects.requireNonNull(profile, "profile");
        NativeBinding loaded = NativeBinding.load();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = loaded.allocateLimitsBuffer(arena);
            int status = loaded.limitsForProfile(profile.wireName(), segment);
            if (status != 0) {
                throw NativeErrors.error(loaded, status);
            }
            return loaded.readLimits(segment);
        } finally {
            loaded.release();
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
            throw NativeErrors.error(binding, status, preamble.getBytes(StandardCharsets.UTF_8));
        }
    }

    private String finishJson(int status, MemorySegment outPtr, MemorySegment outLen, byte[] source)
            throws MathwrightException {
        if (status != 0) {
            throw NativeErrors.error(binding, status, source);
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
