import Foundation

/// Error carrying a shared Mathwright status, structured fields and diagnostic message.
///
/// Source locations are available in two coordinate systems. ``span`` uses local units: UTF-16
/// code units when the input came from a Swift `String`, or UTF-8 bytes when the input came from
/// `Data`. ``byteSpan`` always mirrors the UTF-8 byte span reported by the C ABI.
public struct MathwrightError: Error, Equatable, Sendable, LocalizedError, CustomStringConvertible {
    /// Stable Mathwright error status.
    public let status: ErrorCode
    /// Specific machine-readable error code.
    public let code: String
    /// Human-readable diagnostic message.
    public let message: String
    /// Processing stage.
    public let stage: String
    /// Input format when it is known.
    public let format: String?
    /// Structured path when it is known.
    public let path: String?
    /// Local source span: UTF-16 code units for String input, bytes for Data input.
    public let span: SourceSpan?
    /// Wire source span in UTF-8 bytes as reported by the C ABI.
    public let byteSpan: SourceSpan?
    /// One-based source line, when known.
    public let line: Int?
    /// One-based source column, when known.
    public let column: Int?
    /// Serialized JSON details when they are known.
    public let detailsJson: String?
    /// Decoded structured details when they are available.
    public let details: JSONValue?

    /// Creates an error with the shared status and optional structured fields.
    public init(
        status: ErrorCode,
        code: String? = nil,
        message: String? = nil,
        stage: String? = nil,
        format: String? = nil,
        path: String? = nil,
        span: SourceSpan? = nil,
        byteSpan: SourceSpan? = nil,
        line: Int? = nil,
        column: Int? = nil,
        detailsJson: String? = nil,
        details: JSONValue? = nil
    ) {
        let resolvedMessage = message.flatMap { $0.isEmpty ? nil : $0 } ?? status.kind
        self.status = status
        self.code = code.flatMap { $0.isEmpty ? nil : $0 } ?? status.kind
        self.message = resolvedMessage
        self.stage = stage ?? "host"
        self.format = format
        self.path = path
        self.span = span
        self.byteSpan = byteSpan
        self.line = line
        self.column = column
        self.detailsJson = detailsJson
        self.details = details ?? Self.decodeDetails(detailsJson)
    }

    /// Stable coarse error kind derived from the status.
    public var kind: String { status.kind }

    /// Local start offset derived from ``span``.
    public var offset: Int? { span?.start }

    /// Localized description used by `LocalizedError`.
    public var errorDescription: String? { message }

    /// Textual representation used by string interpolation and logging.
    public var description: String { message }

    private static func decodeDetails(_ json: String?) -> JSONValue? {
        guard let json, !json.isEmpty, let data = json.data(using: .utf8) else {
            return nil
        }
        return try? JSONDecoder().decode(JSONValue.self, from: data)
    }
}
