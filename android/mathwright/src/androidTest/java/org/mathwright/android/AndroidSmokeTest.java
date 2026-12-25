package org.mathwright.android;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.res.AssetManager;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.os.StrictMode;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Instrumented smoke suite for the packaged AAR and JNI native libraries. */
@RunWith(AndroidJUnit4.class)
public final class AndroidSmokeTest {
    private static final String FONT_ASSET = "latinmodern-math.otf";
    private static final String TEXT_FONT_ASSET = "lmroman10-regular.otf";

    private interface Body {
        void run() throws Exception;
    }

    private static Context testContext() {
        return InstrumentationRegistry.getInstrumentation().getContext();
    }

    private static byte[] fontBytes() throws Exception {
        return FontLoader.readAsset(testContext().getAssets(), FONT_ASSET);
    }

    private static byte[] textFontBytes() throws Exception {
        return FontLoader.readAsset(testContext().getAssets(), TEXT_FONT_ASSET);
    }

    private static void configureFont(MathwrightEngine engine) throws Exception {
        int fontId = engine.registerFont("lm-math", fontBytes());
        engine.setDefaultMathFont(fontId);
    }

    private static MathwrightException expectError(String message, Body body) throws Exception {
        try {
            body.run();
        } catch (MathwrightException error) {
            return error;
        }
        throw new AssertionError(message + ": expected MathwrightException");
    }

    private static void assertNoInternetPermission(Context context) throws Exception {
        PackageInfo info = context.getPackageManager()
                .getPackageInfo(context.getPackageName(), PackageManager.GET_PERMISSIONS);
        String[] permissions = info.requestedPermissions;
        if (permissions != null) {
            for (String permission : permissions) {
                assertFalse(
                        "Mathwright host must not request INTERNET: " + permission,
                        "android.permission.INTERNET".equals(permission));
            }
        }
    }

    @Test
    public void nativeLibraryLoadsAndReportsCapabilities() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            assertEquals(1, engine.abiVersion());
            assertFalse(engine.version().isEmpty());
            String json = engine.capabilities().json();
            assertTrue(json.contains("\"schema_version\":\"capabilities/1\""));
            assertTrue(json.contains("\"host\":\"android-jni\""));
            assertTrue(json.contains("\"outputs\":[\"svg\",\"rgba\",\"canvas-commands\",\"mathml\"]"));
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
        try (MathwrightEngine engine = new MathwrightEngine(new EngineOptions(9))) {
            assertEquals(9L, engine.limits().maxCacheEntries());
        }
        assertEquals(12, ErrorCode.IO.code());
        assertEquals(ErrorCode.IO, ErrorCode.fromStatus(12));
        assertNoInternetPermission(testContext());
    }

    @Test
    public void fontsFromBytesAssetsAndFiles() throws Exception {
        Context context = testContext();
        AssetManager assets = context.getAssets();
        byte[] fromAsset = FontLoader.readAsset(assets, FONT_ASSET);
        assertTrue(fromAsset.length > 1000);
        assertArrayEquals(fromAsset, fontBytes());
        assertThrows(Exception.class, () -> FontLoader.readAsset(assets, "missing-font.otf"));

        File cacheFont = new File(context.getCacheDir(), "latinmodern-math.otf");
        try (FileOutputStream output = new FileOutputStream(cacheFont)) {
            output.write(fromAsset);
        }

        try (MathwrightEngine engine = new MathwrightEngine()) {
            int assetFont = engine.registerFont("asset", assets, FONT_ASSET);
            engine.setDefaultMathFont(assetFont);
            int byteFont = engine.registerFont("bytes", fromAsset);
            engine.setDefaultMathFont(byteFont);
            int fileFont = engine.registerFont("file", cacheFont);
            engine.setDefaultMathFont(fileFont);
            int textFont = engine.registerTextFont("text", textFontBytes());
            int altFont = engine.registerTextFont("text-alt", textFontBytes());
            engine.setDefaultTextFont(textFont);
            engine.addTextFontFallback(altFont);
            String fonts = engine.fonts();
            assertTrue(fonts.contains("\"schema_version\":\"fonts/1\""));
            assertTrue(fonts.contains("\"role\":\"text\""));
            assertTrue(fonts.contains("\"text_font_fallbacks\":[" + altFont + "]"));
            assertTrue(engine.layout("x^2").itemCount() > 0);
            assertTrue(engine.layout("\\text{ab}").itemCount() >= 2);
            engine.setTextFontFallbacks(altFont);
            assertEquals(ErrorCode.INVALID_ARGUMENT, expectError(
                    "math font fallback rejected",
                    () -> engine.setTextFontFallbacks(assetFont)).status());
            engine.clearTextFontFallbacks();
            assertTrue(cacheFont.delete());
            MathwrightException badFont = expectError(
                    "malformed font",
                    () -> engine.registerFont("broken", new byte[] {0, 1, 2, 3}));
            assertEquals(ErrorCode.FONT, badFont.status());
        }
    }

    @Test
    public void parseInspectMeasureValidateAndErrors() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
            assertTrue(parsed.contains("\"format\":\"tex\""));
            assertTrue(parsed.contains("\"schema_version\":\"parsed-input/1\""));
            assertFalse(engine.parse("\\frac{a+b}{c}").isEmpty());
            assertTrue(engine.parse("(a+b)/c", InputFormat.TYPST_MATH).contains("\"format\":\"typst-math\""));
            assertTrue(engine.inspect("x^2", InputFormat.TEX, true).contains("\"fonts\""));
            assertTrue(engine.measure("x^2", InputFormat.TEX, true).contains("\"width\""));
            assertTrue(engine.validate("x+1", InputFormat.TEX).contains("\"valid\":true"));
            assertTrue(engine.validate("\\frac{", InputFormat.TEX).contains("\"valid\":false"));

            MathmlResult mathml = engine.renderMathml(InputFormat.TEX, "x^2", false);
            assertTrue(mathml.markup().contains("<math"));
            assertTrue(mathml.warningsJson().startsWith("["));

            MathwrightException invalidUtf8 = expectError(
                    "invalid UTF-8",
                    () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}, InputFormat.TEX));
            assertFalse(invalidUtf8.status() == ErrorCode.OK);
            assertFalse(invalidUtf8.code().isEmpty());

            MathwrightException unsupported = expectError(
                    "unsupported command",
                    () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.UNSUPPORTED, unsupported.status());

            MathwrightException parseError = expectError(
                    "parse error",
                    () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.PARSE, parseError.status());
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

            Limits original = engine.limits();
            engine.setLimits(original.withMaxInputBytes(4));
            try {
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

            Limits untrusted = MathwrightEngine.limitsForProfile(LimitsProfile.UNTRUSTED);
            assertEquals(16L * 1024L, untrusted.maxInputBytes());
            engine.setLimitsProfile(LimitsProfile.UNTRUSTED);
            assertEquals(untrusted.maxInputBytes(), engine.limits().maxInputBytes());
            engine.setLimitsProfile(LimitsProfile.DEFAULT);
            assertEquals(original, engine.limits());

            RequestOptions macro = RequestOptions.DEFAULT
                    .withPreamble("\\newcommand{\\R}{\\mathbb{R}}");
            assertTrue(engine.validate("\\R", macro).contains("\"valid\":true"));
            assertTrue(engine.validate("\\R").contains("\"valid\":false"));
            RequestOptions limited = RequestOptions.DEFAULT
                    .withLimits(original.withMaxInputBytes(4));
            MathwrightException requestLimit = expectError(
                    "request limit override",
                    () -> engine.parse("x+y+z", limited));
            assertEquals(ErrorCode.RESOURCE_LIMIT, requestLimit.status());
            assertEquals(4096L, engine.limits().maxInputBytes());

            String filtered = engine.inspect(
                    "\\frac{a+b}{c}",
                    RequestOptions.DEFAULT,
                    InspectOptions.DEFAULT.withSections("document").withLimit(1).withOffset(0));
            assertTrue(filtered.contains("\"document\""));
            assertFalse(filtered.contains("\"fonts\""));
            assertTrue(filtered.contains("\"pagination\""));
            engine.clearCache();
        }
    }

    @Test
    public void layoutSceneSvgRgbaAndCommands() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            String source = "\\frac{a+b}{c}";
            assertTrue(engine.renderSvg(source).contains("currentColor"));
            MathwrightScene scene = engine.layout(source, LayoutOptions.DISPLAY);
            SceneMetrics metrics = scene.metrics();
            assertTrue(metrics.width() > 1.0);
            assertTrue(metrics.ascent() > 0.5);
            assertTrue(metrics.descent() > 0.2);
            assertTrue(scene.itemCount() >= 3);
            assertTrue(scene.warningsJson().startsWith("["));

            String trace = scene.traceJson();
            assertTrue(trace.contains("\"schema_version\":\"trace/1\""));
            assertTrue(trace.contains("\"blocks\""));
            assertTrue(scene.traceJson(new TraceFilter(false, true)).contains("\"items\":[]"));
            HitTestResult hit = scene.hitTest(metrics.width() / 2.0, metrics.ascent() / 2.0);
            assertTrue(hit.hit());
            assertNotNull(hit.byteSpan());
            assertFalse(scene.hitTest(-100.0, -100.0).hit());
            String rects = scene.selectionRects(0, source.length());
            assertTrue(rects.startsWith("[") && rects.contains("\"block_id\""));
            assertEquals("[]", scene.selectionRects(0, 0));

            byte[] postcard = scene.serialize(SceneFormat.POSTCARD);
            assertEquals('M', postcard[0]);
            try (MathwrightScene decoded = engine.deserializeScene(postcard)) {
                assertEquals(metrics.width(), decoded.metrics().width(), 0.0);
            }
            SvgOptions svgOptions = new SvgOptions(32.0, 0x000000FF);
            String svg = scene.renderSvg(svgOptions);
            assertTrue(svg.contains("<svg") && svg.contains("<path") && svg.contains("<rect"));
            String resolvedSvg = scene.renderSvg(
                    svgOptions.withColorMode(ColorMode.RESOLVED).withBackground(0xFFFFFFFF));
            assertFalse(resolvedSvg.contains("currentColor"));

            RgbaOptions rgbaOptions = new RgbaOptions(32.0, 0x000000FF);
            RgbaImage image = scene.renderRgba(rgbaOptions);
            assertTrue(image.width() > 10 && image.height() > 10);
            assertEquals(image.width() * image.height() * 4, image.rgba().length);
            assertEquals(image.width() * 4, image.rowStride());
            assertEquals(RgbaImage.PIXEL_FORMAT_RGBA8, image.pixelFormat());
            assertEquals(RgbaImage.COLOR_SPACE_SRGB, image.colorSpace());
            assertFalse(image.premultiplied());
            RgbaImage sized = scene.renderRgba(rgbaOptions.withSize(40, 30).withPremultiplied(true));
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
                    .withPaint(DrawPaint.THEME));
            assertTrue(emCommands.contains("\"units\":\"em\""));
            assertTrue(emCommands.contains("\"paint\":\"theme\""));
            assertTrue(emCommands.contains("currentColor"));

            byte[] copy = image.rgba();
            copy[0] ^= 0x7F;
            assertFalse(Arrays.equals(copy, image.rgba()));

            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(2, 1, 4, 1, 1, false, new byte[4]));

            engine.close();
            assertTrue(scene.renderSvg(svgOptions).contains("<svg"));
            scene.close();
            scene.close();
            assertThrows(IllegalStateException.class, scene::metrics);
            assertThrows(IllegalStateException.class, engine::version);
        }
    }

    @Test
    public void bitmapChannelOrderAndNoNetworkDuringRender() throws Exception {
        RgbaImage raw = new RgbaImage(
                2,
                1,
                8,
                RgbaImage.PIXEL_FORMAT_RGBA8,
                RgbaImage.COLOR_SPACE_SRGB,
                false,
                new byte[] {
                    (byte) 255, 0, 0, (byte) 255,
                    0, 0, (byte) 255, (byte) 255,
                });
        Bitmap rawBitmap = BitmapHelper.toBitmap(raw);
        assertEquals(Bitmap.Config.ARGB_8888, rawBitmap.getConfig());
        assertEquals(Color.RED, rawBitmap.getPixel(0, 0));
        assertEquals(Color.BLUE, rawBitmap.getPixel(1, 0));

        StrictMode.ThreadPolicy previous = StrictMode.getThreadPolicy();
        StrictMode.setThreadPolicy(new StrictMode.ThreadPolicy.Builder().detectNetwork().penaltyDeath().build());
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            RgbaImage image = engine.renderRgba(
                    "\\textcolor{red}{x}",
                    LayoutOptions.DEFAULT,
                    new RgbaOptions(32.0, 0x000000FF));
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            assertNotNull(bitmap);
            assertEquals(Bitmap.Config.ARGB_8888, bitmap.getConfig());
            assertFalse(image.width() == 0 || image.height() == 0);
            boolean red = false;
            for (int y = 0; y < bitmap.getHeight() && !red; y++) {
                for (int x = 0; x < bitmap.getWidth(); x++) {
                    int pixel = bitmap.getPixel(x, y);
                    int alpha = Color.alpha(pixel);
                    if (alpha > 200 && Color.red(pixel) > 180
                            && Color.green(pixel) < 80 && Color.blue(pixel) < 80) {
                        red = true;
                        break;
                    }
                }
            }
            assertTrue("red formula should keep red channel after Bitmap conversion", red);
        } finally {
            StrictMode.setThreadPolicy(previous);
        }
        assertNoInternetPermission(testContext());
    }

    @Test
    public void multipleEnginesDeterminismAndLimitsRoundtrip() throws Exception {
        String formula = "\\textcolor{red}{x}";
        String svgA;
        byte[] rgbaA;
        try (MathwrightEngine first = new MathwrightEngine()) {
            configureFont(first);
            Limits original = first.limits();
            assertEquals(original, MathwrightEngine.defaultLimits());
            Limits custom = new Limits(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
            first.setLimits(custom);
            assertEquals(custom, first.limits());
            first.setLimits(original);
            assertEquals(2, LimitsProfile.values().length);
            svgA = first.renderSvg(
                    formula,
                    LayoutOptions.DEFAULT,
                    new SvgOptions(32.0, 0x000000FF));
            rgbaA = first.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RgbaOptions(32.0, 0x000000FF)).rgba();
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
            engine.setPreamble("");
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":false"));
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
}
