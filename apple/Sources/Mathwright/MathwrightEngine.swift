import CMathwrightFFI
import Foundation

/// Owned Mathwright engine over the native C ABI.
///
/// `MathwrightEngine` synchronizes calls with an internal lock, matching the C ABI thread model.
/// It releases its native handle in `deinit` and through `close()`. Repeated `close()` calls are
/// safe. Public methods return owned Swift values and never expose internal buffers or pointers.
public final class MathwrightEngine: @unchecked Sendable {
    private let lock = NSLock()
    private var handle: OpaquePointer?
    private var isClosed = false

    /// Creates an engine with explicit construction options.
    public init(options: EngineOptions = EngineOptions()) throws {
        var raw = NativeSupport.engineOptions(options)
        var created: OpaquePointer?
        let status = mw_engine_create(&raw, &created)
        if !NativeSupport.isOK(status) {
            throw NativeSupport.makeError(status: status)
        }
        guard let created else {
            throw MathwrightError(status: .internalError, message: "native engine creation returned a null handle")
        }
        self.handle = created
    }

    deinit {
        close()
    }

    /// Package version reported by the statically linked native library.
    public static var packageVersion: String {
        guard let pointer = mw_version_string() else { return "" }
        return String(cString: pointer)
    }

    /// C ABI version reported by the statically linked native library.
    public static var supportedABIVersion: UInt32 {
        mw_abi_version()
    }

    /// Returns the native C ABI version.
    public func abiVersion() throws -> UInt32 {
        try withOpenHandle { _ in MathwrightEngine.supportedABIVersion }
    }

    /// Returns the Mathwright package version.
    public func version() throws -> String {
        try withOpenHandle { _ in MathwrightEngine.packageVersion }
    }

    /// Returns the decoded `capabilities/1` document.
    public func capabilities() throws -> Capabilities {
        try withOpenHandle { handle in
            try NativeSupport.decodeJSON(Capabilities.self) { outPtr, outLen in
                mw_engine_capabilities_json(handle, outPtr, outLen)
            }
        }
    }

    /// Registers an OpenType math font from owned data and returns its font id.
    ///
    /// The native library copies the bytes during the call, so the caller may discard `data`
    /// afterwards.
    public func registerFont(name: String, data: Data) throws -> UInt32 {
        if name.isEmpty {
            throw MathwrightError(status: .invalidArgument, message: "font name is empty")
        }
        if data.isEmpty {
            throw MathwrightError(status: .invalidArgument, message: "font data is empty")
        }
        return try withOpenHandle { handle in
            var id: UInt32 = 0
            let status = try NativeSupport.withCString(name, label: "font name") { namePointer in
                try data.withUnsafeBytes { raw -> mw_status in
                    guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                        throw MathwrightError(status: .invalidArgument, message: "font data is empty")
                    }
                    return mw_engine_register_font(handle, namePointer, base, raw.count, &id)
                }
            }
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return id
        }
    }

    /// Registers an OpenType math font loaded from a file URL.
    public func registerFont(name: String, url: URL) throws -> UInt32 {
        let data = try Data(contentsOf: url)
        return try registerFont(name: name, data: data)
    }

    /// Selects the default math font by id.
    public func setDefaultMathFont(_ id: UInt32) throws {
        try withOpenHandle { handle in
            let status = mw_engine_set_default_math_font(handle, id)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Registers a text font used by `\text{}` shaping and returns its font id.
    public func registerTextFont(name: String, data: Data) throws -> UInt32 {
        if name.isEmpty {
            throw MathwrightError(status: .invalidArgument, message: "font name is empty")
        }
        if data.isEmpty {
            throw MathwrightError(status: .invalidArgument, message: "font data is empty")
        }
        return try withOpenHandle { handle in
            var id: UInt32 = 0
            let status = try NativeSupport.withCString(name, label: "font name") { namePointer in
                try data.withUnsafeBytes { raw -> mw_status in
                    guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                        throw MathwrightError(status: .invalidArgument, message: "font data is empty")
                    }
                    return mw_engine_register_text_font(handle, namePointer, base, raw.count, &id)
                }
            }
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return id
        }
    }

    /// Registers a text font loaded from a file URL.
    public func registerTextFont(name: String, url: URL) throws -> UInt32 {
        try registerTextFont(name: name, data: Data(contentsOf: url))
    }

    /// Selects the default text font by id.
    public func setDefaultTextFont(_ id: UInt32) throws {
        try withOpenHandle { handle in
            let status = mw_engine_set_default_text_font(handle, id)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Adds a text font at the end of the fallback chain.
    public func addTextFontFallback(_ id: UInt32) throws {
        try withOpenHandle { handle in
            let status = mw_engine_add_text_font_fallback(handle, id)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Replaces the text fallback chain with an explicit ordered list.
    public func setTextFontFallbacks(_ ids: [UInt32]) throws {
        try withOpenHandle { handle in
            let status = ids.withUnsafeBufferPointer { buffer in
                mw_engine_set_text_font_fallbacks(handle, buffer.baseAddress, buffer.count)
            }
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Clears the explicit text fallback chain.
    public func clearTextFontFallbacks() throws {
        try withOpenHandle { handle in
            let status = mw_engine_clear_text_font_fallbacks(handle)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Returns the compact `fonts/1` report as JSON.
    public func fontsJson() throws -> String {
        try withOpenHandle { handle in
            try NativeSupport.jsonString { outPtr, outLen in
                mw_engine_fonts_json(handle, outPtr, outLen)
            }
        }
    }

    /// Returns the decoded `fonts/1` font introspection report.
    public func fonts() throws -> FontsReport {
        try withOpenHandle { handle in
            try NativeSupport.decodeJSON(FontsReport.self) { outPtr, outLen in
                mw_engine_fonts_json(handle, outPtr, outLen)
            }
        }
    }

    /// Replaces or clears the active TeX preamble.
    public func setPreamble(_ preamble: String) throws {
        try withOpenHandle { handle in
            let length = preamble.utf8.count
            let status = try NativeSupport.withCString(preamble, label: "preamble") { pointer in
                mw_engine_set_preamble(handle, pointer, length)
            }
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Parses UTF-8 input in an explicit format and returns the decoded parse result.
    public func parse(_ input: String, format: String = "tex") throws -> ParseResult {
        try parse(input, options: RequestOptions(format: format))
    }

    /// Parses UTF-8 input with request-scoped options.
    public func parse(_ input: String, options: RequestOptions) throws -> ParseResult {
        try parse(Data(input.utf8), options: options, source: input)
    }

    /// Parses bytes in an explicit format.
    public func parse(_ data: Data, format: String = "tex") throws -> ParseResult {
        try parse(data, options: RequestOptions(format: format), source: nil)
    }

    /// Parses bytes with request-scoped options.
    public func parse(_ data: Data, options: RequestOptions) throws -> ParseResult {
        try parse(data, options: options, source: nil)
    }

    private func parse(_ data: Data, options: RequestOptions, source: String?) throws -> ParseResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withRequestOptions(options) { requestPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(
                        ParseResult.self,
                        format: options.format,
                        input: data,
                        source: source
                    ) { outPtr, outLen in
                        mw_engine_parse_json(handle, requestPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Validates UTF-8 input in an explicit format and returns the decoded validation report.
    public func validate(_ input: String, format: String = "tex") throws -> ValidationReport {
        try validate(input, options: RequestOptions(format: format))
    }

    /// Validates UTF-8 input with request-scoped options.
    public func validate(_ input: String, options: RequestOptions) throws -> ValidationReport {
        try validate(Data(input.utf8), options: options, source: input)
    }

    /// Validates bytes in an explicit format.
    public func validate(_ data: Data, format: String = "tex") throws -> ValidationReport {
        try validate(data, options: RequestOptions(format: format), source: nil)
    }

    /// Validates bytes with request-scoped options.
    public func validate(_ data: Data, options: RequestOptions) throws -> ValidationReport {
        try validate(data, options: options, source: nil)
    }

    private func validate(_ data: Data, options: RequestOptions, source: String?) throws -> ValidationReport {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withRequestOptions(options) { requestPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(
                        ValidationReport.self,
                        format: options.format,
                        input: data,
                        source: source
                    ) { outPtr, outLen in
                        mw_engine_validate_json(handle, requestPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Inspects UTF-8 input without rendering and returns the decoded inspection result.
    public func inspect(_ input: String, format: String = "tex", display: Bool = false) throws -> Inspection {
        try inspect(Data(input.utf8), options: RequestOptions(format: format, display: display), source: input)
    }

    /// Inspects UTF-8 input with request-scoped options.
    public func inspect(_ input: String, options: RequestOptions) throws -> Inspection {
        try inspect(Data(input.utf8), options: options, source: input)
    }

    /// Inspects bytes without rendering and returns the decoded inspection result.
    public func inspect(_ data: Data, format: String = "tex", display: Bool = false) throws -> Inspection {
        try inspect(data, options: RequestOptions(format: format, display: display), source: nil)
    }

    /// Inspects bytes with request-scoped options.
    public func inspect(_ data: Data, options: RequestOptions) throws -> Inspection {
        try inspect(data, options: options, source: nil)
    }

    private func inspect(_ data: Data, options: RequestOptions, source: String?) throws -> Inspection {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withRequestOptions(options) { requestPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(
                        Inspection.self,
                        format: options.format,
                        input: data,
                        source: source
                    ) { outPtr, outLen in
                        mw_engine_inspect_json(handle, requestPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Inspects UTF-8 input and returns raw JSON, optionally with section, depth and pagination filters.
    public func inspectJson(
        _ input: String,
        options: RequestOptions = RequestOptions(),
        filter: InspectOptions? = nil
    ) throws -> String {
        try inspectJson(Data(input.utf8), options: options, filter: filter, source: input)
    }

    /// Inspects bytes and returns raw JSON, optionally with section, depth and pagination filters.
    public func inspectJson(
        _ data: Data,
        options: RequestOptions = RequestOptions(),
        filter: InspectOptions? = nil
    ) throws -> String {
        try inspectJson(data, options: options, filter: filter, source: nil)
    }

    private func inspectJson(
        _ data: Data,
        options: RequestOptions,
        filter: InspectOptions?,
        source: String?
    ) throws -> String {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withRequestOptions(options) { requestPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.withInspectionFilter(filter) { filterPointer in
                        try NativeSupport.jsonString(
                            format: options.format,
                            input: data,
                            source: source
                        ) { outPtr, outLen in
                            if let filterPointer {
                                return mw_engine_inspect_json_filtered(
                                    handle,
                                    requestPointer,
                                    filterPointer,
                                    base,
                                    count,
                                    outPtr,
                                    outLen
                                )
                            }
                            return mw_engine_inspect_json(
                                handle,
                                requestPointer,
                                base,
                                count,
                                outPtr,
                                outLen
                            )
                        }
                    }
                }
            }
        }
    }

    /// Measures UTF-8 input without rendering and returns decoded em measurements.
    public func measure(_ input: String, format: String = "tex", display: Bool = false) throws -> Measurements {
        try measure(input, options: RequestOptions(format: format, display: display))
    }

    /// Measures UTF-8 input with request-scoped options.
    public func measure(_ input: String, options: RequestOptions) throws -> Measurements {
        try measure(Data(input.utf8), options: options, source: input)
    }

    /// Measures bytes without rendering and returns decoded em measurements.
    public func measure(_ data: Data, format: String = "tex", display: Bool = false) throws -> Measurements {
        try measure(data, options: RequestOptions(format: format, display: display), source: nil)
    }

    /// Measures bytes with request-scoped options.
    public func measure(_ data: Data, options: RequestOptions) throws -> Measurements {
        try measure(data, options: options, source: nil)
    }

    private func measure(_ data: Data, options: RequestOptions, source: String?) throws -> Measurements {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withRequestOptions(options) { requestPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(
                        Measurements.self,
                        format: options.format,
                        input: data,
                        source: source
                    ) { outPtr, outLen in
                        mw_engine_measure_json(handle, requestPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Computes absolute source regions for UTF-8 input with request-scoped options.
    public func sourceRegions(
        _ input: String,
        options: RequestOptions = RequestOptions()
    ) throws -> SourceRegionsResult {
        try sourceRegions(Data(input.utf8), options: options, source: input)
    }

    /// Computes absolute source regions for input bytes with request-scoped options.
    public func sourceRegions(
        _ data: Data,
        options: RequestOptions = RequestOptions()
    ) throws -> SourceRegionsResult {
        try sourceRegions(data, options: options, source: nil)
    }

    private func sourceRegions(
        _ data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> SourceRegionsResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            let json = try NativeSupport.sourceRegionsJson(
                handle: handle,
                data: data,
                options: options,
                source: source
            )
            return try NativeSupport.decodeJSON(
                SourceRegionsResult.self,
                text: json,
                format: options.format
            )
        }
    }

    /// Lays out UTF-8 input as self-contained breakable inline fragments.
    public func inlineFragments(
        _ input: String,
        options: RequestOptions = RequestOptions()
    ) throws -> InlineFragmentsResult {
        try NativeSupport.validateCString(input, label: "input")
        return try inlineFragments(Data(input.utf8), options: options, source: input)
    }

    /// Lays out input bytes as self-contained breakable inline fragments.
    public func inlineFragments(
        _ data: Data,
        options: RequestOptions = RequestOptions()
    ) throws -> InlineFragmentsResult {
        try inlineFragments(data, options: options, source: nil)
    }

    private func inlineFragments(
        _ data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> InlineFragmentsResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            let json = try NativeSupport.inlineFragmentsJson(
                handle: handle,
                data: data,
                options: options,
                source: source
            )
            return try NativeSupport.decodeJSON(
                InlineFragmentsResult.self,
                text: json,
                format: options.format
            )
        }
    }

    /// Lays out a TeX formula into an owned Scene.
    public func layout(_ tex: String, options: LayoutOptions = LayoutOptions()) throws -> MathwrightScene {
        try layout(tex, options: RequestOptions(layout: options))
    }

    /// Lays out UTF-8 input with request-scoped format, preamble and limits.
    public func layout(_ input: String, options: RequestOptions) throws -> MathwrightScene {
        try NativeSupport.validateCString(input, label: "input")
        return try layout(Data(input.utf8), options: options, source: input)
    }

    /// Lays out input bytes in an explicit format into an owned Scene.
    public func layoutInput(
        _ data: Data,
        format: String = "tex",
        options: LayoutOptions = LayoutOptions()
    ) throws -> MathwrightScene {
        try layout(data, options: RequestOptions(format: format, display: options.display), source: nil)
    }

    /// Lays out input bytes with request-scoped options into an owned Scene.
    public func layoutInput(_ data: Data, options: RequestOptions) throws -> MathwrightScene {
        try layout(data, options: options, source: nil)
    }

    private func layout(
        _ data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> MathwrightScene {
        try NativeSupport.validateInput(data)
        let sceneHandle = try withOpenHandle { handle in
            try NativeSupport.layoutScene(handle: handle, data: data, options: options, source: source)
        }
        return MathwrightScene(handle: sceneHandle)
    }

    /// Renders input bytes in an explicit format to MathML Core markup and diagnostics.
    public func renderMathml(
        _ data: Data,
        format: String = "tex",
        options: LayoutOptions = LayoutOptions()
    ) throws -> MathmlResult {
        try renderMathml(data, options: RequestOptions(format: format, display: options.display), source: nil)
    }

    /// Renders input bytes with request-scoped options to MathML Core markup and diagnostics.
    public func renderMathml(_ data: Data, options: RequestOptions) throws -> MathmlResult {
        try renderMathml(data, options: options, source: nil)
    }

    /// Renders UTF-8 input in an explicit format to MathML Core markup and diagnostics.
    public func renderMathml(
        _ input: String,
        format: String = "tex",
        options: LayoutOptions = LayoutOptions()
    ) throws -> MathmlResult {
        try renderMathml(input, options: RequestOptions(format: format, display: options.display))
    }

    /// Renders UTF-8 input with request-scoped options to MathML Core markup and diagnostics.
    public func renderMathml(_ input: String, options: RequestOptions) throws -> MathmlResult {
        try NativeSupport.validateCString(input, label: "input")
        return try renderMathml(Data(input.utf8), options: options, source: input)
    }

    private func renderMathml(
        _ data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> MathmlResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            let output = try NativeSupport.renderMathml(
                handle: handle,
                data: data,
                options: options,
                source: source
            )
            let warnings = try NativeSupport.decodeWarnings(output.warningsJson, format: options.format)
            return MathmlResult(markup: output.markup, warnings: warnings)
        }
    }

    /// Exports UTF-8 input to canonical TeX, UnicodeMath or OMML text with diagnostics.
    public func exportText(
        _ input: String,
        target: String = "tex",
        options: RequestOptions = RequestOptions()
    ) throws -> TextExportResult {
        try NativeSupport.validateCString(input, label: "input")
        try NativeSupport.validateCString(target, label: "target")
        return try exportText(Data(input.utf8), target: target, options: options, source: input)
    }

    private func exportText(
        _ data: Data,
        target: String,
        options: RequestOptions,
        source: String?
    ) throws -> TextExportResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            let json = try NativeSupport.exportTextJson(
                handle: handle,
                data: data,
                target: target,
                options: options,
                source: source
            )
            return try NativeSupport.decodeJSON(TextExportResult.self, text: json, format: options.format)
        }
    }

    /// Builds a neutral `speech/1` plan and basic English speech text.
    public func speech(
        _ input: String,
        options: RequestOptions = RequestOptions()
    ) throws -> SpeechResult {
        try NativeSupport.validateCString(input, label: "input")
        return try speech(Data(input.utf8), options: options, source: input)
    }

    private func speech(
        _ data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> SpeechResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            let json = try NativeSupport.speechJson(
                handle: handle,
                data: data,
                options: options,
                source: source
            )
            return try NativeSupport.decodeJSON(SpeechResult.self, text: json, format: options.format)
        }
    }

    /// Deserializes an experimental postcard or JSON Scene using the engine fonts.
    public func deserializeScene(_ data: Data) throws -> MathwrightScene {
        try NativeSupport.validateInput(data)
        let sceneHandle = try withOpenHandle { handle in
            try NativeSupport.withInputBytes(data) { base, count in
                var scene: OpaquePointer?
                let status = mw_scene_deserialize(handle, base, count, &scene)
                if !NativeSupport.isOK(status) {
                    throw NativeSupport.makeError(status: status, input: data)
                }
                guard let scene else {
                    throw MathwrightError(
                        status: .internalError,
                        message: "native deserialize returned a null scene"
                    )
                }
                return scene
            }
        }
        return MathwrightScene(handle: sceneHandle)
    }

    /// Lays out and renders TeX to SVG.
    public func renderSvg(
        _ tex: String,
        layout: LayoutOptions = LayoutOptions(),
        options: SvgOptions = SvgOptions()
    ) throws -> String {
        try NativeSupport.validateCString(tex, label: "tex")
        return try renderSvg(tex, request: RequestOptions(layout: layout), options: options)
    }

    /// Lays out and renders input with request-scoped options to SVG.
    public func renderSvg(
        _ input: String,
        request: RequestOptions,
        options: SvgOptions = SvgOptions()
    ) throws -> String {
        try NativeSupport.validateCString(input, label: "input")
        let renderOptions = options.toRenderOptions()
        try NativeSupport.validateRenderOptions(renderOptions)
        return try withOpenHandle { handle in
            let scene = try NativeSupport.layoutScene(
                handle: handle,
                data: Data(input.utf8),
                options: request,
                source: input
            )
            defer { mw_scene_destroy(scene) }
            return try NativeSupport.renderSvg(scene: scene, options: renderOptions)
        }
    }

    /// Lays out and renders TeX to RGBA pixels.
    public func renderRgba(
        _ tex: String,
        layout: LayoutOptions = LayoutOptions(),
        options: RgbaOptions = RgbaOptions()
    ) throws -> RgbaImage {
        try NativeSupport.validateCString(tex, label: "tex")
        return try renderRgba(tex, request: RequestOptions(layout: layout), options: options)
    }

    /// Lays out and renders input with request-scoped options to RGBA pixels.
    public func renderRgba(
        _ input: String,
        request: RequestOptions,
        options: RgbaOptions = RgbaOptions()
    ) throws -> RgbaImage {
        try NativeSupport.validateCString(input, label: "input")
        let renderOptions = options.toRenderOptions()
        try NativeSupport.validateRenderOptions(renderOptions)
        return try withOpenHandle { handle in
            let scene = try NativeSupport.layoutScene(
                handle: handle,
                data: Data(input.utf8),
                options: request,
                source: input
            )
            defer { mw_scene_destroy(scene) }
            return try NativeSupport.renderRgba(scene: scene, options: renderOptions)
        }
    }

    /// Lays out and converts TeX to decoded Canvas commands.
    public func sceneToCommands(
        _ tex: String,
        layout: LayoutOptions = LayoutOptions(),
        options: DrawOptions = DrawOptions()
    ) throws -> DrawCommands {
        try NativeSupport.validateCString(tex, label: "tex")
        return try sceneToCommands(tex, request: RequestOptions(layout: layout), options: options)
    }

    /// Lays out and converts input with request-scoped options to decoded Canvas commands.
    public func sceneToCommands(
        _ input: String,
        request: RequestOptions,
        options: DrawOptions = DrawOptions()
    ) throws -> DrawCommands {
        try NativeSupport.validateCString(input, label: "input")
        try NativeSupport.validateDrawOptions(options)
        return try withOpenHandle { handle in
            let scene = try NativeSupport.layoutScene(
                handle: handle,
                data: Data(input.utf8),
                options: request,
                source: input
            )
            defer { mw_scene_destroy(scene) }
            return try NativeSupport.renderSceneCommands(scene: scene, options: options)
        }
    }

    /// Returns the active resource limits.
    public func limits() throws -> Limits {
        try withOpenHandle { handle in
            var raw = mw_limits_t()
            mw_limits_init(&raw)
            let status = mw_engine_get_limits(handle, &raw)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return Limits(raw: raw)
        }
    }

    /// Replaces resource limits and clears the layout cache.
    public func setLimits(_ limits: Limits) throws {
        try withOpenHandle { handle in
            var raw = mw_limits_t()
            limits.write(to: &raw)
            let status = mw_engine_set_limits(handle, &raw)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Returns the compiled default resource limits.
    public static func defaultLimits() throws -> Limits {
        var raw = mw_limits_t()
        mw_limits_init(&raw)
        let status = mw_engine_default_limits(&raw)
        if !NativeSupport.isOK(status) {
            throw NativeSupport.makeError(status: status)
        }
        return Limits(raw: raw)
    }

    /// Returns limits for a named profile.
    public static func limits(for profile: LimitsProfile) throws -> Limits {
        var raw = mw_limits_t()
        mw_limits_init(&raw)
        let status = try NativeSupport.withCString(profile.rawValue, label: "limits profile") { pointer in
            mw_limits_for_profile(pointer, &raw)
        }
        if !NativeSupport.isOK(status) {
            throw NativeSupport.makeError(status: status)
        }
        return Limits(raw: raw)
    }

    /// Resets resource limits to compiled defaults and clears the layout cache.
    public func resetLimits() throws {
        try withOpenHandle { handle in
            let status = mw_engine_reset_limits(handle)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Applies a named limits profile and clears the layout cache.
    public func setLimitsProfile(_ profile: LimitsProfile) throws {
        try withOpenHandle { handle in
            let status = try NativeSupport.withCString(profile.rawValue, label: "limits profile") { pointer in
                mw_engine_set_limits_profile(handle, pointer)
            }
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Clears the layout cache.
    public func clearCache() throws {
        try withOpenHandle { handle in
            let status = mw_engine_clear_cache(handle)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
        }
    }

    /// Releases the native engine handle. Repeated calls are safe.
    ///
    /// Existing Scenes remain usable after the engine is closed because each Scene owns its font
    /// data.
    public func close() {
        lock.lock()
        defer { lock.unlock() }
        guard !isClosed else { return }
        isClosed = true
        if let handle {
            mw_engine_destroy(handle)
        }
        handle = nil
    }

    private func withOpenHandle<T>(_ body: (OpaquePointer) throws -> T) throws -> T {
        lock.lock()
        defer { lock.unlock() }
        guard !isClosed, let handle else {
            throw MathwrightError(status: .invalidArgument, message: "MathwrightEngine is closed")
        }
        return try body(handle)
    }
}
