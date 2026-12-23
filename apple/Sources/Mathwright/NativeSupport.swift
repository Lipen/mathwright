import CMathwrightFFI
import Darwin
import Foundation

enum NativeSupport {
    static func isOK(_ status: mw_status) -> Bool {
        Int32(truncatingIfNeeded: status.rawValue) == 0
    }

    static func lastErrorMessage() -> String {
        guard let pointer = mw_last_error() else { return "" }
        return String(cString: pointer)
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
                message: lastErrorMessage(),
                format: format
            )
        }
        func copy(_ pointer: UnsafePointer<CChar>?) -> String? {
            guard let pointer else { return nil }
            return String(cString: pointer)
        }
        let code = ErrorCode(status: info.pointee.status)
        let message = copy(info.pointee.message) ?? lastErrorMessage()
        let offset: Int? = info.pointee.span_start >= 0 ? Int(info.pointee.span_start) : nil
        return MathwrightError(
            code: code,
            message: message,
            offset: offset,
            stage: copy(info.pointee.stage),
            format: copy(info.pointee.format) ?? format,
            kind: copy(info.pointee.kind),
            diagnosticCode: copy(info.pointee.code),
            path: copy(info.pointee.path),
            detailsJson: copy(info.pointee.details_json)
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
    }

    static func renderOptions(_ options: RenderOptions) throws -> mw_render_options_t {
        try validateRenderOptions(options)
        var raw = mw_render_options_t()
        raw.struct_size = MemoryLayout<mw_render_options_t>.size
        raw.px_per_em = options.pxPerEm
        raw.rgba_color = options.rgbaColor
        return raw
    }
}
