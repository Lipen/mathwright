import CMathwrightFFI

/// Stable numeric status codes shared with the Mathwright C ABI.
public enum ErrorCode: Int32, Equatable, Sendable, CaseIterable {
    /// Success. Never thrown as an error.
    case ok = 0
    /// Invalid pointer, empty input or malformed option.
    case invalidArgument = 1
    /// TeX syntax error.
    case parse = 2
    /// Unsupported TeX command, environment or input frontend.
    case unsupported = 3
    /// Missing math glyph in the registered font.
    case missingGlyph = 4
    /// Font registration or table error.
    case font = 5
    /// Resource limit exceeded.
    case resourceLimit = 6
    /// Scene serialization or validation error.
    case scene = 7
    /// Rendering error.
    case render = 8
    /// Internal error or caught panic.
    case internalError = 9
    /// Math IR validation or conversion error.
    case ir = 10
    /// Input frontend format or schema error.
    case frontend = 11
    /// Background operation cancelled by the host.
    case cancelled = 12
    /// Host filesystem or environment error.
    case io = 13

    /// Numeric C ABI status code.
    public var code: Int32 { rawValue }

    /// Stable machine-readable error kind.
    public var kind: String {
        switch self {
        case .ok: return "ok"
        case .invalidArgument: return "invalid_argument"
        case .parse: return "parse"
        case .unsupported: return "unsupported"
        case .missingGlyph: return "missing_glyph"
        case .font: return "font"
        case .resourceLimit: return "resource_limit"
        case .scene: return "scene"
        case .render: return "render"
        case .internalError: return "internal"
        case .ir: return "ir"
        case .frontend: return "frontend"
        case .cancelled: return "cancelled"
        case .io: return "io"
        }
    }

    /// Maps a numeric C ABI status code, falling back to ``internalError``.
    public init(statusCode: Int32) {
        self = ErrorCode(rawValue: statusCode) ?? .internalError
    }

    /// Maps a C ABI status value.
    init(status: mw_status) {
        self.init(statusCode: Int32(truncatingIfNeeded: status.rawValue))
    }
}
