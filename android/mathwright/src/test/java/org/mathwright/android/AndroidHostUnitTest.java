package org.mathwright.android;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import org.junit.Test;

/** Local JVM unit tests for the Android host API against a host-built JNI library. */
public final class AndroidHostUnitTest {
    private interface Body {
        void run() throws Exception;
    }

    private static String fontPath() {
        String path = System.getProperty("mathwright.test.font");
        assertNotNull("mathwright.test.font must be set", path);
        return path;
    }

    private static byte[] font() throws Exception {
        return FontLoader.readPath(fontPath());
    }

    private static byte[] textFont() throws Exception {
        Path textPath = Path.of(fontPath()).resolveSibling("lmroman10-regular.otf");
        return FontLoader.readPath(textPath.toString());
    }

    private static MathwrightException expectError(String message, Body body) throws Exception {
        try {
            body.run();
        } catch (MathwrightException error) {
            return error;
        }
        throw new AssertionError(message + ": expected MathwrightException");
    }

    private static void configureFont(MathwrightEngine engine) throws Exception {
        int fontId = engine.registerFont("lm-math", font());
        engine.setDefaultMathFont(fontId);
    }

    @Test
    public void versionCapabilitiesAndOptions() throws Exception {
        assertEquals(12, ErrorCode.IO.code());
        assertEquals(ErrorCode.IO, ErrorCode.fromStatus(12));
        assertEquals(13, ErrorCode.values().length);
        try (MathwrightEngine engine = new MathwrightEngine()) {
            assertEquals(1, engine.abiVersion());
            assertFalse(engine.version().isEmpty());
            String json = engine.capabilities().json();
            assertTrue(json.contains("\"schema_version\":\"capabilities/1\""));
            assertTrue(json.contains("\"host\":\"android-jni\""));
            assertTrue(json.contains("\"outputs\":[\"svg\",\"rgba\",\"canvas-commands\",\"mathml\",\"tex\",\"unicodemath\",\"omml\",\"speech\",\"inline-fragments\"]"));
            assertTrue(json.contains("\"serialized_access\":true"));
            assertFalse(json.contains("\"features\""));
            assertFalse(json.contains("\"operations\""));
            assertFalse(json.contains("\"deviations\""));
            assertFalse(json.contains("\"internal\""));
            assertFalse(json.contains("\"error_codes\""));
            assertFalse(json.contains("\"warning_codes\""));
            assertFalse(json.contains("\"font_metrics\""));
            assertTrue(json.contains("\"limits\""));
            assertTrue(json.contains("\"limits_profiles\""));
            assertTrue(json.contains("\"name\":\"untrusted\""));
            assertFalse(json.contains("\"name\":\"editor\""));
        }
        try (MathwrightEngine engine = new MathwrightEngine(new EngineOptions(17))) {
            assertEquals(17L, engine.limits().maxCacheEntries());
        }
        assertThrows(IllegalArgumentException.class, () -> new EngineOptions(-1));
        assertEquals("mathwright_ffi", NativeBridge.LIBRARY_NAME);
        assertEquals("libmathwright_ffi.so", NativeBridge.libraryFileName());
    }

    @Test
    public void fontLayoutSerializationAndSceneLifecycle() throws Exception {
        MathwrightEngine engine = new MathwrightEngine();
        configureFont(engine);
        MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY);
        SceneMetrics metrics = scene.metrics();
        assertTrue(metrics.width() > 1.0);
        assertTrue(metrics.ascent() > 0.5);
        assertTrue(metrics.descent() > 0.2);
        assertTrue(scene.itemCount() >= 3);
        assertTrue(scene.warningsJson().startsWith("["));

        byte[] json = scene.serialize(SceneFormat.JSON);
        assertTrue(new String(json, StandardCharsets.UTF_8).startsWith("{"));
        byte[] postcard = scene.serialize(SceneFormat.POSTCARD);
        assertTrue(postcard.length > 8);
        assertEquals('M', postcard[0]);
        assertEquals('W', postcard[1]);
        assertEquals('S', postcard[2]);
        assertEquals('C', postcard[3]);
        try (MathwrightScene decoded = engine.deserializeScene(postcard)) {
            assertEquals(metrics.width(), decoded.metrics().width(), 0.0);
        }

        engine.close();
        assertTrue(scene.renderSvg().contains("<svg"));
        assertTrue(scene.toCommands().contains("\"items\""));
        scene.close();
        scene.close();
        assertThrows(IllegalStateException.class, scene::metrics);
        assertThrows(IllegalStateException.class, engine::version);
        assertThrows(IllegalStateException.class, () -> engine.layout("x"));
        engine.close();
    }

    @Test
    public void parseInspectMeasureAndValidate() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
            assertTrue(parsed.contains("\"format\":\"tex\""));
            assertTrue(parsed.contains("\"schema_version\":\"parsed-input/1\""));
            assertFalse(engine.parse("\\frac{a+b}{c}").isEmpty());
            String typst = engine.parse("(a+b)/c", InputFormat.TYPST_MATH);
            assertTrue(typst.contains("\"format\":\"typst-math\""));
            String asciimath = engine.parse("(a+b)/c", InputFormat.ASCIIMATH);
            assertTrue(asciimath.contains("\"format\":\"asciimath\""));
            String inspected = engine.inspect("x^2", InputFormat.TEX, true);
            assertTrue(inspected.contains("\"fonts\""));
            assertTrue(inspected.contains("\"schema_version\":\"inspection/1\""));
            assertTrue(engine.measure("x^2", InputFormat.TEX, true).contains("\"width\""));
            assertTrue(engine.validate("x+1", InputFormat.TEX).contains("\"valid\":true"));
            assertTrue(engine.validate("\\frac{", InputFormat.TEX).contains("\"valid\":false"));

            MathmlResult mathml = engine.renderMathml(InputFormat.TEX, "x^2", false);
            assertTrue(mathml.markup().contains("<math"));
            assertTrue(mathml.warningsJson().startsWith("["));
            String exported = engine.exportText("tex", "\\frac{a+b}{c}", RequestOptions.DEFAULT);
            String speech = engine.speech("\\frac{a+b}{c}", RequestOptions.DEFAULT);
            assertTrue(speech.contains("\"schema_version\":\"speech/1\""));
            assertTrue(speech.contains("\"text\":\""));
            assertTrue(speech.contains("\"warnings\""));
            SpeechResult speechResult = engine.speechResult("\\frac{a+b}{c}", RequestOptions.DEFAULT);
            assertEquals(
                    "the fraction with numerator a plus b and denominator c",
                    speechResult.text());
            assertTrue(speechResult.documentJson().contains("\"schema_version\":\"speech/1\""));
            assertTrue(speechResult.warnings().isEmpty());
            assertTrue(exported.contains("\"format\":\"tex\""));
            assertTrue(exported.contains("\\frac{a + b}{c}"));
            String fragments = engine.inlineFragments("a+b=c", RequestOptions.DEFAULT);
            InlineFragmentsResult typedFragments = engine.inlineFragmentsResult("a+b=c", RequestOptions.DEFAULT);
            assertEquals("inline-fragments/1", typedFragments.schemaVersion());
            assertEquals(5, typedFragments.fragments().size());
            assertEquals("priority", typedFragments.gaps().get(2).breakBefore());
            assertTrue(typedFragments.fragments().get(0).paths().size() > 0);
            assertTrue(fragments.contains("\"schema_version\":\"inline-fragments/1\""));
            assertTrue(fragments.contains("\"break_before\":\"priority\""));
            assertTrue(fragments.contains("\"paths\""));
            String regions = engine.sourceRegions("\\frac{a+b}{c}", RequestOptions.DEFAULT);
            assertTrue(regions.contains("\"regions\""));
            assertTrue(regions.contains("\"role\":\"row\""));
            assertTrue(regions.contains("\"bounds\""));

            MathwrightException invalidUtf8 = expectError(
                    "invalid UTF-8",
                    () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}));
            assertFalse(invalidUtf8.status() == ErrorCode.OK);
            assertFalse(invalidUtf8.code().isEmpty());

            MathwrightException empty = expectError(
                    "empty input",
                    () -> engine.parse(new byte[0]));
            assertEquals(ErrorCode.INVALID_ARGUMENT, empty.status());

            MathwrightException unsupported = expectError(
                    "unsupported command",
                    () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.UNSUPPORTED, unsupported.status());

            MathwrightException parseError = expectError(
                    "parse error",
                    () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.PARSE, parseError.status());
            assertEquals("parse", parseError.code());
            assertEquals("input", parseError.stage());
            assertEquals("tex", parseError.format());
            assertNotNull(parseError.offset());
            assertNotNull(parseError.span());
            assertNotNull(parseError.byteSpan());

            String astCjk = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                    + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\","
                    + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
            MathwrightException missingGlyph = expectError(
                    "missing glyph",
                    () -> engine.measure(astCjk, InputFormat.AST_JSON, false));
            assertEquals(ErrorCode.MISSING_GLYPH, missingGlyph.status());
            assertEquals(0x4E2DL, missingGlyph.details().get("glyph_code_point"));
            assertNotNull(missingGlyph.details().get("context"));

            MathwrightException badFont = expectError(
                    "malformed font",
                    () -> engine.registerFont("broken", new byte[] {0, 1, 2, 3}));
            assertEquals(ErrorCode.FONT, badFont.status());

            assertThrows(NullPointerException.class, () -> engine.parse((String) null, InputFormat.TEX));
            assertThrows(NullPointerException.class, () -> engine.registerFont("lm", (byte[]) null));
        }
    }

    @Test
    public void renderSvgRgbaCommandsAndRgbaValidation() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            String defaultSvg = engine.renderSvg("\\frac{a+b}{c}");
            assertTrue(defaultSvg.contains("currentColor"));
            SvgOptions svgOptions = new SvgOptions(32.0, 0x000000FF);
            String svg = engine.renderSvg("\\frac{a+b}{c}", LayoutOptions.DISPLAY, svgOptions);
            assertTrue(svg.contains("<svg"));
            assertTrue(svg.contains("<path"));
            assertTrue(svg.contains("<rect"));
            String resolvedSvg = engine.renderSvg(
                    "\\frac{a+b}{c}",
                    LayoutOptions.DISPLAY,
                    svgOptions.withColorMode(ColorMode.RESOLVED)
                            .withBackground(0xFFFFFFFF)
                            .withPrecisionDigits(2));
            assertFalse(resolvedSvg.contains("currentColor"));
            assertTrue(resolvedSvg.contains("<svg"));

            RgbaOptions rgbaOptions = new RgbaOptions(32.0, 0x000000FF);
            RgbaImage image = engine.renderRgba("\\frac{a+b}{c}", LayoutOptions.DISPLAY, rgbaOptions);
            assertTrue(image.width() > 10);
            assertTrue(image.height() > 10);
            assertEquals(image.width() * image.height() * 4, image.rgba().length);
            assertEquals(image.width() * 4, image.rowStride());
            assertEquals(RgbaImage.PIXEL_FORMAT_RGBA8, image.pixelFormat());
            assertEquals(RgbaImage.COLOR_SPACE_SRGB, image.colorSpace());
            assertFalse(image.premultiplied());
            boolean painted = false;
            for (int index = 3; index < image.rgba().length; index += 4) {
                if ((image.rgba()[index] & 0xFF) > 0) {
                    painted = true;
                    break;
                }
            }
            assertTrue(painted);

            try (MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY)) {
                RgbaImage sized = scene.renderRgba(rgbaOptions
                        .withSize(40, 30)
                        .withPremultiplied(true)
                        .withBackground(0x00000000));
                assertEquals(40, sized.width());
                assertEquals(30, sized.height());
                assertTrue(sized.premultiplied());

                String commands = scene.toCommands(new DrawOptions(32.0, 0x000000FF));
                assertTrue(commands.contains("\"schema_version\":\"draw-commands/1\""));
                assertTrue(commands.contains("\"units\":\"px\""));
                assertTrue(commands.contains("\"paint\":\"resolved\""));
                assertTrue(commands.contains("\"items\""));
                String emCommands = scene.toCommands(new DrawOptions(1.0, 0x000000FF)
                        .withUnits(DrawUnits.EM)
                        .withPaint(DrawPaint.THEME)
                        .withPrecisionDigits(2));
                assertTrue(emCommands.contains("\"units\":\"em\""));
                assertTrue(emCommands.contains("\"paint\":\"theme\""));
                assertTrue(emCommands.contains("currentColor"));
                assertFalse(emCommands.contains("\"glyph\""));
                assertFalse(emCommands.contains("\"font\""));
                SceneMetrics sceneMetrics = scene.metrics();
                assertTrue(sceneMetrics.width() > 0.0 && sceneMetrics.ascent() > 0.0);
                String viewportCommands = scene.toCommands(
                        DrawOptions.DEFAULT.withViewport(0.0, 0.0, 10.0, 10.0).withCull(true));
                assertTrue(viewportCommands.contains("\"width\":10"));
                assertTrue(viewportCommands.contains("\"height\":10"));
            }

            byte[] copy = image.rgba();
            copy[0] ^= 0x7F;
            assertFalse(Arrays.equals(copy, image.rgba()));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(2, 1, 4, 1, 1, false, new byte[4]));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(2, 1, 8, 1, 1, false, new byte[12]));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(1, 1, 2, 1, 1, false, new byte[4]));
        }
    }

    @Test
    public void limitsCacheAndHandleErrors() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            Limits original = engine.limits();
            assertEquals(4096L, original.maxInputBytes());
            Limits custom = new Limits(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
            engine.setLimits(custom);
            assertEquals(custom, engine.limits());
            engine.setLimits(original);
            engine.clearCache();

            Limits tight = original.withMaxInputBytes(4);
            engine.setLimits(tight);
            try {
                assertEquals(4L, engine.limits().maxInputBytes());
                MathwrightException limit = expectError(
                        "input limit",
                        () -> engine.parse("x+y+z", InputFormat.TEX));
                assertEquals(ErrorCode.RESOURCE_LIMIT, limit.status());
                assertEquals("input_bytes", limit.details().get("limit_name"));
                assertEquals(4L, limit.details().get("limit"));
                assertTrue((Long) limit.details().get("actual") > 4);
            } finally {
                engine.setLimits(original);
            }

            engine.setLimits(original.withMaxOutputBytes(8));
            try {
                MathwrightException outputLimit = expectError(
                        "output limit",
                        () -> engine.parse("x", InputFormat.TEX));
                assertEquals(ErrorCode.RESOURCE_LIMIT, outputLimit.status());
                assertEquals("output_bytes", outputLimit.details().get("limit_name"));
            } finally {
                engine.setLimits(original);
            }

            engine.setLimits(original.withMaxPixels(1));
            try (MathwrightScene limited = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY)) {
                MathwrightException rasterLimit = expectError(
                        "raster limit",
                        () -> limited.renderRgba(new RgbaOptions(24.0, 0x000000FF)));
                assertEquals(ErrorCode.RESOURCE_LIMIT, rasterLimit.status());
            } finally {
                engine.setLimits(original);
            }

            MathwrightException nulError = expectError(
                    "NUL string",
                    () -> engine.layout("x\0y", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.INVALID_ARGUMENT, nulError.status());

            Limits smallFont = original.withMaxFontBytes(16);
            engine.setLimits(smallFont);
            try {
                MathwrightException limit = expectError(
                        "font byte limit",
                        () -> engine.registerFont("too-large", font()));
                assertEquals(ErrorCode.RESOURCE_LIMIT, limit.status());
            } finally {
                engine.setLimits(original);
            }

            Limits smallRaster = original.withMaxPixels(16).withMaxDimensionPx(4);
            engine.setLimits(smallRaster);
            assertEquals(16L, engine.limits().maxPixels());
            assertEquals(4L, engine.limits().maxDimensionPx());
            engine.setLimits(original);

            assertThrows(IllegalArgumentException.class, () -> original.withMaxInputBytes(-1));
            assertThrows(IllegalArgumentException.class, () -> new Limits(
                    -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0));
        }

        NativeFailure engineHandle = assertThrows(
                NativeFailure.class,
                () -> NativeBridge.destroyEngine(0));
        assertTrue(engineHandle.getMessage().contains("engine handle is null or closed"));
        NativeFailure sceneHandle = assertThrows(
                NativeFailure.class,
                () -> NativeBridge.sceneMetrics(0));
        assertTrue(sceneHandle.getMessage().contains("scene handle is null or closed"));
        NativeFailure profileHandle = assertThrows(
                NativeFailure.class,
                () -> NativeBridge.setLimitsProfile(0, "default"));
        assertTrue(profileHandle.getMessage().contains("engine handle is null or closed"));

        NativeFailure parsedFailure = new NativeFailure(
                4,
                "missing_glyph",
                "font",
                "missing glyph: U+4E2D",
                3,
                4,
                1,
                1,
                "tex",
                null,
                "{\"context\":\"script\"}");
        MathwrightException parsed = parsedFailure.toException("中x".getBytes(StandardCharsets.UTF_8));
        assertEquals(ErrorCode.MISSING_GLYPH, parsed.status());
        assertEquals("missing_glyph", parsed.code());
        assertEquals("missing_glyph", parsed.kind());
        assertEquals("font", parsed.stage());
        assertEquals("tex", parsed.format());
        assertEquals("{\"context\":\"script\"}", parsed.detailsJson());
        assertEquals("script", parsed.details().get("context"));
        assertEquals(Long.valueOf(1L), parsed.offset());
        assertEquals(Long.valueOf(1L), parsed.span());
        assertEquals(new ByteSpan(3, 4), parsed.byteSpan());

        NativeFailure offsetFailure = new NativeFailure(
                2, "parse", "input", "parse error",
                0, 3, 1, 1, "tex", null, null);
        MathwrightException offset = offsetFailure.toException("中".getBytes(StandardCharsets.UTF_8));
        assertEquals(ErrorCode.PARSE, offset.status());
        assertEquals("parse", offset.code());
        assertEquals(Long.valueOf(0L), offset.offset());
        assertEquals(Long.valueOf(1L), offset.span());
        assertEquals(new ByteSpan(0, 3), offset.byteSpan());
    }

    @Test
    public void limitsProfilesRequestOptionsAndInspectFilters() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            Limits original = engine.limits();
            assertEquals(original, MathwrightEngine.defaultLimits());
            Limits untrusted = MathwrightEngine.limitsForProfile(LimitsProfile.UNTRUSTED);
            assertEquals(16L * 1024L, untrusted.maxInputBytes());
            assertEquals(4096L, untrusted.maxNodes());
            assertEquals(2, LimitsProfile.values().length);
            engine.setLimitsProfile(LimitsProfile.UNTRUSTED);
            assertEquals(untrusted.maxInputBytes(), engine.limits().maxInputBytes());
            engine.setLimitsProfile(LimitsProfile.DEFAULT);
            assertEquals(original, engine.limits());
            engine.resetLimits();
            assertEquals(original, engine.limits());

            RequestOptions macro = RequestOptions.DEFAULT
                    .withPreamble("\\newcommand{\\R}{\\mathbb{R}}");
            assertTrue(engine.validate("\\R", macro).contains("\"valid\":true"));
            assertTrue(engine.validate("\\R").contains("\"valid\":false"));
            try (MathwrightScene macroScene = engine.layout("\\R", macro)) {
                assertTrue(macroScene.metrics().width() > 0.0);
            }
            String wrapSource = "a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p+q+r+s+t+u+v+w+x+y+z";
            try (MathwrightScene plain = engine.layout(wrapSource, new RequestOptions(
                            InputFormat.TEX, true, null, null));
                    MathwrightScene wrapped = engine.layout(
                            wrapSource,
                            RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0))) {
                assertTrue(wrapped.metrics().width() < plain.metrics().width());
                assertTrue(wrapped.metrics().ascent() + wrapped.metrics().descent()
                        > plain.metrics().ascent() + plain.metrics().descent());
            }
            try (MathwrightScene centered = engine.layout(
                            wrapSource,
                            RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0)
                                    .withWrapAlign(WrapAlign.CENTER));
                    MathwrightScene left = engine.layout(
                            wrapSource,
                            RequestOptions.DEFAULT.withDisplay(true).withWrapWidth(8.0)
                                    .withWrapAlign(WrapAlign.LEFT))) {
                assertFalse(java.util.Arrays.equals(
                        centered.serialize(SceneFormat.JSON), left.serialize(SceneFormat.JSON)));
            }

            String ast = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                    + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"x\","
                    + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
            assertTrue(engine.parse(ast, RequestOptions.DEFAULT.withFormat(InputFormat.AUTO))
                    .contains("\"format\":\"ast-json\""));
            assertTrue(engine.parse("{\"x\":1}", RequestOptions.DEFAULT.withFormat(InputFormat.TEX))
                    .contains("\"format\":\"tex\""));

            RequestOptions limited = RequestOptions.DEFAULT
                    .withLimits(original.withMaxInputBytes(4));
            MathwrightException limitError = expectError(
                    "request limit override",
                    () -> engine.parse("x+y+z", limited));
            assertEquals(ErrorCode.RESOURCE_LIMIT, limitError.status());
            assertEquals(4L, limitError.details().get("limit"));
            assertEquals(4096L, engine.limits().maxInputBytes());

            String filtered = engine.inspect(
                    "\\frac{a+b}{c}",
                    RequestOptions.DEFAULT,
                    InspectOptions.DEFAULT.withSections("document").withLimit(1).withOffset(0));
            assertTrue(filtered.contains("\"document\""));
            assertFalse(filtered.contains("\"fonts\""));
            assertTrue(filtered.contains("\"pagination\""));
            assertTrue(engine.inspect("\\frac{a+b}{c}").contains("\"fonts\""));
        }
    }

    @Test
    public void fontFallbackChainAndFontsReport() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            int mathId = engine.registerFont("lm-math", font());
            engine.setDefaultMathFont(mathId);
            int textId = engine.registerTextFont("lm-text", textFont());
            int altId = engine.registerTextFont("lm-text-alt", textFont());
            engine.setDefaultTextFont(textId);
            String fonts = engine.fonts();
            assertTrue(fonts.contains("\"schema_version\":\"fonts/1\""));
            assertTrue(fonts.contains("\"role\":\"text\""));
            assertTrue(fonts.contains("\"default_text_font_id\":" + textId));
            engine.addTextFontFallback(altId);
            assertTrue(engine.fonts().contains("\"text_font_fallbacks\":[" + altId + "]"));
            engine.setTextFontFallbacks(altId);
            assertTrue(engine.fonts().contains("\"text_font_fallbacks\":[" + altId + "]"));
            assertEquals(ErrorCode.INVALID_ARGUMENT, expectError(
                    "math font fallback rejected",
                    () -> engine.setTextFontFallbacks(mathId)).status());
            assertEquals(ErrorCode.INVALID_ARGUMENT, expectError(
                    "duplicate fallback rejected",
                    () -> engine.setTextFontFallbacks(altId, altId)).status());
            engine.clearTextFontFallbacks();
            assertTrue(engine.fonts().contains("\"text_font_fallbacks\":[]"));
            try (MathwrightScene scene = engine.layout("\\text{ab}")) {
                assertTrue(scene.itemCount() >= 2);
            }
        }
    }

    @Test
    public void sceneWarnings() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            try (MathwrightScene warningScene = engine.layout("\\text{中}", LayoutOptions.DEFAULT)) {
                assertTrue(warningScene.warningsJson().contains("missing glyph"));
            }
        }
    }

    @Test
    public void utf16ErrorSpans() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            String source = "中\n\\frac{a";
            MathwrightException error = expectError(
                    "utf16 span",
                    () -> engine.layout(source, LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.PARSE, error.status());
            assertNotNull(error.byteSpan());
            assertNotNull(error.offset());
            assertNotNull(error.span());
            long[] expected = SourceSpans.utf16Span(
                    source.getBytes(StandardCharsets.UTF_8),
                    error.byteSpan().start(),
                    error.byteSpan().end());
            assertEquals(Long.valueOf(expected[0]), error.offset());
            assertEquals(Long.valueOf(expected[1]), error.span());
            assertTrue(error.line() >= 1);
            assertTrue(error.column() >= 1);
        }
    }

    @Test
    public void multipleEnginesDeterminismAndRgbaChannels() throws Exception {
        String formula = "\\textcolor{red}{x}";
        String svgA;
        byte[] rgbaA;
        try (MathwrightEngine first = new MathwrightEngine()) {
            configureFont(first);
            svgA = first.renderSvg(
                    formula,
                    LayoutOptions.DEFAULT,
                    new SvgOptions(32.0, 0x000000FF));
            rgbaA = first.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RgbaOptions(32.0, 0x000000FF)).rgba();
            assertTrue(findRedPixel(rgbaA));
        }
        try (MathwrightEngine second = new MathwrightEngine()) {
            configureFont(second);
            String svgB = second.renderSvg(
                    formula,
                    LayoutOptions.DEFAULT,
                    new SvgOptions(32.0, 0x000000FF));
            byte[] rgbaB = second.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RgbaOptions(32.0, 0x000000FF)).rgba();
            assertEquals(svgA, svgB);
            assertArrayEquals(rgbaA, rgbaB);
        }
    }

    @Test
    public void preambleSetReplaceAndClear() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":true"));
            MathwrightException invalid = expectError(
                    "invalid preamble",
                    () -> engine.setPreamble("\\newcommand{\\a}{x}\\newcommand{\\a}{y}"));
            assertEquals(ErrorCode.FRONTEND, invalid.status());
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":true"));
            MathwrightException nul = expectError(
                    "NUL preamble",
                    () -> engine.setPreamble("x\0y"));
            assertEquals(ErrorCode.INVALID_ARGUMENT, nul.status());
            String mathmlBefore;
            try (MathwrightScene scene = engine.layoutInput(
                    InputFormat.MATHML,
                    "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
                    LayoutOptions.DEFAULT)) {
                mathmlBefore = new String(scene.serialize(SceneFormat.JSON), StandardCharsets.UTF_8);
            }
            engine.setPreamble("");
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":false"));
            engine.setPreamble("\\newcommand{\\Q}{q}");
            String mathmlAfter;
            try (MathwrightScene scene = engine.layoutInput(
                    InputFormat.MATHML,
                    "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
                    LayoutOptions.DEFAULT)) {
                mathmlAfter = new String(scene.serialize(SceneFormat.JSON), StandardCharsets.UTF_8);
            }
            assertEquals(mathmlBefore, mathmlAfter);
        }
    }

    @Test
    public void formulaHelpersValidateAndExposeDefaults() {
        assertEquals("tex", FormulaTextFormat.TEX.wireName());
        assertEquals("TeX", FormulaTextFormat.TEX.title());
        assertEquals(0xFFFFFFFF, FormulaExportOptions.DEFAULT.backgroundRgba().intValue());
        assertEquals(48.0, FormulaExportOptions.DEFAULT.pxPerEm(), 0.0);
        assertEquals(0.5, FormulaExportOptions.DEFAULT.marginEm(), 0.0);
        FormulaExportOptions transparent = FormulaExportOptions.DEFAULT.transparent();
        assertNull(transparent.backgroundRgba());
        assertEquals(FormulaExportOptions.PAPER, FormulaExportOptions.DEFAULT
                .withBackgroundRgba(FormulaExportOptions.PAPER).backgroundRgba().intValue());
        assertEquals(64.0, FormulaExportOptions.DEFAULT.withPxPerEm(64.0).pxPerEm(), 0.0);
        assertEquals(0.75, FormulaExportOptions.DEFAULT.withMarginEm(0.75).marginEm(), 0.0);
        assertThrows(IllegalArgumentException.class, () -> new FormulaExportOptions(null, 0.0, 0.5));
        assertThrows(IllegalArgumentException.class, () -> new FormulaExportOptions(null, 48.0, -0.1));
        FormulaConversion conversion = new FormulaConversion("x + 1", List.of("example"));
        assertEquals("x + 1", conversion.text());
        assertEquals(List.of("example"), conversion.losses());
        assertThrows(UnsupportedOperationException.class, () -> conversion.losses().add("another"));
        assertThrows(NullPointerException.class, () -> new FormulaConversion(null, List.of()));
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
