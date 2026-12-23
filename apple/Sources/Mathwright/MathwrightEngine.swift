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
        var raw = mw_engine_options_t()
        raw.struct_size = MemoryLayout<mw_engine_options_t>.size
        raw.abi_version = UInt32(MW_ABI_VERSION)
        raw.max_cache_entries = options.maxCacheEntries
        raw.flags = options.autoDefaultFonts ? UInt32(MW_ENGINE_AUTO_DEFAULT_FONTS) : 0
        var created: OpaquePointer?
        let status = mw_engine_create(&raw, &created)
        if !NativeSupport.isOK(status) {
            throw NativeSupport.makeError(status: status)
        }
        guard let created else {
            throw MathwrightError(code: .internalError, message: "native engine creation returned a null handle")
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
            throw MathwrightError(code: .invalidArgument, message: "font name is empty")
        }
        if data.isEmpty {
            throw MathwrightError(code: .invalidArgument, message: "font data is empty")
        }
        return try withOpenHandle { handle in
            var id: UInt32 = 0
            let status = try NativeSupport.withCString(name, label: "font name") { namePointer in
                try data.withUnsafeBytes { raw -> mw_status in
                    guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                        throw MathwrightError(code: .invalidArgument, message: "font data is empty")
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
            throw MathwrightError(code: .invalidArgument, message: "font name is empty")
        }
        if data.isEmpty {
            throw MathwrightError(code: .invalidArgument, message: "font data is empty")
        }
        return try withOpenHandle { handle in
            var id: UInt32 = 0
            let status = try NativeSupport.withCString(name, label: "font name") { namePointer in
                try data.withUnsafeBytes { raw -> mw_status in
                    guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                        throw MathwrightError(code: .invalidArgument, message: "font data is empty")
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
        try parse(Data(input.utf8), format: format)
    }

    /// Parses bytes in an explicit format, or auto-detects when `format` is nil.
    public func parse(_ data: Data, format: String? = nil) throws -> ParseResult {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withOptionalCString(format) { formatPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(ParseResult.self, format: format, input: data) { outPtr, outLen in
                        mw_engine_parse_json(handle, formatPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Validates UTF-8 input in an explicit format and returns the decoded validation report.
    public func validate(_ input: String, format: String = "tex") throws -> ValidationReport {
        try validate(Data(input.utf8), format: format)
    }

    /// Validates bytes in an explicit format, or auto-detects when `format` is nil.
    public func validate(_ data: Data, format: String? = nil) throws -> ValidationReport {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.withOptionalCString(format) { formatPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(ValidationReport.self, format: format, input: data) { outPtr, outLen in
                        mw_engine_validate_json(handle, formatPointer, base, count, outPtr, outLen)
                    }
                }
            }
        }
    }

    /// Inspects UTF-8 input without rendering and returns the decoded inspection result.
    public func inspect(_ input: String, format: String = "tex", display: Bool = false) throws -> Inspection {
        try inspect(Data(input.utf8), format: format, display: display)
    }

    /// Inspects bytes without rendering and returns the decoded inspection result.
    public func inspect(_ data: Data, format: String? = nil, display: Bool = false) throws -> Inspection {
        try NativeSupport.validateInput(data)
        let displayFlag: Int32 = display ? 1 : 0
        return try withOpenHandle { handle in
            try NativeSupport.withOptionalCString(format) { formatPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(Inspection.self, format: format, input: data) { outPtr, outLen in
                        mw_engine_inspect_json(
                            handle,
                            formatPointer,
                            base,
                            count,
                            displayFlag,
                            outPtr,
                            outLen
                        )
                    }
                }
            }
        }
    }

    /// Measures UTF-8 input without rendering and returns decoded em measurements.
    public func measure(_ input: String, format: String = "tex", display: Bool = false) throws -> Measurements {
        try measure(Data(input.utf8), format: format, display: display)
    }

    /// Measures bytes without rendering and returns decoded em measurements.
    public func measure(_ data: Data, format: String? = nil, display: Bool = false) throws -> Measurements {
        try NativeSupport.validateInput(data)
        let displayFlag: Int32 = display ? 1 : 0
        return try withOpenHandle { handle in
            try NativeSupport.withOptionalCString(format) { formatPointer in
                try NativeSupport.withInputBytes(data) { base, count in
                    try NativeSupport.decodeJSON(Measurements.self, format: format, input: data) { outPtr, outLen in
                        mw_engine_measure_json(
                            handle,
                            formatPointer,
                            base,
                            count,
                            displayFlag,
                            outPtr,
                            outLen
                        )
                    }
                }
            }
        }
    }

    /// Lays out a TeX formula into an owned Scene.
    public func layout(_ tex: String, options: LayoutOptions = LayoutOptions()) throws -> MathwrightScene {
        try NativeSupport.validateCString(tex, label: "tex")
        return try layoutInput(Data(tex.utf8), format: "tex", options: options)
    }

    /// Lays out input bytes in an explicit format into an owned Scene.
    public func layoutInput(
        _ data: Data,
        format: String,
        options: LayoutOptions = LayoutOptions()
    ) throws -> MathwrightScene {
        try NativeSupport.validateInput(data)
        let sceneHandle = try withOpenHandle { handle in
            try MathwrightEngine.layoutScene(
                handle: handle,
                data: data,
                format: format,
                options: options
            )
        }
        return MathwrightScene(handle: sceneHandle)
    }

    /// Renders input bytes in an explicit format to MathML Core markup.
    public func renderMathml(
        _ data: Data,
        format: String? = nil,
        options: LayoutOptions = LayoutOptions()
    ) throws -> String {
        try NativeSupport.validateInput(data)
        return try withOpenHandle { handle in
            try NativeSupport.renderMathml(handle: handle, data: data, format: format, options: options)
        }
    }

    /// Renders UTF-8 input in an explicit format to MathML Core markup.
    public func renderMathml(
        _ input: String,
        format: String? = nil,
        options: LayoutOptions = LayoutOptions()
    ) throws -> String {
        try renderMathml(Data(input.utf8), format: format, options: options)
    }

    /// Returns and clears warnings collected by the last layout or MathML call.
    public func takeWarningsJson() throws -> String {
        try withOpenHandle { handle in
            try NativeSupport.takeWarningsJson(handle: handle)
        }
    }

    /// Deserializes a postcard or JSON Scene using the engine fonts.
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
                        code: .internalError,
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
        try NativeSupport.validateRenderOptions(options.toRenderOptions())
        return try withOpenHandle { handle in
            let scene = try MathwrightEngine.layoutScene(
                handle: handle,
                data: Data(tex.utf8),
                format: "tex",
                options: layout
            )
            defer { mw_scene_destroy(scene) }
            return try MathwrightEngine.renderSceneSvg(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Lays out and renders TeX to straight RGBA pixels.
    public func renderRgba(
        _ tex: String,
        layout: LayoutOptions = LayoutOptions(),
        options: RgbaOptions = RgbaOptions()
    ) throws -> RgbaImage {
        try NativeSupport.validateCString(tex, label: "tex")
        try NativeSupport.validateRenderOptions(options.toRenderOptions())
        return try withOpenHandle { handle in
            let scene = try MathwrightEngine.layoutScene(
                handle: handle,
                data: Data(tex.utf8),
                format: "tex",
                options: layout
            )
            defer { mw_scene_destroy(scene) }
            return try MathwrightEngine.renderSceneRgba(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Lays out and converts input to decoded Canvas commands.
    public func sceneToCommands(
        _ tex: String,
        layout: LayoutOptions = LayoutOptions(),
        options: RenderOptions = RenderOptions()
    ) throws -> DrawCommands {
        try NativeSupport.validateCString(tex, label: "tex")
        try NativeSupport.validateRenderOptions(options)
        return try withOpenHandle { handle in
            let scene = try MathwrightEngine.layoutScene(
                handle: handle,
                data: Data(tex.utf8),
                format: "tex",
                options: layout
            )
            defer { mw_scene_destroy(scene) }
            return try MathwrightEngine.renderSceneCommands(
                scene: scene,
                options: options
            )
        }
    }

    /// Returns the active resource limits.
    public func limits() throws -> Limits {
        try withOpenHandle { handle in
            var raw = mw_limits_t()
            raw.struct_size = MemoryLayout<mw_limits_t>.size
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
        raw.struct_size = MemoryLayout<mw_limits_t>.size
        let status = mw_engine_default_limits(&raw)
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
            throw MathwrightError(code: .invalidArgument, message: "MathwrightEngine is closed")
        }
        return try body(handle)
    }

    static func layoutScene(
        handle: OpaquePointer,
        data: Data,
        format: String,
        options: LayoutOptions
    ) throws -> OpaquePointer {
        var layoutOptions = NativeSupport.layoutOptions(options)
        var scene: OpaquePointer?
        let status = try NativeSupport.withOptionalCString(format) { formatPointer in
            try NativeSupport.withInputBytes(data) { base, count in
                mw_engine_layout_input(handle, formatPointer, base, count, &layoutOptions, &scene)
            }
        }
        if !NativeSupport.isOK(status) {
            throw NativeSupport.makeError(status: status, format: format, input: data)
        }
        guard let scene else {
            throw MathwrightError(
                code: .internalError,
                message: "native layout returned a null scene"
            )
        }
        return scene
    }

    static func renderSceneSvg(scene: OpaquePointer, options: RenderOptions) throws -> String {
        try NativeSupport.renderSvg(scene: scene, options: options)
    }

    static func renderSceneRgba(scene: OpaquePointer, options: RenderOptions) throws -> RgbaImage {
        try NativeSupport.renderRgba(scene: scene, options: options)
    }

    static func renderSceneCommands(scene: OpaquePointer, options: RenderOptions) throws -> DrawCommands {
        var renderOptions = try NativeSupport.renderOptions(options)
        return try NativeSupport.decodeJSON(DrawCommands.self) { outPtr, outLen in
            mw_scene_to_commands(scene, &renderOptions, outPtr, outLen)
        }
    }
}
