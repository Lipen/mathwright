package org.mathwright;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Map;
import java.util.Properties;

/** Dependency-free smoke suite for the Mathwright JVM host. */
public final class SmokeTests {
    private static int passed;

    private interface TestCase {
        void run(byte[] fontData, byte[] textFontData) throws Exception;
    }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static void equal(Object actual, Object expected, String message) {
        if (!java.util.Objects.equals(actual, expected)) {
            throw new AssertionError(message + ": expected=" + expected + ", actual=" + actual);
        }
    }

    private static MathwrightException expectMathwright(ErrorCode code, TestCaseBody body, String message)
            throws Exception {
        try {
            body.run();
        } catch (MathwrightException error) {
            if (code != null) {
                equal(error.status(), code, message + " status");
            }
            check(error.stage() != null && !error.stage().isEmpty(), message + " stage");
            check(error.code() != null && !error.code().isEmpty(), message + " code");
            check(error.kind() != null && !error.kind().isEmpty(), message + " kind");
            return error;
        }
        throw new AssertionError(message + ": expected MathwrightException");
    }

    private interface TestCaseBody {
        void run() throws Exception;
    }

    private static void test(String name, TestCase testCase, byte[] fontData, byte[] textFontData) {
        try {
            testCase.run(fontData, textFontData);
            passed++;
            System.out.println("ok " + name);
        } catch (Throwable error) {
            System.err.println("FAIL " + name + ": " + error);
            error.printStackTrace(System.err);
            throw new RuntimeException("JVM smoke test failed: " + name, error);
        }
    }

    private static byte[] utf8(String value) {
        return value.getBytes(StandardCharsets.UTF_8);
    }

    public static void main(String[] args) throws Exception {
        System.out.println("jvm-platform: " + NativeLibraryLoader.platformId());
        Path fontPath = args.length > 0
                ? Path.of(args[0])
                : Path.of("..", "fonts", "latinmodern-math.otf");
        byte[] fontData = Files.readAllBytes(fontPath);
        Path textFontPath = fontPath.resolveSibling("lmroman10-regular.otf");
        byte[] textFontData = Files.isRegularFile(textFontPath)
                ? Files.readAllBytes(textFontPath)
                : fontData;

        test("loader resolution and errors", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) {
                Properties properties = new Properties();
                properties.setProperty(NativeLibraryLoader.PROPERTY, "/definitely/missing/mathwright.so");
                try {
                    NativeLibraryLoader.resolve(properties, Map.of());
                    throw new AssertionError("missing property path should fail");
                } catch (MathwrightLoadException error) {
                    check(error.searched().stream().anyMatch(value -> value.contains("mathwright.so")),
                            "load error should list searched property path");
                    check(!error.platform().isEmpty(), "load error should list platform");
                }

                Map<String, String> environment = Map.of(
                        NativeLibraryLoader.ENV,
                        "/definitely/missing/from-env.so");
                try {
                    NativeLibraryLoader.resolve(new Properties(), environment);
                    throw new AssertionError("missing env path should fail");
                } catch (MathwrightLoadException error) {
                    check(error.searched().stream().anyMatch(value -> value.contains("from-env.so")),
                            "load error should list searched env path");
                }

                NativeLibraryLoader.ResolvedLibrary resolved =
                        NativeLibraryLoader.resolve(new Properties(), Map.of());
                check(Files.isRegularFile(resolved.path()), "classpath native library should extract");
                check(resolved.temporary(), "extracted native library should be temporary");
                try {
                    Files.deleteIfExists(resolved.path());
                } catch (Exception ignored) {
                    // Best effort cleanup of the probe extraction.
                }
            }
        }, fontData, textFontData);

        test("version capabilities and engine options", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                equal(ErrorCode.IO.code(), 12, "io status code");
                equal(ErrorCode.fromStatus(12), ErrorCode.IO, "io status mapping");
                equal(ErrorCode.values().length, 13, "status code count");
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    equal(engine.abiVersion(), 1, "abi version");
                    check(!engine.version().isEmpty(), "version string");
                    String capabilities = engine.capabilities();
                    check(capabilities.contains("\"schema_version\":\"capabilities/1\""), "capabilities schema");
                    check(capabilities.contains("\"host\":\"c-abi\""), "capabilities host");
                    check(capabilities.contains("\"limits\""), "capabilities limits");
                    check(capabilities.contains("\"limits_profiles\""), "capabilities limits profiles");
                    check(capabilities.contains("\"name\":\"untrusted\""), "capabilities untrusted profile");
                    check(capabilities.contains("\"outputs\""), "capabilities outputs");
                    check(capabilities.contains("\"serialized_access\":true"), "capabilities thread model");
                    check(!capabilities.contains("\"features\""), "capabilities omit features");
                    check(!capabilities.contains("\"operations\""), "capabilities omit operations");
                    check(!capabilities.contains("\"deviations\""), "capabilities omit deviations");
                    check(!capabilities.contains("\"internal\""), "capabilities omit internal versions");
                    check(!capabilities.contains("\"error_codes\""), "capabilities omit error codes");
                    check(!capabilities.contains("\"warning_codes\""), "capabilities omit warning codes");
                    check(!capabilities.contains("\"font_metrics\""), "capabilities omit font_metrics schema");
                    check(!capabilities.contains("\"name\":\"editor\""), "capabilities omit editor profile");
                }
                try (MathwrightEngine engine = new MathwrightEngine(new EngineOptions(17))) {
                    equal(engine.limits().maxCacheEntries(), 17L, "configured cache limit");
                }
            }
        }, fontData, textFontData);

        test("font layout serialization and scene lifecycle", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                MathwrightEngine engine = new MathwrightEngine();
                int fontId = engine.registerFont("lm-math", fontData);
                engine.setDefaultMathFont(fontId);
                MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY);
                SceneMetrics metrics = scene.metrics();
                check(metrics.width() > 1.0 && metrics.ascent() > 0.5 && metrics.descent() > 0.2,
                        "scene metrics should be positive");
                check(scene.itemCount() >= 3, "scene item count");
                check(scene.warningsJson().startsWith("["), "scene warnings JSON");
                byte[] json = scene.serialize(SceneFormat.JSON);
                check(json.length > 0 && new String(json, StandardCharsets.UTF_8).startsWith("{"),
                        "JSON scene serialization");
                byte[] postcard = scene.serialize(SceneFormat.POSTCARD);
                check(postcard.length > 8
                                && postcard[0] == 'M'
                                && postcard[1] == 'W'
                                && postcard[2] == 'S'
                                && postcard[3] == 'C',
                        "postcard scene magic");
                try (MathwrightScene decoded = engine.deserializeScene(postcard)) {
                    equal(decoded.metrics().width(), metrics.width(), "decoded width");
                }
                engine.close();
                check(scene.renderSvg().contains("<svg"), "scene should outlive its engine");
                scene.close();
                scene.close();
                try {
                    engine.version();
                    throw new AssertionError("closed engine should reject version");
                } catch (IllegalStateException expected) {
                    // Expected lifecycle error.
                }
            }
        }, fontData, textFontData);

        test("parse inspect measure and validate", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
                    check(parsed.contains("\"format\":\"tex\""), "parse JSON format");
                    check(parsed.contains("\"schema_version\":\"parsed-input/1\""), "parse schema version");
                    check(!engine.parse("\\frac{a+b}{c}").isEmpty(), "default TeX parse");
                    String typst = engine.parse("(a+b)/c", InputFormat.TYPST_MATH);
                    check(typst.contains("\"format\":\"typst-math\""), "typst parse");
                    String asciimath = engine.parse("(a+b)/c", InputFormat.ASCIIMATH);
                    check(asciimath.contains("\"format\":\"asciimath\""), "asciimath parse");
                    String omml = engine.parse(
                            "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>x</m:t></m:r></m:oMath>",
                            InputFormat.OMML);
                    check(omml.contains("\"format\":\"omml\""), "omml parse");
                    String inspected = engine.inspect("x^2", InputFormat.TEX, true);
                    check(inspected.contains("\"fonts\""), "inspect fonts section");
                    check(inspected.contains("\"schema_version\":\"inspection/1\""), "inspect schema");
                    String measured = engine.measure("x^2", InputFormat.TEX, true);
                    check(measured.contains("\"width\""), "measure JSON");
                    check(measured.contains("\"schema_version\":\"measurements/1\""), "measure schema");
                    String valid = engine.validate("x+1", InputFormat.TEX);
                    check(valid.contains("\"valid\":true"), "validate valid JSON");
                    String invalid = engine.validate("\\frac{", InputFormat.TEX);
                    check(invalid.contains("\"valid\":false"), "validate invalid JSON");
                    try (MathwrightScene mathmlScene = engine.layoutInput(
                            InputFormat.MATHML,
                            "<math><mi>x</mi></math>",
                            LayoutOptions.DEFAULT)) {
                        check(mathmlScene.metrics().width() > 0.0, "MathML layout");
                    }
                    MathmlResult mathml = engine.renderMathml(InputFormat.TEX, "x^2", false);
                    check(mathml.markup().contains("<math"), "MathML render");
                    check(mathml.warningsJson().startsWith("["), "MathML warnings JSON");
                    String exported = engine.exportText("tex", "\\frac{a+b}{c}", RequestOptions.DEFAULT);
                    check(exported.contains("\"format\":\"tex\""), "text export format");
                    check(exported.contains("\\frac{a + b}{c}"), "text export canonical TeX");
                    String speech = engine.speech("\\frac{a+b}{c}", RequestOptions.DEFAULT);
                    check(speech.contains("\"schema_version\":\"speech/1\""), "speech schema version");
                    check(speech.contains("\"text\":\""), "speech text");
                    check(speech.contains("\"warnings\""), "speech warnings");
                    String fragments = engine.inlineFragments("a+b=c", RequestOptions.DEFAULT);
                    check(fragments.contains("\"schema_version\":\"inline-fragments/1\""),
                            "inline fragments schema version");
                    check(fragments.contains("\"break_before\":\"priority\""),
                            "inline fragments break priority");
                    check(fragments.contains("\"paths\""), "inline fragments path data");
                    String regions = engine.sourceRegions("\\frac{a+b}{c}", RequestOptions.DEFAULT);
                    check(regions.contains("\"regions\""), "source regions list");
                    check(regions.contains("\"role\":\"row\""), "source regions role");
                    check(regions.contains("\"bounds\""), "source regions bounds");
                    check(MathwrightEngine.defaultLimits().maxInputBytes() > 4, "default limits");
                }
            }
        }, fontData, textFontData);

        test("render SVG RGBA and Canvas commands", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    String defaultSvg = engine.renderSvg("\\frac{a+b}{c}");
                    check(defaultSvg.contains("currentColor"), "SVG defaults to currentColor");
                    String svg = engine.renderSvg(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new SvgOptions(32.0, 0x000000FF));
                    check(svg.contains("<svg") && svg.contains("<path") && svg.contains("<rect"), "SVG render");
                    String resolvedSvg = engine.renderSvg(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new SvgOptions(32.0, 0x000000FF)
                                    .withColorMode(ColorMode.RESOLVED)
                                    .withBackground(0xFFFFFFFF)
                                    .withPrecisionDigits(2));
                    check(resolvedSvg.contains("<svg"), "resolved SVG render");
                    check(!resolvedSvg.contains("currentColor"), "resolved SVG has explicit colors");
                    RgbaImage image = engine.renderRgba(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new RgbaOptions(32.0, 0x000000FF));
                    check(image.width() > 10 && image.height() > 10, "RGBA dimensions");
                    equal(image.rgba().length, image.width() * image.height() * 4, "RGBA length");
                    equal(image.rowStride(), image.width() * 4, "RGBA row stride");
                    equal(image.pixelFormat(), RgbaImage.PIXEL_FORMAT_RGBA8, "RGBA pixel format");
                    equal(image.colorSpace(), RgbaImage.COLOR_SPACE_SRGB, "RGBA color space");
                    check(!image.premultiplied(), "RGBA straight by default");
                    boolean painted = false;
                    for (int index = 3; index < image.rgba().length; index += 4) {
                        if ((image.rgba()[index] & 0xFF) > 0) {
                            painted = true;
                            break;
                        }
                    }
                    check(painted, "RGBA has painted pixels");
                    try (MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY)) {
                        RgbaImage sized = scene.renderRgba(
                                new RgbaOptions(24.0, 0x000000FF)
                                        .withSize(40, 30)
                                        .withPremultiplied(true)
                                        .withBackground(0x00000000));
                        equal(sized.width(), 40, "explicit raster width");
                        equal(sized.height(), 30, "explicit raster height");
                        check(sized.premultiplied(), "premultiplied raster flag");
                        String commands = scene.toCommands(
                                new DrawOptions(32.0, 0x000000FF));
                        check(commands.contains("\"schema_version\":\"draw-commands/1\""), "commands schema");
                        check(commands.contains("\"units\":\"px\""), "commands px units");
                        check(commands.contains("\"paint\":\"resolved\""), "commands resolved paint");
                        check(commands.contains("\"items\""), "Canvas commands JSON");
                        String emCommands = scene.toCommands(
                                new DrawOptions(1.0, 0x000000FF)
                                        .withUnits(DrawUnits.EM)
                                        .withPaint(DrawPaint.THEME)
                                        .withPrecisionDigits(2));
                        check(emCommands.contains("\"units\":\"em\""), "commands em units");
                        check(emCommands.contains("\"paint\":\"theme\""), "commands theme paint");
                        check(emCommands.contains("currentColor"), "theme commands use currentColor");
                        check(!emCommands.contains("\"glyph\""), "commands omit glyph ids");
                        check(!emCommands.contains("\"font\""), "commands omit font fields");
                        SceneMetrics sceneMetrics = scene.metrics();
                        check(sceneMetrics.width() > 0.0 && sceneMetrics.ascent() > 0.0,
                                "scene metrics for placeholder");
                        String viewportCommands = scene.toCommands(
                                DrawOptions.DEFAULT.withViewport(0.0, 0.0, 10.0, 10.0).withCull(true));
                        check(viewportCommands.contains("\"width\":10"), "viewport width");
                        check(viewportCommands.contains("\"height\":10"), "viewport height");
                    }
                }
            }
        }, fontData, textFontData);

        test("limits cache and errors", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    Limits original = engine.limits();
                    check(original.maxInputBytes() == 4096, "default input limit");
                    engine.clearCache();
                    Limits tight = original.withMaxInputBytes(4);
                    engine.setLimits(tight);
                    try {
                        equal(engine.limits().maxInputBytes(), 4L, "updated input limit");
                        MathwrightException limitError = expectMathwright(
                                ErrorCode.RESOURCE_LIMIT,
                                () -> engine.parse("x+y+z", InputFormat.TEX),
                                "input limit");
                        equal(limitError.details().get("limit_name"), "input_bytes", "limit name");
                        equal(limitError.details().get("limit"), 4L, "limit value");
                        check(limitError.details().get("actual") instanceof Long actual && actual > 4,
                                "limit actual");
                    } finally {
                        engine.setLimits(original);
                    }
                    Limits outputTight = original.withMaxOutputBytes(8);
                    engine.setLimits(outputTight);
                    try {
                        MathwrightException outputError = expectMathwright(
                                ErrorCode.RESOURCE_LIMIT,
                                () -> engine.parse("x", InputFormat.TEX),
                                "output limit");
                        equal(outputError.details().get("limit_name"), "output_bytes", "output limit name");
                    } finally {
                        engine.setLimits(original);
                    }
                    engine.setLimits(original.withMaxPixels(1));
                    try {
                        try (MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY)) {
                            expectMathwright(
                                    ErrorCode.RESOURCE_LIMIT,
                                    () -> scene.renderRgba(new RgbaOptions(24.0, 0x000000FF)),
                                    "raster limit");
                        }
                    } finally {
                        engine.setLimits(original);
                    }
                    try {
                        engine.layout("x\0y", LayoutOptions.DEFAULT);
                        throw new AssertionError("NUL in TeX input should be rejected");
                    } catch (IllegalArgumentException expected) {
                        check(expected.getMessage().contains("NUL"), "NUL rejection message");
                    }
                    MathwrightException unsupported = expectMathwright(
                            ErrorCode.UNSUPPORTED,
                            () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT),
                            "unsupported command");
                    check(unsupported.stage() != null, "unsupported stage");
                    MathwrightException parseError = expectMathwright(
                            ErrorCode.PARSE,
                            () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT),
                            "parse error");
                    equal(parseError.stage(), "input", "parse stage");
                    equal(parseError.format(), "tex", "parse format");
                    equal(parseError.code(), "parse", "parse diagnostic code");
                    check(parseError.offset() != null, "parse offset");
                    check(parseError.span() != null, "parse span");
                    check(parseError.byteSpan() != null, "parse byte span");
                    MathwrightException invalidUtf8 = expectMathwright(
                            null,
                            () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}, InputFormat.TEX),
                            "invalid UTF-8");
                    check(invalidUtf8.status() != ErrorCode.OK, "invalid UTF-8 code");
                    String astCjk = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                            + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\","
                            + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
                    MathwrightException missingGlyph = expectMathwright(
                            ErrorCode.MISSING_GLYPH,
                            () -> engine.measure(astCjk, InputFormat.AST_JSON, false),
                            "missing glyph");
                    equal(missingGlyph.details().get("glyph_code_point"), 0x4E2DL, "missing glyph code point");
                    check(missingGlyph.details().get("glyph_font") instanceof Long, "missing glyph font id");
                    check(missingGlyph.details().get("context") instanceof String context && !context.isEmpty(),
                            "missing glyph context");
                }
            }
        }, fontData, textFontData);

        test("UTF-16 spans and limits profiles", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    String source = "中\n\\frac{a";
                    MathwrightException spanError = expectMathwright(
                            ErrorCode.PARSE,
                            () -> engine.layout(source, LayoutOptions.DEFAULT),
                            "utf16 span error");
                    check(spanError.byteSpan() != null, "byte span supplied");
                    check(spanError.offset() != null && spanError.span() != null, "utf16 span supplied");
                    long[] expected = SourceSpans.utf16Span(
                            utf8(source), spanError.byteSpan().start(), spanError.byteSpan().end());
                    equal(spanError.offset(), expected[0], "utf16 offset");
                    equal(spanError.span(), expected[1], "utf16 span length");
                    check(spanError.line() >= 1, "error line");
                    check(spanError.column() >= 1, "error column");

                    Limits original = engine.limits();
                    equal(original, MathwrightEngine.defaultLimits(), "default limits roundtrip");
                    Limits untrusted = MathwrightEngine.limitsForProfile(LimitsProfile.UNTRUSTED);
                    equal(untrusted.maxInputBytes(), 16L * 1024L, "untrusted input bytes");
                    equal(untrusted.maxNodes(), 4096L, "untrusted nodes");
                    equal(LimitsProfile.values().length, 2, "limits profile count");
                    engine.setLimitsProfile(LimitsProfile.UNTRUSTED);
                    equal(engine.limits().maxInputBytes(), untrusted.maxInputBytes(), "profile applied");
                    engine.setLimitsProfile(LimitsProfile.DEFAULT);
                    equal(engine.limits(), original, "default profile applied");
                    engine.resetLimits();
                    equal(engine.limits(), original, "limits reset");
                }
            }
        }, fontData, textFontData);

        test("request options and inspection filter", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    RequestOptions macro = RequestOptions.DEFAULT
                            .withPreamble("\\newcommand{\\R}{\\mathbb{R}}");
                    check(engine.validate("\\R", macro).contains("\"valid\":true"),
                            "request preamble macro valid");
                    check(engine.validate("\\R").contains("\"valid\":false"),
                            "request preamble does not leak");
                    MathwrightScene macroScene = engine.layout("\\R", macro);
                    check(macroScene.metrics().width() > 0.0, "layout with request preamble");
                    macroScene.close();
                    String wrapSource = "a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p+q+r+s+t+u+v+w+x+y+z";
                    try (MathwrightScene plain = engine.layout(wrapSource, LayoutOptions.DISPLAY);
                            MathwrightScene wrapped = engine.layout(
                                    wrapSource,
                                    RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0))) {
                        check(wrapped.metrics().width() < plain.metrics().width(),
                                "request wrap width narrows display layout");
                        check(wrapped.metrics().ascent() + wrapped.metrics().descent()
                                        > plain.metrics().ascent() + plain.metrics().descent(),
                                "request wrap width adds lines");
                    }
                    try (MathwrightScene centered = engine.layout(
                                    wrapSource,
                                    RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0)
                                            .withWrapAlign(WrapAlign.CENTER));
                            MathwrightScene left = engine.layout(
                                    wrapSource,
                                    RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0)
                                            .withWrapAlign(WrapAlign.LEFT))) {
                        check(!Arrays.equals(centered.serialize(SceneFormat.JSON), left.serialize(SceneFormat.JSON)),
                                "wrap align changes line positions");
                    }

                    RequestOptions onlyTex = RequestOptions.DEFAULT;
                    equal(onlyTex.format(), InputFormat.TEX, "default request format");
                    String autoAst = engine.parse(
                            "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                                    + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"x\","
                                    + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}",
                            RequestOptions.DEFAULT.withFormat(InputFormat.AUTO));
                    check(autoAst.contains("\"format\":\"ast-json\""), "explicit auto format");
                    RequestOptions texExplicit = RequestOptions.DEFAULT.withFormat(InputFormat.TEX);
                    String texParsed = engine.parse("{\"x\":1}", texExplicit);
                    check(texParsed.contains("\"format\":\"tex\""), "explicit tex format");

                    Limits tight = engine.limits().withMaxInputBytes(4);
                    RequestOptions limited = RequestOptions.DEFAULT.withLimits(tight);
                    MathwrightException limitError = expectMathwright(
                            ErrorCode.RESOURCE_LIMIT,
                            () -> engine.parse("x+y+z", limited),
                            "request limits override");
                    equal(limitError.details().get("limit"), 4L, "request limit value");
                    equal(engine.limits().maxInputBytes(), 4096L, "request limits do not change engine");
                    check(engine.parse("x+y+z").contains("\"format\":\"tex\""),
                            "engine limits unchanged after request");

                    String filtered = engine.inspect(
                            "\\frac{a+b}{c}",
                            RequestOptions.DEFAULT,
                            InspectOptions.DEFAULT.withSections("document").withLimit(1).withOffset(0));
                    check(filtered.contains("\"document\""), "filtered inspect keeps document");
                    check(!filtered.contains("\"fonts\""), "filtered inspect drops fonts");
                    check(filtered.contains("\"pagination\""), "filtered inspect pagination");
                    String defaultInspect = engine.inspect("\\frac{a+b}{c}");
                    check(defaultInspect.contains("\"fonts\""), "default inspect keeps fonts");
                }
            }
        }, fontData, textFontData);

        test("font fallback chain and fonts report", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int mathId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(mathId);
                    int textId = engine.registerTextFont("lm-text", textFontData);
                    int altId = engine.registerTextFont("lm-text-alt", textFontData);
                    engine.setDefaultTextFont(textId);
                    String fonts = engine.fonts();
                    check(fonts.contains("\"schema_version\":\"fonts/1\""), "fonts schema");
                    check(fonts.contains("\"role\":\"text\""), "fonts text role");
                    check(fonts.contains("\"default_text_font_id\":" + textId), "fonts default text id");
                    engine.addTextFontFallback(altId);
                    String withFallback = engine.fonts();
                    check(withFallback.contains("\"text_font_fallbacks\":[" + altId + "]"),
                            "fallback chain in fonts report");
                    engine.setTextFontFallbacks(altId);
                    check(engine.fonts().contains("\"text_font_fallbacks\":[" + altId + "]"),
                            "explicit fallback chain");
                    expectMathwright(
                            ErrorCode.INVALID_ARGUMENT,
                            () -> engine.setTextFontFallbacks(mathId),
                            "math font rejected as text fallback");
                    expectMathwright(
                            ErrorCode.INVALID_ARGUMENT,
                            () -> engine.setTextFontFallbacks(altId, altId),
                            "duplicate fallback rejected");
                    engine.clearTextFontFallbacks();
                    check(engine.fonts().contains("\"text_font_fallbacks\":[]"),
                            "cleared fallback chain");
                    try (MathwrightScene scene = engine.layout("\\text{ab}")) {
                        check(scene.itemCount() >= 2, "text layout with fallback fonts");
                    }
                }
            }
        }, fontData, textFontData);

        test("scene warnings", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    try (MathwrightScene warningScene = engine.layout("\\text{中}", LayoutOptions.DEFAULT)) {
                        check(warningScene.warningsJson().contains("missing glyph"),
                                "scene warnings carry layout warning");
                    }
                }
            }
        }, fontData, textFontData);

        test("multiple engines determinism and RGBA channels", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                String formula = "\\textcolor{red}{x}";
                String svgA;
                byte[] rgbaA;
                try (MathwrightEngine first = new MathwrightEngine()) {
                    int firstFont = first.registerFont("lm-math", fontData);
                    first.setDefaultMathFont(firstFont);
                    svgA = first.renderSvg(formula, LayoutOptions.DEFAULT, new SvgOptions(32.0, 0x000000FF));
                    rgbaA = first.renderRgba(formula, LayoutOptions.DEFAULT, new RgbaOptions(32.0, 0x000000FF)).rgba();
                    check(findRedPixel(rgbaA), "RGBA channel order should keep red text red");
                    RgbaImage image = first.renderRgba(formula);
                    byte[] copy = image.rgba();
                    copy[0] ^= 0x7F;
                    check(image.rgba()[0] != copy[0], "RgbaImage accessor must return a copy");
                }
                try (MathwrightEngine second = new MathwrightEngine()) {
                    int secondFont = second.registerFont("lm-math", fontData);
                    second.setDefaultMathFont(secondFont);
                    String svgB = second.renderSvg(
                            formula,
                            LayoutOptions.DEFAULT,
                            new SvgOptions(32.0, 0x000000FF));
                    byte[] rgbaB = second.renderRgba(
                            formula,
                            LayoutOptions.DEFAULT,
                            new RgbaOptions(32.0, 0x000000FF)).rgba();
                    equal(svgB, svgA, "SVG determinism across engines");
                    check(Arrays.equals(rgbaB, rgbaA), "RGBA determinism across engines");
                }
            }
        }, fontData, textFontData);

        test("load failure property address", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                String key = NativeLibraryLoader.PROPERTY;
                String previous = System.getProperty(key);
                try {
                    System.setProperty(key, "/definitely/missing/mathwright-jvm-test.so");
                    try {
                        new MathwrightEngine();
                        throw new AssertionError("missing native library should fail");
                    } catch (MathwrightLoadException error) {
                        check(error.searched().stream().anyMatch(path -> path.contains("mathwright-jvm-test.so")),
                                "engine load exception lists searched path");
                    }
                } finally {
                    if (previous == null) {
                        System.clearProperty(key);
                    } else {
                        System.setProperty(key, previous);
                    }
                }
            }
        }, fontData, textFontData);

        test("preamble set replace and clear", new TestCase() {
            @Override
            public void run(byte[] fontData, byte[] textFontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
                    check(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":true"),
                            "preamble macro valid");
                    MathwrightException invalid = expectMathwright(
                            ErrorCode.FRONTEND,
                            () -> engine.setPreamble("\\newcommand{\\a}{x}\\newcommand{\\a}{y}"),
                            "invalid preamble");
                    check(invalid.getMessage().contains("already defined"), "invalid preamble message");
                    check(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":true"),
                            "failed preamble keeps previous state");
                    String mathmlBefore = engine.validate(
                            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
                            InputFormat.MATHML);
                    engine.setPreamble("");
                    check(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":false"),
                            "empty preamble clears macro");
                    engine.setPreamble("\\newcommand{\\Q}{q}");
                    String mathmlAfter = engine.validate(
                            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
                            InputFormat.MATHML);
                    equal(mathmlAfter, mathmlBefore, "preamble does not affect mathml");
                    try {
                        engine.setPreamble("x\0y");
                        throw new AssertionError("NUL in preamble should be rejected");
                    } catch (IllegalArgumentException expected) {
                        check(expected.getMessage().contains("NUL"), "NUL rejection message");
                    }
                }
            }
        }, fontData, textFontData);

        System.out.println("jvm-smoke: ok (" + passed + " tests)");
    }

    private static boolean findRedPixel(byte[] rgba) {
        for (int index = 0; index + 3 < rgba.length; index += 4) {
            int red = rgba[index] & 0xFF;
            int green = rgba[index + 1] & 0xFF;
            int blue = rgba[index + 2] & 0xFF;
            int alpha = rgba[index + 3] & 0xFF;
            if (alpha > 200 && red > 180 && green < 80 && blue < 80) {
                return true;
            }
        }
        return false;
    }
}
