import Foundation

/// Error carrying a shared Mathwright numeric code and native diagnostic message.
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
    /// Byte offset into the input when the native layer supplied one.
    public let offset: Int?
    /// Structured path when it is known.
    public let path: String?
    /// Serialized JSON details when they are known.
    public let detailsJson: String?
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
        detailsJson: String? = nil
    ) {
        let resolvedMessage = message.flatMap { $0.isEmpty ? nil : $0 } ?? code.kind
        self.code = code
        self.kind = kind ?? code.kind
        self.diagnosticCode = diagnosticCode ?? self.kind
        self.stage = stage ?? "host"
        self.format = format
        self.offset = offset
        self.path = path
        self.detailsJson = detailsJson
        self.message = resolvedMessage
    }

    /// Localized description used by `LocalizedError`.
    public var errorDescription: String? { message }

    /// Textual representation used by string interpolation and logging.
    public var description: String { message }
}
