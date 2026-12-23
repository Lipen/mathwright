package org.mathwright.android;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import org.junit.Test;

/** Local JVM unit tests for the Android host API against a host-built JNI library. */
public final class AndroidHostUnitTest {
    private interface Body {
        void run() throws Exception;
    }

    private static byte[] font() throws Exception {
        String path = System.getProperty("mathwright.test.font");
        assertNotNull("mathwright.test.font must be set", path);
        return FontLoader.readPath(path);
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
        try (MathwrightEngine engine = new MathwrightEngine()) {
            assertEquals(1, engine.abiVersion());
            assertFalse(engine.version().isEmpty());
            String json = engine.capabilities().json();
            assertTrue(json.contains("\"schema_version\":\"capabilities/1\""));
            assertTrue(json.contains("\"host\":\"android-jni\""));
            assertTrue(json.contains("\"outputs\":[\"svg\",\"rgba\",\"canvas-commands\",\"scene\",\"mathml\"]"));
            assertTrue(json.contains("\"features\":[\"text-fonts\",\"jni\"]"));
            assertTrue(json.contains("\"serialized_access\":true"));
            assertTrue(json.contains("\"deviations\":[]"));
            assertTrue(json.contains("\"limits\""));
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
            assertFalse(engine.parse("\\frac{a+b}{c}").isEmpty());
            String typst = engine.parse("(a+b)/c", InputFormat.TYPST_MATH);
            assertTrue(typst.contains("\"format\":\"typst-math\""));
            assertTrue(engine.inspect("x^2", InputFormat.TEX, true).contains("\"font_metrics\""));
            assertTrue(engine.measure("x^2", InputFormat.TEX, true).contains("\"width\""));
            assertTrue(engine.validate("x+1", InputFormat.TEX).contains("\"valid\":true"));
            assertTrue(engine.validate("\\frac{", InputFormat.TEX).contains("\"valid\":false"));

            MathwrightException invalidUtf8 = expectError(
                    "invalid UTF-8",
                    () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}));
            assertFalse(invalidUtf8.code() == ErrorCode.OK);
            assertTrue(invalidUtf8.status() != 0);

            MathwrightException empty = expectError(
                    "empty input",
                    () -> engine.parse(new byte[0]));
            assertEquals(ErrorCode.INVALID_ARGUMENT, empty.code());

            MathwrightException unsupported = expectError(
                    "unsupported command",
                    () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.UNSUPPORTED, unsupported.code());

            MathwrightException parseError = expectError(
                    "parse error",
                    () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.PARSE, parseError.code());
            assertEquals("input", parseError.stage());
            assertEquals("tex", parseError.format());
            assertEquals("parse", parseError.diagnosticCode());
            assertNotNull(parseError.offset());

            String astCjk = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                    + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\","
                    + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
            MathwrightException missingGlyph = expectError(
                    "missing glyph",
                    () -> engine.measure(astCjk, InputFormat.AST_JSON, false));
            assertEquals(ErrorCode.MISSING_GLYPH, missingGlyph.code());

            MathwrightException badFont = expectError(
                    "malformed font",
                    () -> engine.registerFont("broken", new byte[] {0, 1, 2, 3}));
            assertEquals(ErrorCode.FONT, badFont.code());

            assertThrows(NullPointerException.class, () -> engine.parse((String) null, InputFormat.TEX));
            assertThrows(NullPointerException.class, () -> engine.registerFont("lm", (byte[]) null));
        }
    }

    @Test
    public void renderSvgRgbaCommandsAndRgbaValidation() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            RenderOptions options = new RenderOptions(32.0, 0x000000FF);
            String svg = engine.renderSvg(
                    "\\frac{a+b}{c}",
                    LayoutOptions.DISPLAY,
                    options);
            assertTrue(svg.contains("<svg"));
            assertTrue(svg.contains("<path"));
            assertTrue(svg.contains("<rect"));

            RgbaImage image = engine.renderRgba(
                    "\\frac{a+b}{c}",
                    LayoutOptions.DISPLAY,
                    options);
            assertTrue(image.width() > 10);
            assertTrue(image.height() > 10);
            assertEquals(image.width() * image.height() * 4, image.rgba().length);
            boolean painted = false;
            for (int index = 3; index < image.rgba().length; index += 4) {
                if ((image.rgba()[index] & 0xFF) > 0) {
                    painted = true;
                    break;
                }
            }
            assertTrue(painted);

            String commands = engine.sceneToCommands(
                    "\\frac{a+b}{c}",
                    LayoutOptions.DISPLAY,
                    options);
            assertTrue(commands.contains("\"items\""));

            byte[] copy = image.rgba();
            copy[0] ^= 0x7F;
            assertFalse(Arrays.equals(copy, image.rgba()));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(0, 1, new byte[0]));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(1, 0, new byte[0]));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(2, 1, new byte[4]));
            assertThrows(
                    IllegalArgumentException.class,
                    () -> new RgbaImage(Integer.MAX_VALUE, Integer.MAX_VALUE, new byte[0]));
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
                assertEquals(ErrorCode.RESOURCE_LIMIT, limit.code());
            } finally {
                engine.setLimits(original);
            }

            engine.setLimits(original.withMaxOutputBytes(8));
            try {
                MathwrightException outputLimit = expectError(
                        "output limit",
                        () -> engine.parse("x", InputFormat.TEX));
                assertEquals(ErrorCode.RESOURCE_LIMIT, outputLimit.code());
            } finally {
                engine.setLimits(original);
            }

            engine.setLimits(original.withMaxPixels(1));
            try (MathwrightScene limited = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY)) {
                MathwrightException rasterLimit = expectError(
                        "raster limit",
                        () -> limited.renderRgba(new RenderOptions(24.0, 0x000000FF)));
                assertEquals(ErrorCode.RESOURCE_LIMIT, rasterLimit.code());
            } finally {
                engine.setLimits(original);
            }

            MathwrightException nulError = expectError(
                    "NUL string",
                    () -> engine.layout("x\0y", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.INVALID_ARGUMENT, nulError.code());

            Limits smallFont = original.withMaxFontBytes(16);
            engine.setLimits(smallFont);
            try {
                MathwrightException limit = expectError(
                        "font byte limit",
                        () -> engine.registerFont("too-large", font()));
                assertEquals(ErrorCode.RESOURCE_LIMIT, limit.code());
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
        NativeFailure options = assertThrows(
                NativeFailure.class,
                () -> NativeBridge.createEngine(-1, false));
        assertTrue(options.getMessage().contains("maxCacheEntries must be non-negative"));

        MathwrightException parsed = new NativeFailure(
                4,
                "missing_glyph",
                "missing_glyph",
                "font",
                "missing glyph: U+4E2D",
                -1,
                "tex",
                null,
                "{\"context\":\"script\"}").toException();
        assertEquals(ErrorCode.MISSING_GLYPH, parsed.code());
        assertEquals(4, parsed.status());
        assertEquals("missing_glyph", parsed.kind());
        assertEquals("missing_glyph", parsed.diagnosticCode());
        assertEquals("font", parsed.stage());
        assertEquals("tex", parsed.format());
        assertEquals("{\"context\":\"script\"}", parsed.detailsJson());
        MathwrightException offset = new NativeFailure(
                2,
                "parse",
                "parse",
                "input",
                "parse error",
                7,
                "tex",
                null,
                null).toException();
        assertEquals(ErrorCode.PARSE, offset.code());
        assertEquals(Long.valueOf(7), offset.offset());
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
                    new RenderOptions(32.0, 0x000000FF));
            rgbaA = first.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RenderOptions(32.0, 0x000000FF)).rgba();
            assertTrue(findRedPixel(rgbaA));
        }
        try (MathwrightEngine second = new MathwrightEngine()) {
            configureFont(second);
            String svgB = second.renderSvg(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RenderOptions(32.0, 0x000000FF));
            byte[] rgbaB = second.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RenderOptions(32.0, 0x000000FF)).rgba();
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
            assertEquals(ErrorCode.FRONTEND, invalid.code());
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":true"));
            MathwrightException nul = expectError(
                    "NUL preamble",
                    () -> engine.setPreamble("x\0y"));
            assertEquals(ErrorCode.INVALID_ARGUMENT, nul.code());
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
