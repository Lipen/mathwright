import Foundation

/// Error carrying a shared Mathwright numeric code and native diagnostic message.
public struct MathwrightError: Error, Equatable, Sendable, LocalizedError, CustomStringConvertible {
    /// Stable Mathwright error code.
    public let code: ErrorCode
    /// Stable machine-readable error kind.
    public let kind: String
    /// Processing stage when it can be derived.
    public let stage: String?
    /// Input format when it is known.
    public let format: String?
    /// Byte offset into the input when the native layer supplied one.
    public let offset: Int?
    /// Human-readable diagnostic message.
    public let message: String

    /// Creates an error with the shared code and optional structured fields.
    public init(
        code: ErrorCode,
        message: String? = nil,
        offset: Int? = nil,
        stage: String? = nil,
        format: String? = nil,
        kind: String? = nil
    ) {
        let resolvedMessage = message.flatMap { $0.isEmpty ? nil : $0 } ?? code.kind
        self.code = code
        self.kind = kind ?? code.kind
        self.stage = stage ?? code.stage
        self.format = format
        self.offset = offset
        self.message = resolvedMessage
    }

    /// Localized description used by `LocalizedError`.
    public var errorDescription: String? { message }

    /// Textual representation used by string interpolation and logging.
    public var description: String { message }

    /// Builds an error from a C ABI status and the current thread-local message.
    static func from(code: ErrorCode, message: String, format: String? = nil, input: Data? = nil) -> MathwrightError {
        let text = message.isEmpty ? code.kind : message
        return MathwrightError(
            code: code,
            message: text,
            offset: extractOffset(from: text, input: input),
            stage: code.stage,
            format: format,
            kind: code.kind
        )
    }

    private static func extractOffset(from message: String, input: Data?) -> Int? {
        if let range = message.range(of: #"(?i)(?:byte|offset)\s+(\d+)"#, options: .regularExpression) {
            let digits = String(message[range].filter { $0.isNumber })
            if let value = Int(digits) {
                return value
            }
        }
        if let range = message.range(of: #"parse error at (\d+):(\d+):"#, options: .regularExpression) {
            let fragment = String(message[range])
            let numbers = fragment.split(whereSeparator: { !$0.isNumber }).compactMap { Int(String($0)) }
            if numbers.count >= 2, let input, let value = byteOffset(input: input, line: numbers[0], column: numbers[1]) {
                return value
            }
        }
        return nil
    }

    private static func byteOffset(input: Data, line: Int, column: Int) -> Int? {
        guard line >= 1, column >= 1 else { return nil }
        let bytes = [UInt8](input)
        var index = 0
        var currentLine = 1
        while currentLine < line {
            guard index < bytes.count else { return nil }
            if bytes[index] == 0x0A {
                currentLine += 1
            }
            index += 1
        }
        var currentColumn = 1
        while currentColumn < column {
            guard index < bytes.count else { return nil }
            let byte = bytes[index]
            if byte < 0x80 {
                index += 1
            } else if byte & 0xE0 == 0xC0 {
                index += 2
            } else if byte & 0xF0 == 0xE0 {
                index += 3
            } else if byte & 0xF8 == 0xF0 {
                index += 4
            } else {
                index += 1
            }
            currentColumn += 1
        }
        return min(index, bytes.count)
    }
}
