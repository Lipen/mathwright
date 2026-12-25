import Foundation

/// Error carrying a shared Mathwright numeric code and native diagnostic message.
///
/// Source locations are available in two coordinate systems. ``span`` and ``offset`` use local
/// units: UTF-16 code units when the input came from a Swift `String`, or UTF-8 bytes when the
/// input came from `Data`. ``byteSpan`` always mirrors the UTF-8 byte span reported by the C ABI.
public struct MathwrightError: Error, Equatable, Sendable, LocalizedError, CustomStringConvertible {
    /// Stable Mathwright error code.
    public let code: ErrorCode
    /// Stable machine-readable error kind.
    public let kind: String
    /// Specific machine-readable diagnostic code.
    public let diagnosticCode: String
    /// Processing stage.
    public let stage: String
    /// Input format when it is known.
    public let format: String?
    /// Local start offset derived from ``span``.
    public let offset: Int?
    /// Local source span: UTF-16 code units for String input, bytes for Data input.
    public let span: SourceSpan?
    /// Wire source span in UTF-8 bytes as reported by the C ABI.
    public let byteSpan: SourceSpan?
    /// Structured path when it is known.
    public let path: String?
    /// Serialized JSON details when they are known.
    public let detailsJson: String?
    /// One-based source line, when known.
    public let line: Int?
    /// One-based source column, when known.
    public let column: Int?
    /// Unsupported command, when known.
    public let command: String?
    /// Resource limit name, when known.
    public let limitName: String?
    /// Configured resource limit, when known.
    public let limit: UInt64?
    /// Observed value for a resource limit, when known.
    public let actual: UInt64?
    /// Missing glyph font id, when known.
    public let glyphFont: UInt64?
    /// Missing glyph code point, when known.
    public let glyphCodePoint: Int64?
    /// Missing glyph id, when known.
    public let glyphId: UInt64?
    /// Missing glyph name, when known.
    public let glyphName: String?
    /// Missing glyph context, when known.
    public let context: String?
    /// Human-readable diagnostic message.
    public let message: String

    /// Creates an error with the shared code and optional structured fields.
    public init(
        code: ErrorCode,
        message: String? = nil,
        offset: Int? = nil,
        stage: String? = nil,
        format: String? = nil,
        kind: String? = nil,
        diagnosticCode: String? = nil,
        path: String? = nil,
        detailsJson: String? = nil,
        line: Int? = nil,
        column: Int? = nil,
        command: String? = nil,
        limitName: String? = nil,
        limit: UInt64? = nil,
        actual: UInt64? = nil,
        glyphFont: UInt64? = nil,
        glyphCodePoint: Int64? = nil,
        glyphId: UInt64? = nil,
        glyphName: String? = nil,
        context: String? = nil,
        span: SourceSpan? = nil,
        byteSpan: SourceSpan? = nil
    ) {
        let resolvedMessage = message.flatMap { $0.isEmpty ? nil : $0 } ?? code.kind
        self.code = code
        self.kind = kind ?? code.kind
        self.diagnosticCode = diagnosticCode ?? self.kind
        self.stage = stage ?? "host"
        self.format = format
        self.span = span
        self.byteSpan = byteSpan
        self.offset = offset ?? span?.start ?? byteSpan?.start
        self.path = path
        self.detailsJson = detailsJson
        self.line = line
        self.column = column
        self.command = command
        self.limitName = limitName
        self.limit = limit
        self.actual = actual
        self.glyphFont = glyphFont
        self.glyphCodePoint = glyphCodePoint
        self.glyphId = glyphId
        self.glyphName = glyphName
        self.context = context
        self.message = resolvedMessage
    }

    /// Localized description used by `LocalizedError`.
    public var errorDescription: String? { message }

    /// Textual representation used by string interpolation and logging.
    public var description: String { message }
}
