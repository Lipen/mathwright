import CMathwrightFFI
import Darwin
import Foundation

enum NativeSupport {
    static func isOK(_ status: mw_status) -> Bool {
        Int32(truncatingIfNeeded: status.rawValue) == 0
    }

    /// Converts a UTF-8 byte offset in a Swift String to a UTF-16 code unit offset.
    static func utf16Offset(forUTF8ByteOffset byteOffset: Int, in source: String) -> Int {
        let bytes = Array(source.utf8)
        let clamped = max(0, min(byteOffset, bytes.count))
        var offset = 0
        var index = 0
        while index < clamped {
            let lead = bytes[index]
            let width: Int
            if lead < 0x80 {
                width = 1
            } else if (lead & 0xE0) == 0xC0 {
                width = 2
            } else if (lead & 0xF0) == 0xE0 {
                width = 3
            } else if (lead & 0xF8) == 0xF0 {
                width = 4
            } else {
                width = 1
            }
            if index + width > clamped {
                break
            }
            offset += width == 4 ? 2 : 1
            index += width
        }
        return offset
    }

    static func localSpan(byteSpan: SourceSpan?, source: String?) -> SourceSpan? {
        guard let byteSpan else { return nil }
        guard let source else { return byteSpan }
        let start = utf16Offset(forUTF8ByteOffset: byteSpan.start, in: source)
        let end = utf16Offset(forUTF8ByteOffset: byteSpan.end, in: source)
        return SourceSpan(start: start, end: max(start, end))
    }

    static func makeError(
        status: mw_status,
        format: String? = nil,
        input: Data? = nil,
        source: String? = nil
    ) -> MathwrightError {
        _ = input
        let fallbackStatus = ErrorCode(status: status)
        guard let info = mw_last_error_info() else {
            return MathwrightError(
                status: fallbackStatus,
                message: "Mathwright operation failed",
                format: format
            )
        }
        let fields = info.pointee
        func copy(_ pointer: UnsafePointer<CChar>?) -> String? {
            guard let pointer else { return nil }
            return String(cString: pointer)
        }
        let errorStatus = ErrorCode(status: fields.status)
        let message = copy(fields.message) ?? "Mathwright operation failed"
        let byteSpan: SourceSpan? = fields.span_start >= 0
            ? SourceSpan(
                start: Int(fields.span_start),
                end: fields.span_end >= 0 ? Int(fields.span_end) : Int(fields.span_start)
            )
            : nil
        let span = localSpan(byteSpan: byteSpan, source: source)
        let line: Int? = fields.line > 0 ? Int(fields.line) : nil
        let column: Int? = fields.column > 0 ? Int(fields.column) : nil
        return MathwrightError(
            status: errorStatus,
            code: copy(fields.code),
            message: message,
            stage: copy(fields.stage),
            format: copy(fields.format) ?? format,
            path: copy(fields.path),
            span: span,
            byteSpan: byteSpan,
            line: line,
            column: column,
            detailsJson: copy(fields.details_json)
        )
    }

    static func copyAndFreeBytes(_ pointer: UnsafeMutablePointer<UInt8>, length: Int) -> Data {
        let data = Data(bytes: pointer, count: length)
        mw_buf_free(pointer, length)
        return data
    }

    static func takeBufferString(_ buffer: inout mw_buffer_t) -> String {
        guard let pointer = buffer.data else { return "" }
        let bytes = copyAndFreeBytes(pointer, length: buffer.len)
        buffer.data = nil
        buffer.len = 0
        return String(decoding: bytes, as: UTF8.self)
    }

    static func validateCString(_ string: String, label: String = "string") throws {
        if string.utf8.contains(0) {
            throw MathwrightError(
                status: .invalidArgument,
                message: "\(label) must not contain a NUL byte"
            )
        }
    }

    static func withCString<T>(
        _ string: String,
        label: String = "string",
        _ body: (UnsafePointer<CChar>) throws -> T
    ) throws -> T {
        try validateCString(string, label: label)
        return try string.withCString { try body($0) }
    }

    static func withInputBytes<T>(
        _ data: Data,
        _ body: (UnsafePointer<UInt8>, Int) throws -> T
    ) throws -> T {
        try data.withUnsafeBytes { raw in
            guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                throw MathwrightError(status: .invalidArgument, message: "input is empty")
            }
            return try body(base, raw.count)
        }
    }

    static func validateInput(_ data: Data) throws {
        if data.isEmpty {
            throw MathwrightError(status: .invalidArgument, message: "input is empty")
        }
    }

    static func jsonString(
        format: String? = nil,
        input: Data? = nil,
        source: String? = nil,
        _ call: (
            UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>,
            UnsafeMutablePointer<Int>
        ) -> mw_status
    ) throws -> String {
        var pointer: UnsafeMutablePointer<UInt8>?
        var length = 0
        let status = call(&pointer, &length)
        if !isOK(status) {
            throw makeError(status: status, format: format, input: input, source: source)
        }
        guard let pointer else {
            throw MathwrightError(
                status: .internalError,
                message: "native call returned a null JSON buffer",
                format: format
            )
        }
        let data = copyAndFreeBytes(pointer, length: length)
        return String(decoding: data, as: UTF8.self)
    }

    static func decodeJSON<T: Decodable>(
        _ type: T.Type,
        format: String? = nil,
        input: Data? = nil,
        source: String? = nil,
        _ call: (
            UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>,
            UnsafeMutablePointer<Int>
        ) -> mw_status
    ) throws -> T {
        let text = try jsonString(format: format, input: input, source: source, call)
        return try decodeJSON(type, text: text, format: format)
    }

    static func decodeJSON<T: Decodable>(
        _ type: T.Type,
        text: String,
        format: String? = nil
    ) throws -> T {
        do {
            return try JSONDecoder().decode(type, from: Data(text.utf8))
        } catch {
            throw MathwrightError(
                status: .internalError,
                message: "failed to decode native JSON: \(error)",
                format: format
            )
        }
    }

    static func decodeWarnings(_ json: String, format: String? = nil) throws -> [Diagnostic] {
        if json.isEmpty {
            return []
        }
        return try decodeJSON([Diagnostic].self, text: json, format: format)
    }

    static func withRequestOptions<T>(
        _ options: RequestOptions,
        _ body: (UnsafePointer<mw_request_options_t>) throws -> T
    ) throws -> T {
        try validateCString(options.format, label: "request format")
        if let wrapWidth = options.wrapWidth,
            !(wrapWidth.isFinite && wrapWidth > 0)
        {
            throw MathwrightError(
                status: .invalidArgument,
                message: "wrapWidth must be finite and positive"
            )
        }
        if options.wrapAlign != nil, options.wrapWidth == nil {
            throw MathwrightError(
                status: .invalidArgument,
                message: "wrapAlign requires wrapWidth"
            )
        }
        var raw = mw_request_options_t()
        mw_request_options_init(&raw)
        raw.flags = options.display ? UInt32(MW_REQUEST_DISPLAY) : 0
        raw.wrap_width = options.wrapWidth ?? 0
        raw.wrap_align = options.wrapAlign?.rawValue ?? UInt32(MW_WRAP_ALIGN_CENTER)
        if let limits = options.limits {
            raw.flags = raw.flags | UInt32(MW_REQUEST_LIMITS)
            limits.write(to: &raw.limits)
        }
        return try options.format.withCString { formatPointer in
            raw.format = formatPointer
            if let preamble = options.preamble {
                return try preamble.withCString { preamblePointer in
                    raw.preamble = preamblePointer
                    raw.preamble_len = preamble.utf8.count
                    return try body(&raw)
                }
            }
            return try body(&raw)
        }
    }

    static func withInspectionFilter<T>(
        _ options: InspectOptions?,
        _ body: (UnsafePointer<mw_inspection_filter_t>?) throws -> T
    ) throws -> T {
        guard let options else {
            return try body(nil)
        }
        var raw = mw_inspection_filter_t()
        mw_inspection_filter_init(&raw)
        if let depth = options.depth {
            raw.flags = raw.flags | UInt32(MW_INSPECT_DEPTH)
            raw.depth = depth
        }
        if let limit = options.limit {
            raw.flags = raw.flags | UInt32(MW_INSPECT_LIMIT)
            raw.limit = limit
        }
        raw.offset = options.offset
        var copies: [UnsafeMutablePointer<CChar>] = []
        defer {
            for copy in copies {
                free(UnsafeMutableRawPointer(copy))
            }
        }
        var pointers: [UnsafePointer<CChar>?] = []
        pointers.reserveCapacity(options.sections.count)
        for section in options.sections {
            try validateCString(section, label: "inspection section")
            guard let copy = section.withCString({ strdup($0) }) else {
                throw MathwrightError(
                    status: .invalidArgument,
                    message: "failed to allocate inspection section"
                )
            }
            copies.append(copy)
            pointers.append(UnsafePointer<CChar>(copy))
        }
        if pointers.isEmpty {
            return try body(&raw)
        }
        return try pointers.withUnsafeBufferPointer { buffer in
            raw.sections = buffer.baseAddress
            raw.section_count = buffer.count
            return try body(&raw)
        }
    }

    static func engineOptions(_ options: EngineOptions) -> mw_engine_options_t {
        var raw = mw_engine_options_t()
        mw_engine_options_init(&raw)
        if options.autoDefaultFonts {
            raw.flags = raw.flags | UInt32(MW_ENGINE_AUTO_DEFAULT_FONTS)
        } else {
            raw.flags = raw.flags & ~UInt32(MW_ENGINE_AUTO_DEFAULT_FONTS)
        }
        return raw
    }

    static func validateRenderOptions(_ options: RenderOptions) throws {
        guard options.pxPerEm.isFinite, options.pxPerEm > 0 else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "pxPerEm must be finite and positive, got \(options.pxPerEm)"
            )
        }
        if let viewport = options.viewport {
            guard viewport.x.isFinite, viewport.y.isFinite,
                  viewport.width.isFinite, viewport.height.isFinite,
                  viewport.width > 0, viewport.height > 0 else {
                throw MathwrightError(
                    status: .invalidArgument,
                    message: "viewport must be finite with positive size"
                )
            }
        }
    }

    static func renderOptions(_ options: RenderOptions) throws -> mw_render_options_t {
        try validateRenderOptions(options)
        var raw = mw_render_options_t()
        mw_render_options_init(&raw)
        raw.px_per_em = options.pxPerEm
        raw.rgba_color = options.rgbaColor
        let managed = UInt32(MW_RENDER_INCLUDE_TITLE | MW_RENDER_ROLE_IMG_ARIA | MW_RENDER_BACKGROUND | MW_RENDER_PREMULTIPLIED | MW_RENDER_VIEWPORT)
        raw.flags = raw.flags & ~managed
        if options.includeTitle {
            raw.flags = raw.flags | UInt32(MW_RENDER_INCLUDE_TITLE)
        }
        if options.roleImgAria {
            raw.flags = raw.flags | UInt32(MW_RENDER_ROLE_IMG_ARIA)
        }
        if options.premultiplied {
            raw.flags = raw.flags | UInt32(MW_RENDER_PREMULTIPLIED)
        }
        raw.color_mode = options.colorMode.rawValue
        if let background = options.backgroundRgba {
            raw.flags = raw.flags | UInt32(MW_RENDER_BACKGROUND)
            raw.background_rgba = background
        }
        raw.precision_digits = options.precisionDigits
        raw.width_px = options.widthPx ?? 0
        raw.height_px = options.heightPx ?? 0
        if let viewport = options.viewport {
            raw.flags = raw.flags | UInt32(MW_RENDER_VIEWPORT)
            raw.viewport_x = viewport.x
            raw.viewport_y = viewport.y
            raw.viewport_width = viewport.width
            raw.viewport_height = viewport.height
        }
        return raw
    }

    static func validateDrawOptions(_ options: DrawOptions) throws {
        guard options.pxPerEm.isFinite, options.pxPerEm > 0 else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "pxPerEm must be finite and positive, got \(options.pxPerEm)"
            )
        }
        if let viewport = options.viewport {
            guard viewport.x.isFinite, viewport.y.isFinite,
                  viewport.width.isFinite, viewport.height.isFinite,
                  viewport.width > 0, viewport.height > 0 else {
                throw MathwrightError(
                    status: .invalidArgument,
                    message: "viewport must be finite with positive size"
                )
            }
        }
    }

    static func drawOptions(_ options: DrawOptions) throws -> mw_draw_options_t {
        try validateDrawOptions(options)
        var raw = mw_draw_options_t()
        mw_draw_options_init(&raw)
        raw.px_per_em = options.pxPerEm
        raw.units = options.units.rawValue
        raw.paint_mode = options.paint.rawValue
        raw.rgba_color = options.rgbaColor
        let managed = UInt32(MW_DRAW_VIEWPORT | MW_DRAW_CULL)
        raw.flags = raw.flags & ~managed
        if options.cull {
            raw.flags = raw.flags | UInt32(MW_DRAW_CULL)
        }
        raw.precision_digits = options.precisionDigits
        if let viewport = options.viewport {
            raw.flags = raw.flags | UInt32(MW_DRAW_VIEWPORT)
            raw.viewport_x = viewport.x
            raw.viewport_y = viewport.y
            raw.viewport_width = viewport.width
            raw.viewport_height = viewport.height
        }
        return raw
    }

    static func renderSvg(scene: OpaquePointer, options: RenderOptions) throws -> String {
        var raw = try renderOptions(options)
        var buffer = mw_buffer_t()
        buffer.struct_size = MemoryLayout<mw_buffer_t>.size
        let status = mw_render_svg(scene, &raw, &buffer)
        if !isOK(status) {
            throw makeError(status: status)
        }
        return takeBufferString(&buffer)
    }

    static func renderRgba(scene: OpaquePointer, options: RenderOptions) throws -> RgbaImage {
        var raw = try renderOptions(options)
        var image = mw_image_t()
        image.struct_size = MemoryLayout<mw_image_t>.size
        let status = mw_render_rgba(scene, &raw, &image)
        if !isOK(status) {
            throw makeError(status: status)
        }
        guard let data = image.data else {
            throw MathwrightError(
                status: .internalError,
                message: "native RGBA render returned a null buffer"
            )
        }
        let bytes = copyAndFreeBytes(data, length: image.len)
        return try RgbaImage(
            width: Int(image.width),
            height: Int(image.height),
            rgba: bytes,
            premultiplied: image.premultiplied != 0
        )
    }

    static func layoutScene(
        handle: OpaquePointer,
        data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> OpaquePointer {
        try withRequestOptions(options) { requestPointer in
            try withInputBytes(data) { base, count in
                var scene: OpaquePointer?
                let status = mw_engine_layout_input(handle, requestPointer, base, count, &scene)
                if !isOK(status) {
                    throw makeError(status: status, format: options.format, input: data, source: source)
                }
                guard let scene else {
                    throw MathwrightError(
                        status: .internalError,
                        message: "native layout returned a null scene"
                    )
                }
                return scene
            }
        }
    }

    static func renderMathml(
        handle: OpaquePointer,
        data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> (markup: String, warningsJson: String) {
        try withRequestOptions(options) { requestPointer in
            try withInputBytes(data) { base, count in
                var markup = mw_buffer_t()
                markup.struct_size = MemoryLayout<mw_buffer_t>.size
                var warnings = mw_buffer_t()
                warnings.struct_size = MemoryLayout<mw_buffer_t>.size
                let status = mw_engine_render_mathml(
                    handle,
                    requestPointer,
                    base,
                    count,
                    &markup,
                    &warnings
                )
                if !isOK(status) {
                    throw makeError(status: status, format: options.format, input: data, source: source)
                }
                return (
                    markup: takeBufferString(&markup),
                    warningsJson: takeBufferString(&warnings)
                )
            }
        }
    }

    static func exportTextJson(
        handle: OpaquePointer,
        data: Data,
        target: String,
        options: RequestOptions,
        source: String?
    ) throws -> String {
        try validateCString(target, label: "target")
        return try withRequestOptions(options) { requestPointer in
            try target.withCString { targetPointer in
                try withInputBytes(data) { base, count in
                    try jsonString(format: options.format, input: data, source: source) { outPtr, outLen in
                        mw_engine_export_text_json(
                            handle,
                            requestPointer,
                            targetPointer,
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

    static func speechJson(
        handle: OpaquePointer,
        data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> String {
        try withRequestOptions(options) { requestPointer in
            try withInputBytes(data) { base, count in
                try jsonString(format: options.format, input: data, source: source) { outPtr, outLen in
                    mw_engine_speech_json(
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

    static func inlineFragmentsJson(
        handle: OpaquePointer,
        data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> String {
        try withRequestOptions(options) { requestPointer in
            try withInputBytes(data) { base, count in
                try jsonString(format: options.format, input: data, source: source) { outPtr, outLen in
                    mw_engine_inline_fragments_json(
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

    static func sourceRegionsJson(
        handle: OpaquePointer,
        data: Data,
        options: RequestOptions,
        source: String?
    ) throws -> String {
        try withRequestOptions(options) { requestPointer in
            try withInputBytes(data) { base, count in
                try jsonString(format: options.format, input: data, source: source) { outPtr, outLen in
                    mw_engine_source_regions_json(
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

    static func renderSceneCommands(scene: OpaquePointer, options: DrawOptions) throws -> DrawCommands {
        var raw = try drawOptions(options)
        return try decodeJSON(DrawCommands.self) { outPtr, outLen in
            mw_scene_to_commands(scene, &raw, outPtr, outLen)
        }
    }
}
