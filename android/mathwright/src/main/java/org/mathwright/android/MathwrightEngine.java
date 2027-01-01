package org.mathwright.android;

import android.content.res.AssetManager;
import android.graphics.Bitmap;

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
        this.handle = NativeErrors.call(() -> NativeBridge.createEngine(options.autoDefaultFonts()));
        if (this.handle == 0L) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native engine creation returned a null handle");
        }
        if (options.maxCacheEntries() > 0) {
            try {
                setLimits(limits().withMaxCacheEntries(options.maxCacheEntries()));
            } catch (MathwrightException error) {
                long current = this.handle;
                this.handle = 0L;
                NativeBridge.destroyEngine(current);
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

    /** Returns the compact {@code fonts/1} report as JSON. */
    public synchronized String fonts() throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.fontsJson(current));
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

    /** Registers a text font from bytes and returns its font id. */
    public synchronized int registerTextFont(String name, byte[] data) throws MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(data, "data");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(() -> NativeBridge.registerTextFont(current, name, data));
    }

    /** Registers a text font from a file accessible to the application. */
    public synchronized int registerTextFont(String name, File file)
            throws IOException, MathwrightException {
        Objects.requireNonNull(name, "name");
        Objects.requireNonNull(file, "file");
        return registerTextFont(name, FontLoader.readFile(file));
    }

    /** Selects the default text font by id. */
    public synchronized void setDefaultTextFont(int fontId) throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.setDefaultTextFont(current, fontId);
            return null;
        });
    }

    /** Adds a text font at the end of the fallback chain. */
    public synchronized void addTextFontFallback(int fontId) throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.addTextFontFallback(current, fontId);
            return null;
        });
    }

    /** Replaces the text fallback chain with an ordered list of text font ids. */
    public synchronized void setTextFontFallbacks(int... fontIds) throws MathwrightException {
        Objects.requireNonNull(fontIds, "fontIds");
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.setTextFontFallbacks(current, fontIds);
            return null;
        });
    }

    /** Clears the explicit text fallback chain. */
    public synchronized void clearTextFontFallbacks() throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.clearTextFontFallbacks(current);
            return null;
        });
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

    private synchronized String parseInternal(RequestOptions options, byte[] input)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.parseJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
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

    private synchronized String validateInternal(RequestOptions options, byte[] input)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.validateJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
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
        long current = handle;
        String format = options.format().wireName();
        int display = options.display() ? 1 : 0;
        String preamble = options.preamble();
        long[] limits = encodeLimitsNullable(options.limits());
        double wrapWidth = encodeWrapWidth(options);
        int wrapAlign = encodeWrapAlign(options);
        if (filter.isDefault()) {
            return NativeErrors.call(input, () -> NativeBridge.inspectJson(
                    current, format, display, preamble, limits, wrapWidth, wrapAlign, input));
        }
        String[] sections = filter.sections().toArray(new String[0]);
        int depth = filter.depth() == null ? -1 : filter.depth();
        int limit = filter.limit() == null ? -1 : filter.limit();
        int offset = filter.offset();
        return NativeErrors.call(input, () -> NativeBridge.inspectJsonFiltered(
                current, format, display, preamble, limits, wrapWidth, wrapAlign, input, sections, depth, limit, offset));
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

    private synchronized String measureInternal(RequestOptions options, byte[] input)
            throws MathwrightException {
        ensureOpen();
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.measureJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
    }

    /** Computes absolute source regions for UTF-8 input as JSON with request options. */
    public String sourceRegions(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return sourceRegions(input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Computes absolute source regions for input bytes as JSON with request options. */
    public synchronized String sourceRegions(byte[] input, RequestOptions options)
            throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.sourceRegionsJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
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
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.inlineFragmentsJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
    }

    /** Lays out UTF-8 input as self-contained breakable inline fragments. */
    public InlineFragmentsResult inlineFragmentsResult(String input, RequestOptions options)
            throws MathwrightException {
        return InlineFragmentsResult.fromJson(inlineFragments(input, options));
    }

    /** Lays out input bytes as self-contained breakable inline fragments. */
    public InlineFragmentsResult inlineFragmentsResult(byte[] input, RequestOptions options)
            throws MathwrightException {
        return InlineFragmentsResult.fromJson(inlineFragments(input, options));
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
            throw new MathwrightException(ErrorCode.INVALID_ARGUMENT, "input must not contain a NUL byte");
        }
        return layoutInternal(options, text.getBytes(StandardCharsets.UTF_8), text);
    }

    /** Lays out bytes with request options. */
    public MathwrightScene layout(byte[] input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layoutInternal(options, input, SourceSpans.decodeUtf8(input));
    }

    /** Lays out input bytes in an explicit format into an owned Scene. */
    public synchronized MathwrightScene layoutInput(InputFormat format, byte[] input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layout(input, new RequestOptions(format, options.display(), null, null));
    }

    /** Lays out UTF-8 input in an explicit format into an owned Scene. */
    public MathwrightScene layoutInput(InputFormat format, String input, LayoutOptions options)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return layout(input, new RequestOptions(format, options.display(), null, null));
    }

    private synchronized MathwrightScene layoutInternal(
            RequestOptions options, byte[] input, String source) throws MathwrightException {
        ensureOpen();
        long current = handle;
        int display = options.display() ? 1 : 0;
        String preamble = options.preamble();
        long[] limits = encodeLimitsNullable(options.limits());
        double wrapWidth = encodeWrapWidth(options);
        int wrapAlign = encodeWrapAlign(options);
        long sceneHandle;
        if (options.format() == InputFormat.TEX && source != null) {
            String tex = source;
            sceneHandle = NativeErrors.call(input, () -> NativeBridge.layout(
                    current, tex, display, preamble, limits, wrapWidth, wrapAlign));
        } else {
            sceneHandle = NativeErrors.call(input, () -> NativeBridge.layoutInput(
                    current,
                    options.format().wireName(),
                    display,
                    preamble,
                    limits,
                    wrapWidth,
                    wrapAlign,
                    input));
        }
        return MathwrightScene.adopt(sceneHandle, source);
    }

    /** Renders input bytes in an explicit format to MathML Core markup. */
    public MathmlResult renderMathml(InputFormat format, byte[] input, boolean display)
            throws MathwrightException {
        Objects.requireNonNull(format, "format");
        Objects.requireNonNull(input, "input");
        return renderMathml(input, new RequestOptions(format, display, null, null));
    }

    /** Renders UTF-8 input in an explicit format to MathML Core markup. */
    public MathmlResult renderMathml(InputFormat format, String input, boolean display)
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
        long current = handle;
        String[] result = NativeErrors.call(input, () -> NativeBridge.renderMathml(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
        if (result == null || result.length != 2) {
            throw new MathwrightException(ErrorCode.INTERNAL, "native MathML result shape mismatch");
        }
        return new MathmlResult(result[0], result[1]);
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
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.exportTextJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                target,
                input));
    }

    /** Builds a neutral speech/1 plan and basic English speech text as JSON. */
    public String speech(String input, RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        return speech(input.getBytes(StandardCharsets.UTF_8), options);
    }

    /** Builds a typed speech result with English text and the neutral speech/1 plan. */
    public SpeechResult speechResult(String input, RequestOptions options) throws MathwrightException {
        return SpeechResult.fromJson(speech(input, options));
    }

    /** Builds a typed speech result from input bytes. */
    public SpeechResult speechResult(byte[] input, RequestOptions options) throws MathwrightException {
        return SpeechResult.fromJson(speech(input, options));
    }

    /** Builds a neutral speech/1 plan and basic English speech text as JSON from bytes. */
    public synchronized String speech(byte[] input, RequestOptions options)
            throws MathwrightException {
        Objects.requireNonNull(input, "input");
        Objects.requireNonNull(options, "options");
        ensureOpen();
        long current = handle;
        return NativeErrors.call(input, () -> NativeBridge.speechJson(
                current,
                options.format().wireName(),
                options.display() ? 1 : 0,
                options.preamble(),
                encodeLimitsNullable(options.limits()),
                encodeWrapWidth(options),
                encodeWrapAlign(options),
                input));
    }

    /** Returns the compiled default resource limits. */
    public static Limits defaultLimits() throws MathwrightException {
        NativeBridge.ensureLoaded();
        long[] values = NativeErrors.call(NativeBridge::defaultLimits);
        return decodeLimits(values);
    }

    /** Resets resource limits to compiled defaults and clears the layout cache. */
    public synchronized void resetLimits() throws MathwrightException {
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.resetLimits(current);
            return null;
        });
    }

    /** Applies a named limits profile and clears the layout cache. */
    public synchronized void setLimitsProfile(LimitsProfile profile) throws MathwrightException {
        Objects.requireNonNull(profile, "profile");
        ensureOpen();
        long current = handle;
        NativeErrors.call(() -> {
            NativeBridge.setLimitsProfile(current, profile.wireName());
            return null;
        });
    }

    /** Returns the limits for a named profile. */
    public static Limits limitsForProfile(LimitsProfile profile) throws MathwrightException {
        Objects.requireNonNull(profile, "profile");
        NativeBridge.ensureLoaded();
        long[] values = NativeErrors.call(() -> NativeBridge.limitsForProfile(profile.wireName()));
        return decodeLimits(values);
    }

    /** Deserializes a postcard or JSON Scene using the engine fonts. */
    public synchronized MathwrightScene deserializeScene(byte[] data) throws MathwrightException {
        Objects.requireNonNull(data, "data");
        ensureOpen();
        long current = handle;
        long sceneHandle = NativeErrors.call(data, () -> NativeBridge.sceneDeserialize(current, data));
        return MathwrightScene.adopt(sceneHandle, null);
    }

    /** Lays out and renders TeX directly to an ARGB_8888 Android Bitmap. */
    public Bitmap renderBitmap(String tex) throws MathwrightException {
        return BitmapHelper.toBitmap(renderRgba(tex));
    }

    /** Lays out and renders TeX directly to an ARGB_8888 Android Bitmap. */
    public Bitmap renderBitmap(String tex, LayoutOptions layout, RgbaOptions options)
            throws MathwrightException {
        return BitmapHelper.toBitmap(renderRgba(tex, layout, options));
    }

    /** Lays out and renders TeX to SVG with default options. */
    public String renderSvg(String tex) throws MathwrightException {
        return renderSvg(tex, LayoutOptions.DEFAULT, SvgOptions.DEFAULT);
    }

    /** Lays out and renders TeX to SVG. */
    public String renderSvg(String tex, LayoutOptions layout, SvgOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderSvg(options);
        }
    }

    /** Lays out with request options and renders to SVG. */
    public String renderSvg(String tex, RequestOptions request, SvgOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, request)) {
            return scene.renderSvg(options);
        }
    }

    /** Lays out and renders TeX to straight RGBA pixels with default options. */
    public RgbaImage renderRgba(String tex) throws MathwrightException {
        return renderRgba(tex, LayoutOptions.DEFAULT, RgbaOptions.DEFAULT);
    }

    /** Lays out and renders TeX to straight RGBA pixels. */
    public RgbaImage renderRgba(String tex, LayoutOptions layout, RgbaOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.renderRgba(options);
        }
    }

    /** Lays out with request options and renders to straight RGBA pixels. */
    public RgbaImage renderRgba(String tex, RequestOptions request, RgbaOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, request)) {
            return scene.renderRgba(options);
        }
    }

    /** Lays out and renders TeX to JSON Canvas commands with default options. */
    public String sceneToCommands(String tex) throws MathwrightException {
        return sceneToCommands(tex, LayoutOptions.DEFAULT, DrawOptions.DEFAULT);
    }

    /** Lays out and converts TeX to JSON Canvas commands. */
    public String sceneToCommands(String tex, LayoutOptions layout, DrawOptions options)
            throws MathwrightException {
        Objects.requireNonNull(options, "options");
        try (MathwrightScene scene = layout(tex, layout)) {
            return scene.toCommands(options);
        }
    }

    /** Lays out with request options and converts to JSON Canvas commands. */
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

    /** Replaces or clears the active TeX preamble. */
    public synchronized void setPreamble(String preamble) throws MathwrightException {
        Objects.requireNonNull(preamble, "preamble");
        ensureOpen();
        long current = handle;
        byte[] source = preamble.getBytes(StandardCharsets.UTF_8);
        NativeErrors.call(source, () -> {
            NativeBridge.setPreamble(current, preamble);
            return null;
        });
    }

    private static double encodeWrapWidth(RequestOptions options) {
        return options.wrapWidth() == null ? 0.0 : options.wrapWidth();
    }

    private static int encodeWrapAlign(RequestOptions options) {
        return options.wrapAlign() == null ? WrapAlign.CENTER.wireValue() : options.wrapAlign().wireValue();
    }

    private static long[] encodeLimitsNullable(Limits limits) {
        return limits == null ? null : encodeLimits(limits);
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
