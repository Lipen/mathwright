import Foundation
import XCTest
import Mathwright
#if canImport(CoreGraphics)
import CoreGraphics
#endif

final class MathwrightTests: XCTestCase {
    private func fontFileURL() -> URL {
        var directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        for _ in 0..<8 {
            let candidate = directory.appendingPathComponent("fonts/latinmodern-math.otf")
            if FileManager.default.fileExists(atPath: candidate.path) {
                return candidate
            }
            directory = directory.deletingLastPathComponent()
        }
        return URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("fonts")
            .appendingPathComponent("latinmodern-math.otf")
    }

    private func loadFont() throws -> Data {
        try Data(contentsOf: fontFileURL())
    }

    private func makeEngine(font: Data) throws -> MathwrightEngine {
        let engine = try MathwrightEngine()
        let id = try engine.registerFont(name: "lm-math", data: font)
        try engine.setDefaultMathFont(id)
        return engine
    }

    private func expectError(
        _ code: ErrorCode,
        _ body: () throws -> Void,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        do {
            try body()
            XCTFail("expected MathwrightError \(code.kind)", file: file, line: line)
        } catch let error as MathwrightError {
            XCTAssertEqual(error.status, code, file: file, line: line)
            XCTAssertEqual(error.kind, code.kind, file: file, line: line)
            XCTAssertFalse(error.message.isEmpty, file: file, line: line)
        } catch {
            XCTFail("expected MathwrightError, got \(error)", file: file, line: line)
        }
    }

    private func detailString(_ value: JSONValue?, _ key: String) -> String? {
        guard case .object(let object) = value, case .string(let text) = object[key] else {
            return nil
        }
        return text
    }

    private func detailNumber(_ value: JSONValue?, _ key: String) -> Double? {
        guard case .object(let object) = value, case .number(let number) = object[key] else {
            return nil
        }
        return number
    }

    private func expectFailure(
        _ body: () throws -> Void,
        file: StaticString = #filePath,
        line: UInt = #line
    ) -> MathwrightError {
        do {
            try body()
            XCTFail("expected MathwrightError", file: file, line: line)
            return MathwrightError(status: .internalError, message: "missing failure")
        } catch let error as MathwrightError {
            XCTAssertFalse(error.message.isEmpty, file: file, line: line)
            return error
        } catch {
            XCTFail("expected MathwrightError, got \(error)", file: file, line: line)
            return MathwrightError(status: .internalError, message: "\(error)")
        }
    }

    private func findRedPixel(_ data: Data) -> Bool {
        let bytes = [UInt8](data)
        var index = 0
        while index + 3 < bytes.count {
            let red = Int(bytes[index])
            let green = Int(bytes[index + 1])
            let blue = Int(bytes[index + 2])
            let alpha = Int(bytes[index + 3])
            if alpha > 200 && red > 180 && green < 80 && blue < 80 {
                return true
            }
            index += 4
        }
        return false
    }

    func testErrorCodesMatchSharedContract() {
        let expected: [(ErrorCode, Int32, String)] = [
            (.ok, 0, "ok"),
            (.invalidArgument, 1, "invalid_argument"),
            (.parse, 2, "parse"),
            (.unsupported, 3, "unsupported"),
            (.missingGlyph, 4, "missing_glyph"),
            (.font, 5, "font"),
            (.resourceLimit, 6, "resource_limit"),
            (.scene, 7, "scene"),
            (.render, 8, "render"),
            (.internalError, 9, "internal"),
            (.ir, 10, "ir"),
            (.frontend, 11, "frontend"),
            (.io, 12, "io"),
        ]
        for (code, raw, kind) in expected {
            XCTAssertEqual(code.rawValue, raw)
            XCTAssertEqual(code.code, raw)
            XCTAssertEqual(code.kind, kind)
        }
        XCTAssertEqual(ErrorCode.allCases.count, expected.count)
        XCTAssertEqual(ErrorCode(statusCode: 99), .internalError)
    }

    func testVersionCapabilitiesAndEngineOptions() throws {
        let font = try loadFont()
        let engine = try MathwrightEngine()
        defer { engine.close() }
        let abi = try engine.abiVersion()
        XCTAssertEqual(abi, 1)
        XCTAssertEqual(MathwrightEngine.supportedABIVersion, abi)
        let version = try engine.version()
        XCTAssertFalse(version.isEmpty)
        XCTAssertEqual(MathwrightEngine.packageVersion, version)
        let capabilities = try engine.capabilities()
        XCTAssertEqual(capabilities.schemaVersion, "capabilities/1")
        XCTAssertEqual(capabilities.host, "c-abi")
        XCTAssertEqual(capabilities.engineVersion, version)
        XCTAssertEqual(capabilities.schemas.fonts, "fonts/1")
        XCTAssertEqual(capabilities.schemas.drawCommands, "draw-commands/1")
        XCTAssertEqual(capabilities.schemas.parsedInput, "parsed-input/1")
        XCTAssertEqual(capabilities.schemas.asciiMath, "asciimath/1")
        XCTAssertEqual(capabilities.schemas.speech, "speech/1")
        XCTAssertFalse(capabilities.outputs.isEmpty)
        XCTAssertTrue(capabilities.threadModel.serializedAccess)
        XCTAssertEqual(capabilities.limits.maxInputBytes, 4096)
        XCTAssertEqual(capabilities.limitsProfiles.map(\.name), ["default", "untrusted"])
        XCTAssertEqual(LimitsProfile.allCases.map(\.rawValue), ["default", "untrusted"])

        let configured = try MathwrightEngine(options: EngineOptions(autoDefaultFonts: true))
        defer { configured.close() }
        let autoId = try configured.registerFont(name: "lm-auto", data: font)
        let report = try configured.fonts()
        XCTAssertEqual(report.schemaVersion, "fonts/1")
        XCTAssertEqual(report.defaultMathFontID, autoId)
    }

    func testFontLayoutSerializationAndSceneLifecycle() throws {
        let font = try loadFont()
        let engine = try MathwrightEngine()
        let fontId = try engine.registerFont(name: "lm-math", data: font)
        try engine.setDefaultMathFont(fontId)
        let tex = "\\frac{a+b}{c}"
        let scene = try engine.layout(tex, options: .displayStyle)
        let metrics = try scene.metrics()
        XCTAssertGreaterThan(metrics.width, 1.0)
        XCTAssertGreaterThan(metrics.ascent, 0.5)
        XCTAssertGreaterThan(metrics.descent, 0.2)
        let itemCount = try scene.itemCount()
        XCTAssertGreaterThanOrEqual(itemCount, 3)
        XCTAssertTrue(try scene.warningsJson().hasPrefix("["))
        XCTAssertTrue(try scene.warnings().isEmpty)

        let json = try scene.serialize(format: .json)
        XCTAssertTrue(String(decoding: json, as: UTF8.self).hasPrefix("{"))
        let postcard = try scene.serialize(format: .postcard)
        XCTAssertGreaterThan(postcard.count, 8)
        XCTAssertEqual(Array(postcard.prefix(4)), Array("MWSC".utf8))
        let decoded = try engine.deserializeScene(postcard)
        let decodedMetrics = try decoded.metrics()
        XCTAssertEqual(decodedMetrics.width, metrics.width, accuracy: 1e-9)

        engine.close()
        engine.close()
        let svg = try scene.renderSvg()
        XCTAssertTrue(svg.contains("<svg"))
        decoded.close()
        decoded.close()
        scene.close()
        scene.close()

        expectError(.invalidArgument) { _ = try scene.renderSvg() }
        expectError(.invalidArgument) { _ = try scene.metrics() }
        expectError(.invalidArgument) { _ = try engine.version() }
        expectError(.invalidArgument) { try engine.clearCache() }
        expectError(.invalidArgument) { _ = try engine.registerFont(name: "x", data: font) }
    }

    func testRegisterFontFromURL() throws {
        let engine = try MathwrightEngine()
        defer { engine.close() }
        let id = try engine.registerFont(name: "lm-url", url: fontFileURL())
        try engine.setDefaultMathFont(id)
        let svg = try engine.renderSvg("x")
        XCTAssertTrue(svg.contains("<svg"))
    }

    func testFontFallbackAndFontsReport() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        let textId = try engine.registerTextFont(name: "lm-text", data: font)
        let fallbackId = try engine.registerTextFont(name: "lm-text-alt", data: font)
        try engine.setDefaultTextFont(textId)
        try engine.addTextFontFallback(fallbackId)
        let report = try engine.fonts()
        XCTAssertEqual(report.schemaVersion, "fonts/1")
        XCTAssertEqual(report.defaultTextFontID, textId)
        XCTAssertEqual(report.textFontFallbacks, [fallbackId])
        XCTAssertTrue(report.fonts.contains { $0.id == textId && $0.role == .text })
        XCTAssertTrue(
            report.fonts.contains {
                $0.id == fallbackId && $0.role == .text && $0.inTextFallbackChain
            }
        )
        XCTAssertTrue(try engine.fontsJson().contains("\"schema_version\":\"fonts/1\""))
        try engine.setTextFontFallbacks([fallbackId])
        XCTAssertEqual(try engine.fonts().textFontFallbacks, [fallbackId])
        try engine.clearTextFontFallbacks()
        XCTAssertTrue(try engine.fonts().textFontFallbacks.isEmpty)
    }

    func testParseInspectMeasureAndValidate() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        let parsed = try engine.parse("\\frac{a+b}{c}", format: "tex")
        XCTAssertEqual(parsed.schemaVersion, "parsed-input/1")
        XCTAssertEqual(parsed.format, "tex")
        XCTAssertEqual(parsed.document.schemaVersion, "math-ir/1")
        let auto = try engine.parse(Data("\\frac{a+b}{c}".utf8))
        XCTAssertEqual(auto.format, "tex")
        let autoMathml = try engine.parse(Data("<math><mi>x</mi></math>".utf8), format: "auto")
        XCTAssertEqual(autoMathml.format, "mathml")
        let typst = try engine.parse("(a+b)/c", format: "typst-math")
        XCTAssertEqual(typst.format, "typst-math")
        let asciimath = try engine.parse("(a+b)/c", format: "asciimath")
        XCTAssertEqual(asciimath.format, "asciimath")
        let inspected = try engine.inspect("x^2", format: "tex", display: true)
        XCTAssertEqual(inspected.schemaVersion, "inspection/1")
        guard case .object = inspected.fonts else {
            XCTFail("fonts should decode as a JSON object")
            return
        }
        let filteredJson = try engine.inspectJson(
            "x^2",
            options: RequestOptions(),
            filter: InspectOptions(sections: ["document"], limit: 1)
        )
        XCTAssertTrue(filteredJson.contains("\"document\""))
        XCTAssertFalse(filteredJson.contains("\"fonts\""))
        XCTAssertTrue(filteredJson.contains("\"pagination\""))
        let measured = try engine.measure("x^2", format: "tex", display: true)
        XCTAssertEqual(measured.schemaVersion, "measurements/1")
        XCTAssertEqual(measured.units, "em")
        XCTAssertGreaterThan(measured.width, 0.0)
        XCTAssertEqual(measured.baseline, measured.ascent, accuracy: 1e-12)
        let regions = try engine.sourceRegions("\\frac{a+b}{c}")
        XCTAssertGreaterThan(regions.width, 0.0)
        XCTAssertGreaterThan(regions.ascent, 0.0)
        XCTAssertTrue(regions.warnings.isEmpty)
        XCTAssertFalse(regions.regions.isEmpty)
        XCTAssertTrue(regions.regions.contains { $0.role == "row" && $0.span.start == 0 })
        let valid = try engine.validate("x+1", format: "tex")
        XCTAssertEqual(valid.schemaVersion, "validation/1")
        XCTAssertTrue(valid.valid)
        let invalid = try engine.validate("\\frac{", format: "tex")
        XCTAssertFalse(invalid.valid)
        XCTAssertEqual(invalid.diagnostics.count, 1)
    }

    func testPreambleSetReplaceAndRequestScope() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        try engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}")
        XCTAssertTrue(try engine.validate("\\R", format: "tex").valid)
        let invalid = expectFailure {
            try engine.setPreamble("\\newcommand{\\a}{x}\\newcommand{\\a}{y}")
        }
        XCTAssertEqual(invalid.status, .frontend)
        XCTAssertTrue(try engine.validate("\\R", format: "tex").valid)
        expectError(.invalidArgument) {
            try engine.setPreamble("x\0y")
        }
        let mathmlBefore = try engine.validate(
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
            format: "mathml"
        )
        try engine.setPreamble("")
        XCTAssertFalse(try engine.validate("\\R", format: "tex").valid)
        try engine.setPreamble("\\newcommand{\\Q}{q}")
        let mathmlAfter = try engine.validate(
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
            format: "mathml"
        )
        XCTAssertEqual(mathmlBefore.valid, mathmlAfter.valid)

        let request = RequestOptions(preamble: "\\newcommand{\\T}{t}")
        XCTAssertTrue(try engine.validate("\\T", options: request).valid)
        XCTAssertTrue(try engine.layout("\\T", options: request).metrics().width > 0.1)
        let noLeak = try engine.validate("\\T", format: "tex")
        XCTAssertFalse(noLeak.valid)

        let original = try engine.limits()
        var tight = original
        tight.maxInputBytes = 4
        let wrapSource = "a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p+q+r+s+t+u+v+w+x+y+z"
        let plainWrap = try engine.layout(wrapSource, options: RequestOptions(display: true))
        let wrapped = try engine.layout(
            wrapSource,
            options: RequestOptions(display: true, wrapWidth: 8)
        )
        let plainMetrics = try plainWrap.metrics()
        let wrappedMetrics = try wrapped.metrics()
        XCTAssertLessThan(wrappedMetrics.width, plainMetrics.width)
        XCTAssertGreaterThan(
            wrappedMetrics.ascent + wrappedMetrics.descent,
            plainMetrics.ascent + plainMetrics.descent
        )
        let centeredWrap = try engine.layout(
            wrapSource,
            options: RequestOptions(display: true, wrapWidth: 8, wrapAlign: .center)
        )
        let leftWrap = try engine.layout(
            wrapSource,
            options: RequestOptions(display: true, wrapWidth: 8, wrapAlign: .left)
        )
        XCTAssertNotEqual(
            try centeredWrap.serialize(format: .json),
            try leftWrap.serialize(format: .json)
        )

        let limited = RequestOptions(limits: tight)
        let report = try engine.validate("x+y+z", options: limited)
        XCTAssertFalse(report.valid)
        let details = report.diagnostics.first?.details
        XCTAssertEqual(detailString(details, "limit_name"), "input_bytes")
        XCTAssertEqual(detailNumber(details, "limit"), 4)
        XCTAssertEqual(try engine.limits().maxInputBytes, original.maxInputBytes)
        expectError(.resourceLimit) { _ = try engine.layout("x+y+z", options: limited) }
    }

    func testRenderSvgRgbaAndCanvasCommands() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        let svg = try engine.renderSvg(
            "\\frac{a+b}{c}",
            layout: .displayStyle,
            options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        XCTAssertTrue(svg.contains("<svg"))
        XCTAssertTrue(svg.contains("<path"))
        XCTAssertTrue(svg.contains("<rect"))
        XCTAssertTrue(svg.contains("currentColor"))
        let resolvedSvg = try engine.renderSvg(
            "\\frac{a+b}{c}",
            layout: .displayStyle,
            options: SvgOptions(
                pxPerEm: 32.0,
                rgbaColor: 0x112233FF,
                colorMode: .resolved,
                backgroundRgba: 0xFFFFFFFF,
                precisionDigits: 2
            )
        )
        XCTAssertFalse(resolvedSvg.contains("currentColor"))
        XCTAssertTrue(resolvedSvg.lowercased().contains("#112233"))
        XCTAssertTrue(resolvedSvg.contains("fill=\"#ffffff\""))
        let image = try engine.renderRgba(
            "\\frac{a+b}{c}",
            layout: .displayStyle,
            options: RgbaOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        XCTAssertGreaterThan(image.width, 10)
        XCTAssertGreaterThan(image.height, 10)
        XCTAssertEqual(image.rgba.count, image.width * image.height * 4)
        XCTAssertEqual(image.bytesPerRow, image.width * 4)
        XCTAssertEqual(image.pixelFormat, .straightRGBA8)
        XCTAssertEqual(image.colorSpace, .sRGB)
        XCTAssertFalse(image.premultiplied)
        let bytes = [UInt8](image.rgba)
        var painted = false
        var index = 3
        while index < bytes.count {
            if bytes[index] > 0 {
                painted = true
                break
            }
            index += 4
        }
        XCTAssertTrue(painted)
        let sized = try engine.renderRgba(
            "\\frac{a+b}{c}",
            layout: .displayStyle,
            options: RgbaOptions(pxPerEm: 32.0, widthPx: 120, heightPx: 80, premultiplied: true)
        )
        XCTAssertEqual(sized.width, 120)
        XCTAssertEqual(sized.height, 80)
        XCTAssertEqual(sized.bytesPerRow, 480)
        XCTAssertTrue(sized.premultiplied)
        XCTAssertEqual(sized.pixelFormat, .premultipliedRGBA8)
        let commands = try engine.sceneToCommands(
            "\\frac{a+b}{c}",
            layout: .displayStyle,
            options: DrawOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        XCTAssertEqual(commands.schemaVersion, "draw-commands/1")
        XCTAssertEqual(commands.units, "px")
        XCTAssertEqual(commands.paint, "resolved")
        XCTAssertGreaterThanOrEqual(commands.items.count, 3)
        XCTAssertGreaterThan(commands.width, 1.0)
        let theme = try engine.sceneToCommands(
            "\\frac{a+b}{c}",
            options: DrawOptions(units: .em, paint: .theme)
        )
        XCTAssertEqual(theme.units, "em")
        XCTAssertEqual(theme.paint, "theme")
        XCTAssertNil(theme.pxPerEm)
        XCTAssertTrue(
            theme.items.contains { ($0.fill ?? "") == "currentColor" || ($0.stroke ?? "") == "currentColor" }
        )
        let scene = try engine.layout("\\frac{a+b}{c}", options: .displayStyle)
        let sceneMetrics = try scene.metrics()
        let sceneTheme = try scene.sceneToCommands(options: DrawOptions(units: .em, paint: .theme))
        XCTAssertEqual(sceneTheme.width, sceneMetrics.width, accuracy: 1e-12)
        XCTAssertEqual(sceneTheme.ascent, sceneMetrics.ascent, accuracy: 1e-12)
        XCTAssertEqual(sceneTheme.descent, sceneMetrics.descent, accuracy: 1e-12)
        XCTAssertTrue(sceneTheme.items.allSatisfy { $0.d.hasPrefix("M") })
    }

    func testRenderMathmlAndWarnings() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        let plain = try engine.renderMathml("x^2")
        XCTAssertTrue(plain.markup.contains("<math"))
        XCTAssertTrue(plain.warnings.isEmpty)
        let display = try engine.renderMathml(
            "x^2",
            options: RequestOptions(format: "tex", display: true)
        )
        XCTAssertTrue(display.markup.contains("<math"))
        let fromMathml = try engine.renderMathml(
            "<math><mi>y</mi></math>",
            options: RequestOptions(format: "mathml")
        )
        XCTAssertTrue(fromMathml.markup.contains("<math"))
        let exported = try engine.exportText("\\frac{a+b}{c}")
        XCTAssertEqual(exported.format, "tex")
        XCTAssertEqual(exported.text, "\\frac{a + b}{c}")
        XCTAssertTrue(exported.losses.isEmpty)
        XCTAssertTrue(exported.warnings.isEmpty)
        let speech = try engine.speech("\\frac{a+b}{c}")
        XCTAssertEqual(speech.document.schemaVersion, "speech/1")
        XCTAssertFalse(speech.text.isEmpty)
        XCTAssertTrue(speech.warnings.isEmpty)
        expectError(.parse) {
            _ = try engine.renderMathml("\\frac{", options: RequestOptions(format: "tex"))
        }
    }

    func testLimitsCacheAndErrors() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        let original = try engine.limits()
        XCTAssertEqual(original.maxInputBytes, 4096)
        XCTAssertEqual(try MathwrightEngine.defaultLimits().maxInputBytes, original.maxInputBytes)
        try engine.clearCache()
        var tight = original
        tight.maxInputBytes = 4
        try engine.setLimits(tight)
        let updated = try engine.limits()
        XCTAssertEqual(updated.maxInputBytes, 4)
        expectError(.resourceLimit) { _ = try engine.parse("x+y+z", format: "tex") }
        try engine.setLimits(original)

        let untrusted = try MathwrightEngine.limits(for: .untrusted)
        XCTAssertLessThan(untrusted.maxPixels, original.maxPixels)
        try engine.setLimitsProfile(.untrusted)
        XCTAssertEqual(try engine.limits().maxInputBytes, untrusted.maxInputBytes)
        try engine.resetLimits()
        XCTAssertEqual(try engine.limits().maxInputBytes, original.maxInputBytes)

        var outputTight = original
        outputTight.maxOutputBytes = 8
        try engine.setLimits(outputTight)
        expectError(.resourceLimit) { _ = try engine.parse("x", format: "tex") }
        try engine.setLimits(original)

        var rasterTight = original
        rasterTight.maxPixels = 1
        try engine.setLimits(rasterTight)
        let limitedScene = try engine.layout("\\frac{a+b}{c}", options: .displayStyle)
        expectError(.resourceLimit) {
            _ = try limitedScene.renderRgba(
                options: RgbaOptions(pxPerEm: 24.0, rgbaColor: 0x000000FF)
            )
        }
        limitedScene.close()
        try engine.setLimits(original)

        let nulError = expectFailure { _ = try engine.layout("x\u{0}y") }
        XCTAssertEqual(nulError.status, .invalidArgument)

        let unsupported = expectFailure { _ = try engine.layout("\\unknowncommand{x}") }
        XCTAssertEqual(unsupported.status, .unsupported)
        XCTAssertEqual(unsupported.code, "unsupported")
        XCTAssertEqual(unsupported.kind, "unsupported")
        XCTAssertEqual(unsupported.stage, "input")
        XCTAssertEqual(unsupported.offset, 0)
        XCTAssertEqual(unsupported.byteSpan?.start, 0)
        XCTAssertEqual(unsupported.span?.start, 0)
        XCTAssertEqual(detailString(unsupported.details, "command"), "unknowncommand")

        let greek = expectFailure { _ = try engine.layout("\\text{α}\\unknowncommand{x}") }
        XCTAssertEqual(greek.status, .unsupported)
        XCTAssertEqual(greek.byteSpan?.start, 9)
        XCTAssertEqual(greek.span?.start, 8)
        XCTAssertEqual(greek.offset, 8)

        let parseError = expectFailure { _ = try engine.layout("\\frac{a") }
        XCTAssertEqual(parseError.status, .parse)
        XCTAssertEqual(parseError.code, "parse")
        XCTAssertEqual(parseError.kind, "parse")
        XCTAssertEqual(parseError.stage, "input")
        XCTAssertEqual(parseError.format, "tex")
        XCTAssertNotNil(parseError.offset)
        XCTAssertNotNil(parseError.byteSpan)
        XCTAssertEqual(parseError.offset, parseError.span?.start)
        XCTAssertEqual(parseError.byteSpan?.start, parseError.offset)
        XCTAssertTrue(parseError.message.contains("parse error"))

        let utf8Error = expectFailure {
            _ = try engine.parse(Data([0xFF, 0xFE]), format: "tex")
        }
        XCTAssertNotEqual(utf8Error.status, .ok)
        XCTAssertEqual(utf8Error.format, "tex")

        let astCjk =
            "{\"input_schema\":\"ast-json/1\",\"display\":false,\"expression\":" +
            "{\"id\":0,\"kind\":{\"type\":\"operator\",\"symbol\":\"中\"," +
            "\"variant\":\"normal\",\"role\":\"ordinary\"}}}"
        let missing = expectFailure {
            _ = try engine.measure(Data(astCjk.utf8), format: "ast-json", display: false)
        }
        XCTAssertEqual(missing.status, .missingGlyph)
        XCTAssertEqual(missing.stage, "font")
        XCTAssertEqual(detailNumber(missing.details, "glyph_code_point"), 0x4E2D)
        engine.close()
    }

    func testMultipleEnginesDeterminismAndRgbaChannels() throws {
        let font = try loadFont()
        let formula = "\\textcolor{red}{x}"
        let first = try makeEngine(font: font)
        let svgFirst = try first.renderSvg(
            formula,
            options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        let imageFirst = try first.renderRgba(
            formula,
            options: RgbaOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        XCTAssertTrue(findRedPixel(imageFirst.rgba))
        var copy = imageFirst.rgba
        copy[0] ^= 0x7F
        XCTAssertNotEqual(imageFirst.rgba[0], copy[0])
        first.close()

        let second = try makeEngine(font: font)
        let svgSecond = try second.renderSvg(
            formula,
            options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        let imageSecond = try second.renderRgba(
            formula,
            options: RgbaOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
        )
        XCTAssertEqual(svgSecond, svgFirst)
        XCTAssertEqual(imageSecond.rgba, imageFirst.rgba)
        second.close()
    }

    func testValidationAndSizeChecks() throws {
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        let original = try engine.limits()
        expectError(.invalidArgument) { _ = try engine.parse(Data(), format: "tex") }
        expectError(.invalidArgument) { _ = try engine.validate("", format: "tex") }
        expectError(.invalidArgument) { _ = try engine.inspect(Data(), format: "tex") }
        expectError(.invalidArgument) { _ = try engine.inspectJson(Data()) }
        expectError(.invalidArgument) { _ = try engine.measure(Data(), format: "tex") }
        expectError(.invalidArgument) { _ = try engine.registerFont(name: "lm", data: Data()) }
        expectError(.invalidArgument) { _ = try engine.registerFont(name: "", data: font) }
        expectError(.invalidArgument) { _ = try engine.deserializeScene(Data()) }
        expectError(.invalidArgument) {
            _ = try engine.renderSvg("x", options: SvgOptions(pxPerEm: 0))
        }
        expectError(.invalidArgument) {
            _ = try engine.renderSvg("x", options: SvgOptions(pxPerEm: -1))
        }
        expectError(.invalidArgument) {
            _ = try engine.renderSvg("x", options: SvgOptions(pxPerEm: .infinity))
        }
        expectError(.invalidArgument) {
            _ = try engine.renderRgba("x", options: RgbaOptions(pxPerEm: .nan))
        }
        expectError(.invalidArgument) {
            _ = try engine.sceneToCommands("x", options: DrawOptions(pxPerEm: 0))
        }
        expectError(.invalidArgument) {
            _ = try RgbaImage(width: 0, height: 1, rgba: Data())
        }
        expectError(.invalidArgument) {
            _ = try RgbaImage(width: 2, height: 2, rgba: Data([0, 1, 2]))
        }
        let scene = try engine.layout("x")
        scene.close()
        expectError(.invalidArgument) { _ = try scene.metrics() }
        expectError(.invalidArgument) { _ = try scene.itemCount() }
        expectError(.invalidArgument) { _ = try scene.serialize() }
        expectError(.invalidArgument) { _ = try scene.warnings() }
        expectError(.invalidArgument) { _ = try scene.renderSvg() }
        expectError(.invalidArgument) { _ = try scene.renderRgba() }
        expectError(.invalidArgument) { _ = try scene.sceneToCommands() }
        engine.close()
        expectError(.invalidArgument) { _ = try engine.capabilities() }
        expectError(.invalidArgument) { try engine.setDefaultMathFont(0) }
        expectError(.invalidArgument) { try engine.setLimits(original) }
        expectError(.invalidArgument) { try engine.setLimitsProfile(.untrusted) }
        expectError(.invalidArgument) { _ = try engine.limits() }
        expectError(.invalidArgument) { _ = try engine.fonts() }
    }

    func testCGImageHelper() throws {
        #if canImport(CoreGraphics)
        let font = try loadFont()
        let engine = try makeEngine(font: font)
        defer { engine.close() }
        let image = try engine.renderRgba(
            "\\frac{a+b}{c}",
            options: RgbaOptions(pxPerEm: 24.0)
        )
        let cgImage = try image.makeCGImage()
        XCTAssertEqual(cgImage.width, image.width)
        XCTAssertEqual(cgImage.height, image.height)
        XCTAssertEqual(cgImage.bitsPerComponent, 8)
        XCTAssertEqual(cgImage.bitsPerPixel, 32)
        XCTAssertEqual(cgImage.alphaInfo, .last)
        if let name = cgImage.colorSpace?.name {
            XCTAssertEqual(name as String, CGColorSpace.sRGB as String)
        } else {
            XCTFail("CGImage should have a named sRGB color space")
        }
        if let providerData = cgImage.dataProvider?.data {
            let bytes = providerData as Data
            XCTAssertEqual(bytes.prefix(image.rgba.count), image.rgba.prefix(image.rgba.count))
        } else {
            XCTFail("CGImage should have a data provider")
        }
        let premultiplied = try RgbaImage(
            width: 1,
            height: 1,
            rgba: Data([10, 20, 30, 40]),
            premultiplied: true
        )
        let premultipliedImage = try premultiplied.makeCGImage()
        XCTAssertEqual(premultipliedImage.alphaInfo, .premultipliedLast)
        #else
        throw XCTSkip("CoreGraphics is unavailable on this platform")
        #endif
    }
}
