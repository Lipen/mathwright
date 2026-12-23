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
import java.util.Arrays;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Instrumented smoke suite for the packaged AAR and JNI native libraries. */
@RunWith(AndroidJUnit4.class)
public final class AndroidSmokeTest {
    private static final String FONT_ASSET = "latinmodern-math.otf";

    private interface Body {
        void run() throws Exception;
    }

    private static Context testContext() {
        return InstrumentationRegistry.getInstrumentation().getContext();
    }

    private static byte[] fontBytes() throws Exception {
        return FontLoader.readAsset(testContext().getAssets(), FONT_ASSET);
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
            assertTrue(json.contains("\"outputs\":[\"svg\",\"rgba\",\"canvas-commands\",\"scene\",\"mathml\"]"));
            assertTrue(json.contains("\"features\":[\"text-fonts\",\"jni\"]"));
            assertTrue(json.contains("\"serialized_access\":true"));
            assertTrue(json.contains("\"deviations\":[]"));
            assertTrue(json.contains("\"limits\""));
        }
        try (MathwrightEngine engine = new MathwrightEngine(new EngineOptions(9))) {
            assertEquals(9L, engine.limits().maxCacheEntries());
        }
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
            assertTrue(engine.layout("x^2").itemCount() > 0);
            assertTrue(cacheFont.delete());
            MathwrightException badFont = expectError(
                    "malformed font",
                    () -> engine.registerFont("broken", new byte[] {0, 1, 2, 3}));
            assertEquals(ErrorCode.FONT, badFont.code());
        }
    }

    @Test
    public void parseInspectMeasureValidateAndErrors() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            assertTrue(engine.parse("\\frac{a+b}{c}", InputFormat.TEX).contains("\"format\":\"tex\""));
            assertFalse(engine.parse("\\frac{a+b}{c}").isEmpty());
            assertTrue(engine.parse("(a+b)/c", InputFormat.TYPST_MATH).contains("\"format\":\"typst-math\""));
            assertTrue(engine.inspect("x^2", InputFormat.TEX, true).contains("\"font_metrics\""));
            assertTrue(engine.measure("x^2", InputFormat.TEX, true).contains("\"width\""));
            assertTrue(engine.validate("x+1", InputFormat.TEX).contains("\"valid\":true"));
            assertTrue(engine.validate("\\frac{", InputFormat.TEX).contains("\"valid\":false"));

            MathwrightException invalidUtf8 = expectError(
                    "invalid UTF-8",
                    () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}, InputFormat.TEX));
            assertFalse(invalidUtf8.code() == ErrorCode.OK);
            assertTrue(invalidUtf8.status() != 0);

            MathwrightException unsupported = expectError(
                    "unsupported command",
                    () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.UNSUPPORTED, unsupported.code());

            MathwrightException parseError = expectError(
                    "parse error",
                    () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT));
            assertEquals(ErrorCode.PARSE, parseError.code());

            String astCjk = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                    + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\","
                    + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
            MathwrightException missingGlyph = expectError(
                    "missing glyph",
                    () -> engine.measure(astCjk, InputFormat.AST_JSON, false));
            assertEquals(ErrorCode.MISSING_GLYPH, missingGlyph.code());

            Limits original = engine.limits();
            engine.setLimits(original.withMaxInputBytes(4));
            try {
                MathwrightException limit = expectError(
                        "input limit",
                        () -> engine.parse("x+y+z", InputFormat.TEX));
                assertEquals(ErrorCode.RESOURCE_LIMIT, limit.code());
            } finally {
                engine.setLimits(original);
            }
            engine.clearCache();
        }
    }

    @Test
    public void layoutSceneSvgRgbaAndCommands() throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            configureFont(engine);
            RenderOptions options = new RenderOptions(32.0, 0x000000FF);
            MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY);
            SceneMetrics metrics = scene.metrics();
            assertTrue(metrics.width() > 1.0);
            assertTrue(metrics.ascent() > 0.5);
            assertTrue(metrics.descent() > 0.2);
            assertTrue(scene.itemCount() >= 3);
            byte[] postcard = scene.serialize(SceneFormat.POSTCARD);
            assertEquals('M', postcard[0]);
            try (MathwrightScene decoded = engine.deserializeScene(postcard)) {
                assertEquals(metrics.width(), decoded.metrics().width(), 0.0);
            }
            String svg = scene.renderSvg(options);
            assertTrue(svg.contains("<svg") && svg.contains("<path") && svg.contains("<rect"));
            RgbaImage image = scene.renderRgba(options);
            assertTrue(image.width() > 10 && image.height() > 10);
            assertEquals(image.width() * image.height() * 4, image.rgba().length);
            assertTrue(scene.toCommands(options).contains("\"items\""));

            byte[] copy = image.rgba();
            copy[0] ^= 0x7F;
            assertFalse(Arrays.equals(copy, image.rgba()));

            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(0, 1, new byte[0]));
            assertThrows(IllegalArgumentException.class, () -> new RgbaImage(2, 1, new byte[4]));

            engine.close();
            assertTrue(scene.renderSvg(options).contains("<svg"));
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
                    new RenderOptions(32.0, 0x000000FF));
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
            Limits custom = new Limits(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);
            first.setLimits(custom);
            assertEquals(custom, first.limits());
            first.setLimits(original);
            svgA = first.renderSvg(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RenderOptions(32.0, 0x000000FF));
            rgbaA = first.renderRgba(
                    formula,
                    LayoutOptions.DEFAULT,
                    new RenderOptions(32.0, 0x000000FF)).rgba();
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
            engine.setPreamble("");
            assertTrue(engine.validate("\\R", InputFormat.TEX).contains("\"valid\":false"));
        }
    }
}
