import Foundation

/// JSON value decoded from schema-driven Mathwright payloads.
public enum JSONValue: Decodable, Equatable, Sendable {
    /// JSON null.
    case null
    /// JSON boolean.
    case bool(Bool)
    /// JSON number.
    case number(Double)
    /// JSON string.
    case string(String)
    /// JSON array.
    case array([JSONValue])
    /// JSON object.
    case object([String: JSONValue])

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            self = .null
            return
        }
        if let value = try? container.decode(Bool.self) {
            self = .bool(value)
            return
        }
        if let value = try? container.decode(Double.self) {
            self = .number(value)
            return
        }
        if let value = try? container.decode(String.self) {
            self = .string(value)
            return
        }
        if let value = try? container.decode([JSONValue].self) {
            self = .array(value)
            return
        }
        if let value = try? container.decode([String: JSONValue].self) {
            self = .object(value)
            return
        }
        throw DecodingError.dataCorruptedError(
            in: container,
            debugDescription: "unsupported JSON value"
        )
    }
}

/// Inclusive-exclusive byte span in the original input.
public struct SourceSpan: Decodable, Equatable, Sendable {
    /// Inclusive start byte offset.
    public let start: Int
    /// Exclusive end byte offset.
    public let end: Int

    /// Creates a source span.
    public init(start: Int, end: Int) {
        self.start = start
        self.end = end
    }
}

/// Structured diagnostic emitted by parsing, IR, font, layout or rendering.
public struct Diagnostic: Decodable, Equatable, Sendable {
    /// Stable diagnostic code.
    public let code: String
    /// Processing stage.
    public let stage: String
    /// Severity name: `warning`, `info` or `error`.
    public let severity: String
    /// Human-readable message.
    public let message: String
    /// Source span when available.
    public let span: SourceSpan?
    /// Input format identifier when known.
    public let inputFormat: String?
    /// Optional structured details.
    public let details: JSONValue?

    private enum CodingKeys: String, CodingKey {
        case code
        case stage
        case severity
        case message
        case span
        case inputFormat = "input_format"
        case details
    }
}

/// Explicit frontend loss warning.
public struct Loss: Decodable, Equatable, Sendable {
    /// Loss classification.
    public let kind: String
    /// Stable diagnostic code.
    public let code: String
    /// Human-readable explanation.
    public let message: String
    /// Source span when available.
    public let span: SourceSpan?
    /// Structured input path when available.
    public let path: String?
}

/// Source-map entry linking one IR node to an input span.
public struct SourceMapEntry: Decodable, Equatable, Sendable {
    /// IR node identifier.
    public let nodeID: Int
    /// Input source span.
    public let span: SourceSpan
    /// Input format identifier when known.
    public let inputFormat: String?

    private enum CodingKeys: String, CodingKey {
        case nodeID = "node_id"
        case span
        case inputFormat = "input_format"
    }
}

/// Canonical Math IR document returned by parsing and inspection.
public struct MathIrDocument: Decodable, Equatable, Sendable {
    /// Schema version identifier.
    public let schemaVersion: String
    /// Root expression node.
    public let expression: JSONValue
    /// Source-map entries.
    public let sourceMap: [SourceMapEntry]
    /// Non-fatal diagnostics.
    public let diagnostics: [Diagnostic]
    /// Neutral document metadata.
    public let metadata: JSONValue
    /// Document-level extensions.
    public let extensions: JSONValue

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case expression
        case sourceMap = "source_map"
        case diagnostics
        case metadata
        case extensions
    }
}

/// Result of format-neutral parsing.
public struct ParseResult: Decodable, Equatable, Sendable {
    /// Selected input format.
    public let format: String
    /// Canonical Math IR document.
    public let document: MathIrDocument
    /// Structured diagnostics.
    public let diagnostics: [Diagnostic]
    /// Source-map entries.
    public let sourceMap: [SourceMapEntry]
    /// Explicit frontend loss warnings.
    public let losses: [Loss]

    private enum CodingKeys: String, CodingKey {
        case format
        case document
        case diagnostics
        case sourceMap = "source_map"
        case losses
    }
}

/// Font and layout inspection result.
public struct Inspection: Decodable, Equatable, Sendable {
    /// Canonical Math IR document.
    public let document: MathIrDocument
    /// Public virtual model.
    public let model: JSONValue
    /// Font metrics report.
    public let fontMetrics: JSONValue
    /// Diagnostics produced by all stages.
    public let diagnostics: [Diagnostic]
    /// Explicit frontend losses.
    public let losses: [Loss]

    private enum CodingKeys: String, CodingKey {
        case document
        case model
        case fontMetrics = "font_metrics"
        case diagnostics
        case losses
    }
}

/// Ink bounding box in em units.
public struct InkBounds: Decodable, Equatable, Sendable {
    /// Left ink extent.
    public let left: Double
    /// Right ink extent.
    public let right: Double
    /// Bottom ink extent.
    public let bottom: Double
    /// Top ink extent.
    public let top: Double
}

/// Inline layout measurements in em units.
public struct Measurements: Decodable, Equatable, Sendable {
    /// Unit name, `em`.
    public let units: String
    /// Advance width.
    public let width: Double
    /// Height above the baseline.
    public let ascent: Double
    /// Depth below the baseline.
    public let descent: Double
    /// Total height.
    public let height: Double
    /// Baseline offset.
    public let baseline: Double
    /// Optional ink bounds.
    public let inkBounds: InkBounds?
    /// Layout algorithm version.
    public let layoutVersion: UInt32
    /// Deterministic layout and font fingerprint.
    public let layoutFingerprint: String

    private enum CodingKeys: String, CodingKey {
        case units
        case width
        case ascent
        case descent
        case height
        case baseline
        case inkBounds = "ink_bounds"
        case layoutVersion = "layout_version"
        case layoutFingerprint = "layout_fingerprint"
    }
}

/// Structured validation result.
public struct ValidationReport: Decodable, Equatable, Sendable {
    /// Whether input parsed into a valid Math IR document.
    public let valid: Bool
    /// Detected input format.
    public let format: String?
    /// Diagnostics and loss warnings.
    public let diagnostics: [Diagnostic]
}

/// One draw command for CoreGraphics, Canvas or Path2D hosts.
public struct DrawCommand: Decodable, Equatable, Sendable {
    /// SVG-compatible path data.
    public let d: String
    /// Fill color as a CSS hex string.
    public let fill: String?
    /// Stroke color as a CSS hex string.
    public let stroke: String?
    /// Stroke width in pixels.
    public let strokeWidth: Double?
}

/// Canvas draw commands in pixels.
public struct DrawCommands: Decodable, Equatable, Sendable {
    /// Canvas width in pixels.
    public let width: Double
    /// Canvas height in pixels.
    public let height: Double
    /// Commands in paint order.
    public let items: [DrawCommand]
}

/// Public schema versions reported by capabilities.
public struct SchemaVersions: Decodable, Equatable, Sendable {
    /// Canonical Math IR schema.
    public let mathIR: String
    /// Public virtual model schema.
    public let model: String
    /// Font metrics schema.
    public let fontMetrics: String
    /// TeX frontend identifier.
    public let tex: String
    /// AST JSON frontend identifier.
    public let astJSON: String
    /// MathML frontend identifier.
    public let mathml: String
    /// UnicodeMath frontend identifier.
    public let unicodeMath: String
    /// Typst math frontend identifier.
    public let typstMath: String
    /// OMML frontend identifier.
    public let omml: String
    /// Internal Scene format version.
    public let sceneInternal: UInt32
    /// Layout algorithm version.
    public let layout: UInt32
    /// Diagnostic schema identifier.
    public let diagnostic: String
    /// Measurements schema identifier.
    public let measurements: String

    private enum CodingKeys: String, CodingKey {
        case mathIR = "math_ir"
        case model
        case fontMetrics = "font_metrics"
        case tex
        case astJSON = "ast_json"
        case mathml
        case unicodeMath = "unicode_math"
        case typstMath = "typst_math"
        case omml
        case sceneInternal = "scene_internal"
        case layout
        case diagnostic
        case measurements
    }
}

/// Static capability declaration of one input frontend.
public struct InputCapability: Decodable, Equatable, Sendable {
    /// Stable format identifier.
    public let format: String
    /// Accepted versions.
    public let versions: [String]
    /// Supported constructs.
    public let supported: [String]
    /// Known unsupported constructs.
    public let unsupported: [String]
    /// Unknown attribute policy.
    public let unknownAttributePolicy: String
    /// Loss code vocabulary.
    public let lossCodes: [String]

    private enum CodingKeys: String, CodingKey {
        case format
        case versions
        case supported
        case unsupported
        case unknownAttributePolicy = "unknown_attribute_policy"
        case lossCodes = "loss_codes"
    }
}

/// Explicit platform deviation from the shared capability contract.
public struct CapabilityDeviation: Decodable, Equatable, Sendable {
    /// Platform or host identifier.
    public let platform: String
    /// Affected capability.
    public let capability: String
    /// Reason for the deviation.
    public let reason: String
    /// Observable impact on results or API.
    public let impact: String
}

/// Threading model reported by a host.
public struct ThreadModel: Decodable, Equatable, Sendable {
    /// Whether independent engines may run in parallel.
    public let parallelCalls: Bool
    /// Whether the host serializes access to one engine.
    public let serializedAccess: Bool
    /// Short human-readable note.
    public let notes: String

    private enum CodingKeys: String, CodingKey {
        case parallelCalls = "parallel_calls"
        case serializedAccess = "serialized_access"
        case notes
    }
}

/// Machine-readable `capabilities/1` document.
public struct Capabilities: Decodable, Equatable, Sendable {
    /// Capabilities schema version.
    public let schemaVersion: String
    /// Host identifier.
    public let host: String
    /// Engine crate version.
    public let engineVersion: String
    /// Public schema versions.
    public let schemas: SchemaVersions
    /// Supported input frontends.
    public let inputs: [InputCapability]
    /// Supported output formats.
    public let outputs: [String]
    /// Supported operations.
    public let operations: [String]
    /// Compiled host features.
    public let features: [String]
    /// Active resource limits.
    public let limits: Limits
    /// Host threading model.
    public let threadModel: ThreadModel
    /// Whether output is deterministic.
    public let deterministic: Bool
    /// Explicit platform deviations.
    public let deviations: [CapabilityDeviation]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case host
        case engineVersion = "engine_version"
        case schemas
        case inputs
        case outputs
        case operations
        case features
        case limits
        case threadModel = "thread_model"
        case deterministic
        case deviations
    }
}
