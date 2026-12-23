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
        void run(byte[] fontData) throws Exception;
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
                equal(error.code(), code, message + " code");
            }
            check(error.stage() != null && !error.stage().isEmpty(), message + " stage");
            check(error.diagnosticCode() != null && !error.diagnosticCode().isEmpty(), message + " diagnosticCode");
            return error;
        }
        throw new AssertionError(message + ": expected MathwrightException");
    }

    private interface TestCaseBody {
        void run() throws Exception;
    }

    private static void test(String name, TestCase testCase, byte[] fontData) {
        try {
            testCase.run(fontData);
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

        test("loader resolution and errors", new TestCase() {
            @Override
            public void run(byte[] fontData) {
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
        }, fontData);

        test("version capabilities and engine options", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    equal(engine.abiVersion(), 1, "abi version");
                    check(!engine.version().isEmpty(), "version string");
                    String capabilities = engine.capabilities();
                    check(capabilities.contains("\"schema_version\":\"capabilities/1\""), "capabilities schema");
                    check(capabilities.contains("\"host\":\"c-abi\""), "capabilities host");
                    check(capabilities.contains("\"limits\""), "capabilities limits");
                    check(capabilities.contains("\"outputs\""), "capabilities outputs");
                    check(capabilities.contains("\"serialized_access\":true"), "capabilities thread model");
                }
                try (MathwrightEngine engine = new MathwrightEngine(new EngineOptions(17))) {
                    equal(engine.limits().maxCacheEntries(), 17L, "configured cache limit");
                }
            }
        }, fontData);

        test("font layout serialization and scene lifecycle", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
                MathwrightEngine engine = new MathwrightEngine();
                int fontId = engine.registerFont("lm-math", fontData);
                engine.setDefaultMathFont(fontId);
                MathwrightScene scene = engine.layout("\\frac{a+b}{c}", LayoutOptions.DISPLAY);
                SceneMetrics metrics = scene.metrics();
                check(metrics.width() > 1.0 && metrics.ascent() > 0.5 && metrics.descent() > 0.2,
                        "scene metrics should be positive");
                check(scene.itemCount() >= 3, "scene item count");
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
        }, fontData);

        test("parse inspect measure and validate", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
                    check(parsed.contains("\"format\":\"tex\""), "parse JSON format");
                    check(!engine.parse("\\frac{a+b}{c}").isEmpty(), "default TeX parse");
                    String typst = engine.parse("(a+b)/c", InputFormat.TYPST_MATH);
                    check(typst.contains("\"format\":\"typst-math\""), "typst parse");
                    String omml = engine.parse(
                            "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>x</m:t></m:r></m:oMath>",
                            InputFormat.OMML);
                    check(omml.contains("\"format\":\"omml\""), "omml parse");
                    String inspected = engine.inspect("x^2", InputFormat.TEX, true);
                    check(inspected.contains("\"font_metrics\""), "inspect JSON");
                    String measured = engine.measure("x^2", InputFormat.TEX, true);
                    check(measured.contains("\"width\""), "measure JSON");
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
                    String mathml = engine.renderMathml(InputFormat.TEX, "x^2", false);
                    check(mathml.contains("<math"), "MathML render");
                    check(engine.takeWarningsJson().startsWith("["), "warnings JSON");
                    check(MathwrightEngine.defaultLimits().maxInputBytes() > 4, "default limits");
                }
            }
        }, fontData);

        test("render SVG RGBA and Canvas commands", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
                try (MathwrightEngine engine = new MathwrightEngine()) {
                    int fontId = engine.registerFont("lm-math", fontData);
                    engine.setDefaultMathFont(fontId);
                    String svg = engine.renderSvg(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new SvgOptions(32.0, 0x000000FF));
                    check(svg.contains("<svg") && svg.contains("<path") && svg.contains("<rect"), "SVG render");
                    RgbaImage image = engine.renderRgba(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new RgbaOptions(32.0, 0x000000FF));
                    check(image.width() > 10 && image.height() > 10, "RGBA dimensions");
                    equal(image.rgba().length, image.width() * image.height() * 4, "RGBA length");
                    boolean painted = false;
                    for (int index = 3; index < image.rgba().length; index += 4) {
                        if ((image.rgba()[index] & 0xFF) > 0) {
                            painted = true;
                            break;
                        }
                    }
                    check(painted, "RGBA has painted pixels");
                    String commands = engine.sceneToCommands(
                            "\\frac{a+b}{c}",
                            LayoutOptions.DISPLAY,
                            new RenderOptions(32.0, 0x000000FF));
                    check(commands.contains("\"items\""), "Canvas commands JSON");
                }
            }
        }, fontData);

        test("limits cache and errors", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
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
                        expectMathwright(
                                ErrorCode.RESOURCE_LIMIT,
                                () -> engine.parse("x+y+z", InputFormat.TEX),
                                "input limit");
                    } finally {
                        engine.setLimits(original);
                    }
                    Limits outputTight = original.withMaxOutputBytes(8);
                    engine.setLimits(outputTight);
                    try {
                        expectMathwright(
                                ErrorCode.RESOURCE_LIMIT,
                                () -> engine.parse("x", InputFormat.TEX),
                                "output limit");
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
                    expectMathwright(
                            ErrorCode.UNSUPPORTED,
                            () -> engine.layout("\\unknowncommand{x}", LayoutOptions.DEFAULT),
                            "unsupported command");
                    MathwrightException parseError = expectMathwright(
                            ErrorCode.PARSE,
                            () -> engine.layout("\\frac{a", LayoutOptions.DEFAULT),
                            "parse error");
                    equal(parseError.stage(), "input", "parse stage");
                    equal(parseError.format(), "tex", "parse format");
                    equal(parseError.diagnosticCode(), "parse", "parse diagnostic code");
                    check(parseError.offset() != null, "parse offset");
                    MathwrightException invalidUtf8 = expectMathwright(
                            null,
                            () -> engine.parse(new byte[] {(byte) 0xFF, (byte) 0xFE}, InputFormat.TEX),
                            "invalid UTF-8");
                    check(invalidUtf8.code() != ErrorCode.OK, "invalid UTF-8 code");
                    String astCjk = "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":"
                            + "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\","
                            + "\"variant\":\"normal\",\"role\":\"ordinary\"}}}";
                    expectMathwright(
                            ErrorCode.MISSING_GLYPH,
                            () -> engine.measure(astCjk, InputFormat.AST_JSON, false),
                            "missing glyph");
                }
            }
        }, fontData);

        test("multiple engines determinism and RGBA channels", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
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
        }, fontData);

        test("load failure property address", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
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
        }, fontData);

        test("preamble set replace and clear", new TestCase() {
            @Override
            public void run(byte[] fontData) throws Exception {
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
        }, fontData);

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
