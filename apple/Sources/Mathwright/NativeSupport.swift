import CMathwrightFFI
import Darwin
import Foundation

enum NativeSupport {
    static func isOK(_ status: mw_status) -> Bool {
        Int32(truncatingIfNeeded: status.rawValue) == 0
    }

    static func makeError(
        status: mw_status,
        format: String? = nil,
        input: Data? = nil
    ) -> MathwrightError {
        _ = input
        let fallbackCode = ErrorCode(status: status)
        guard let info = mw_last_error_info() else {
            return MathwrightError(
                code: fallbackCode,
                message: "Mathwright operation failed",
                format: format
            )
        }
        func copy(_ pointer: UnsafePointer<CChar>?) -> String? {
            guard let pointer else { return nil }
            return String(cString: pointer)
        }
        let code = ErrorCode(status: info.pointee.status)
        let message = copy(info.pointee.message) ?? "Mathwright operation failed"
        let offset: Int? = info.pointee.span_start >= 0 ? Int(info.pointee.span_start) : nil
        let line: Int? = info.pointee.line > 0 ? Int(info.pointee.line) : nil
        let column: Int? = info.pointee.column > 0 ? Int(info.pointee.column) : nil
        let limit: UInt64? = info.pointee.limit_name != nil ? info.pointee.limit : nil
        let actual: UInt64? = info.pointee.limit_name != nil ? info.pointee.actual : nil
        let glyphFont: UInt64? = info.pointee.glyph_font == UInt64.max ? nil : info.pointee.glyph_font
        let glyphCodePoint: Int64? = info.pointee.glyph_code_point < 0 ? nil : info.pointee.glyph_code_point
        let glyphId: UInt64? = info.pointee.glyph_id == UInt64.max ? nil : info.pointee.glyph_id
        return MathwrightError(
            code: code,
            message: message,
            offset: offset,
            stage: copy(info.pointee.stage),
            format: copy(info.pointee.format) ?? format,
            kind: copy(info.pointee.kind),
            diagnosticCode: copy(info.pointee.code),
            path: copy(info.pointee.path),
            detailsJson: copy(info.pointee.details_json),
            line: line,
            column: column,
            command: copy(info.pointee.command),
            limitName: copy(info.pointee.limit_name),
            limit: limit,
            actual: actual,
            glyphFont: glyphFont,
            glyphCodePoint: glyphCodePoint,
            glyphId: glyphId,
            glyphName: copy(info.pointee.glyph_name),
            context: copy(info.pointee.context)
        )
    }

    static func copyAndFreeBytes(_ pointer: UnsafeMutablePointer<UInt8>, length: Int) -> Data {
        let data = Data(bytes: pointer, count: length)
        mw_buf_free(pointer, length)
        return data
    }

    static func copyAndFreeString(_ pointer: UnsafeMutablePointer<CChar>) -> String {
        let text = String(cString: pointer)
        let length = strlen(pointer) + 1
        mw_buf_free(UnsafeMutableRawPointer(pointer).assumingMemoryBound(to: UInt8.self), length)
        return text
    }

    static func validateCString(_ string: String, label: String = "string") throws {
        if string.utf8.contains(0) {
            throw MathwrightError(
                code: .invalidArgument,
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

    static func withOptionalCString<T>(
        _ string: String?,
        label: String = "string",
        _ body: (UnsafePointer<CChar>?) throws -> T
    ) throws -> T {
        if let string {
            try validateCString(string, label: label)
            return try string.withCString { try body($0) }
        }
        return try body(nil)
    }

    static func withInputBytes<T>(
        _ data: Data,
        _ body: (UnsafePointer<UInt8>, Int) throws -> T
    ) throws -> T {
        try data.withUnsafeBytes { raw in
            guard let base = raw.bindMemory(to: UInt8.self).baseAddress else {
                throw MathwrightError(code: .invalidArgument, message: "input is empty")
            }
            return try body(base, raw.count)
        }
    }

    static func validateInput(_ data: Data) throws {
        if data.isEmpty {
            throw MathwrightError(code: .invalidArgument, message: "input is empty")
        }
    }

    static func jsonString(
        format: String? = nil,
        input: Data? = nil,
        _ call: (
            UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>,
            UnsafeMutablePointer<Int>
        ) -> mw_status
    ) throws -> String {
        var pointer: UnsafeMutablePointer<UInt8>?
        var length = 0
        let status = call(&pointer, &length)
        if !NativeSupport.isOK(status) {
            throw makeError(status: status, format: format, input: input)
        }
        guard let pointer else {
            throw MathwrightError(
                code: .internalError,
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
        _ call: (
            UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>,
            UnsafeMutablePointer<Int>
        ) -> mw_status
    ) throws -> T {
        let text = try jsonString(format: format, input: input, call)
        guard let data = text.data(using: .utf8) else {
            throw MathwrightError(
                code: .internalError,
                message: "native JSON response is not valid UTF-8",
                format: format
            )
        }
        do {
            return try JSONDecoder().decode(type, from: data)
        } catch {
            throw MathwrightError(
                code: .internalError,
                message: "failed to decode native JSON: \(error)",
                format: format
            )
        }
    }

    static func layoutOptions(_ options: LayoutOptions) -> mw_layout_options_t {
        var raw = mw_layout_options_t()
        raw.struct_size = MemoryLayout<mw_layout_options_t>.size
        raw.flags = options.display ? UInt32(MW_LAYOUT_DISPLAY) : 0
        return raw
    }

    static func validateRenderOptions(_ options: RenderOptions) throws {
        guard options.pxPerEm.isFinite, options.pxPerEm > 0 else {
            throw MathwrightError(
                code: .invalidArgument,
                message: "pxPerEm must be finite and positive, got \(options.pxPerEm)"
            )
        }
        if let viewport = options.viewport {
            guard viewport.x.isFinite, viewport.y.isFinite,
                  viewport.width.isFinite, viewport.height.isFinite,
                  viewport.width > 0, viewport.height > 0 else {
                throw MathwrightError(
                    code: .invalidArgument,
                    message: "viewport must be finite with positive size"
                )
            }
        }
    }

    static func renderOptions(_ options: RenderOptions) throws -> mw_render_options_t {
        try validateRenderOptions(options)
        var raw = mw_render_options_t()
        raw.struct_size = MemoryLayout<mw_render_options_t>.size
        raw.px_per_em = options.pxPerEm
        raw.rgba_color = options.rgbaColor
        if let viewport = options.viewport {
            raw.flags = UInt32(MW_RENDER_VIEWPORT)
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
        guard let data = buffer.data else { return "" }
        let bytes = copyAndFreeBytes(data, length: buffer.len)
        return String(decoding: bytes, as: UTF8.self)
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
            throw MathwrightError(code: .internalError, message: "native RGBA render returned a null buffer")
        }
        let bytes = copyAndFreeBytes(data, length: image.len)
        return try RgbaImage(width: Int(image.width), height: Int(image.height), rgba: bytes)
    }

    static func renderMathml(
        handle: OpaquePointer,
        data: Data,
        format: String?,
        options: LayoutOptions
    ) throws -> String {
        var raw = layoutOptions(options)
        var buffer = mw_buffer_t()
        buffer.struct_size = MemoryLayout<mw_buffer_t>.size
        let status = try withOptionalCString(format) { formatPointer in
            try withInputBytes(data) { base, count in
                mw_engine_render_mathml(handle, formatPointer, base, count, &raw, &buffer)
            }
        }
        if !isOK(status) {
            throw makeError(status: status, format: format, input: data)
        }
        guard let pointer = buffer.data else { return "" }
        return String(decoding: copyAndFreeBytes(pointer, length: buffer.len), as: UTF8.self)
    }

    static func takeWarningsJson(handle: OpaquePointer) throws -> String {
        var buffer = mw_buffer_t()
        buffer.struct_size = MemoryLayout<mw_buffer_t>.size
        let status = mw_engine_take_warnings_json(handle, &buffer)
        if !isOK(status) {
            throw makeError(status: status)
        }
        guard let pointer = buffer.data else { return "[]" }
        return String(decoding: copyAndFreeBytes(pointer, length: buffer.len), as: UTF8.self)
    }
}
