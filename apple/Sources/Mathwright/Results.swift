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

/// Half-open source span.
///
/// Wire payloads, diagnostics and selection APIs use UTF-8 byte offsets. ``MathwrightError`` uses
/// UTF-16 code units for `span` when the input came from a Swift `String` and always keeps the
/// wire coordinates in `byteSpan`.
public struct SourceSpan: Decodable, Equatable, Sendable {
    /// Inclusive start offset.
    public let start: Int
    /// Exclusive end offset.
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
    /// Source span in UTF-8 bytes when available.
    public let span: SourceSpan?
    /// One-based source line when available.
    public let line: Int?
    /// One-based source column in Unicode scalars when available.
    public let column: Int?
    /// Input format identifier when known.
    public let inputFormat: String?
    /// Optional structured details.
    public let details: JSONValue?
    /// Unsupported command name when the diagnostic is about a command.
    public let command: String?
    /// Resource limit name when the diagnostic describes a limit.
    public let limitName: String?
    /// Configured limit when the diagnostic describes a limit.
    public let limit: UInt64?
    /// Observed value when the diagnostic describes a limit.
    public let actual: UInt64?
    /// Font identifier when the diagnostic describes a missing glyph.
    public let glyphFont: UInt32?
    /// Unicode code point when the diagnostic describes a missing glyph.
    public let glyphCodePoint: UInt32?
    /// Glyph identifier when the diagnostic describes a missing glyph.
    public let glyphId: UInt32?
    /// Named glyph or resource when the diagnostic describes a missing glyph.
    public let glyphName: String?
    /// Layout or font context when available.
    public let context: String?

    private enum CodingKeys: String, CodingKey {
        case code
        case stage
        case severity
        case message
        case span
        case line
        case column
        case inputFormat = "input_format"
        case details
        case command
        case limitName = "limit_name"
        case limit
        case actual
        case glyphFont = "glyph_font"
        case glyphCodePoint = "glyph_code_point"
        case glyphId = "glyph_id"
        case glyphName = "glyph_name"
        case context
    }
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
    /// Response schema version.
    public let schemaVersion: String
    /// Selected input format.
    public let format: String
    /// Canonical Math IR document.
    public let document: MathIrDocument
    /// Structured diagnostics, including loss warnings as warning diagnostics.
    public let diagnostics: [Diagnostic]
    /// Source-map entries.
    public let sourceMap: [SourceMapEntry]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case format
        case document
        case diagnostics
        case sourceMap = "source_map"
    }
}

/// Font and layout inspection result.
public struct Inspection: Decodable, Equatable, Sendable {
    /// Inspection schema version.
    public let schemaVersion: String
    /// Canonical Math IR document.
    public let document: MathIrDocument
    /// Public virtual model.
    public let model: JSONValue
    /// Font metrics report.
    public let fontMetrics: JSONValue
    /// Diagnostics produced by all stages.
    public let diagnostics: [Diagnostic]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case document
        case model
        case fontMetrics = "font_metrics"
        case diagnostics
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
    /// Measurements schema version.
    public let schemaVersion: String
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
    /// Baseline offset from the top of the box; equals `ascent`.
    public let baseline: Double
    /// Optional ink bounds.
    public let inkBounds: InkBounds?
    /// Deterministic layout and font fingerprint.
    public let layoutFingerprint: String

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case units
        case width
        case ascent
        case descent
        case height
        case baseline
        case inkBounds = "ink_bounds"
        case layoutFingerprint = "layout_fingerprint"
    }
}

/// Structured validation result.
public struct ValidationReport: Decodable, Equatable, Sendable {
    /// Validation report schema version.
    public let schemaVersion: String
    /// Whether input parsed into a valid Math IR document.
    public let valid: Bool
    /// Detected input format.
    public let format: String?
    /// Diagnostics and loss warnings.
    public let diagnostics: [Diagnostic]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case valid
        case format
        case diagnostics
    }
}

/// One draw command for CoreGraphics, Canvas or Path2D hosts.
public struct DrawCommand: Decodable, Equatable, Sendable {
    /// SVG-compatible path data.
    public let d: String
    /// Fill color as a CSS hex string or `currentColor`.
    public let fill: String?
    /// Stroke color as a CSS hex string or `currentColor`.
    public let stroke: String?
    /// Stroke width in output units.
    public let strokeWidth: Double?

    private enum CodingKeys: String, CodingKey {
        case d
        case fill
        case stroke
        case strokeWidth = "stroke_width"
    }
}

/// Draw commands in pixels or root em units.
public struct DrawCommands: Decodable, Equatable, Sendable {
    /// Draw commands schema version.
    public let schemaVersion: String
    /// Coordinate unit: `px` or `em`.
    public let units: String
    /// Paint mode: `resolved` or `theme`.
    public let paint: String
    /// Pixel scale, present in `px` mode.
    public let pxPerEm: Double?
    /// Canvas width in output units.
    public let width: Double
    /// Canvas height in output units.
    public let height: Double
    /// Baseline offset from the canvas top in output units.
    public let ascent: Double
    /// Canvas bottom minus baseline in output units.
    public let descent: Double
    /// Commands in paint order.
    public let items: [DrawCommand]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case units
        case paint
        case pxPerEm = "px_per_em"
        case width
        case height
        case ascent
        case descent
        case items
    }
}

/// Role of a registered font.
public enum FontRole: String, Decodable, Equatable, Sendable {
    /// OpenType math font with a `MATH` table.
    case math
    /// Text font used by `\text{}` shaping.
    case text
}

/// One compact entry in the `fonts/1` report.
public struct FontDescription: Decodable, Equatable, Sendable {
    /// Registered font identifier.
    public let id: UInt32
    /// Registered font name.
    public let name: String
    /// Font role.
    public let role: FontRole
    /// Deterministic lowercase hex fingerprint.
    public let fingerprint: String
    /// Units per em.
    public let unitsPerEm: UInt64
    /// Number of glyphs in the font.
    public let glyphCount: UInt32
    /// Whether the font contains an OpenType `MATH` table.
    public let hasMathTable: Bool
    /// Number of Unicode code points in the font cmap.
    public let codePointCount: UInt64
    /// Whether this text font participates in the effective fallback chain.
    public let inTextFallbackChain: Bool
    /// Zero-based position in the effective text chain when participating.
    public let fallbackPosition: UInt32?

    private enum CodingKeys: String, CodingKey {
        case id
        case name
        case role
        case fingerprint
        case unitsPerEm = "units_per_em"
        case glyphCount = "glyph_count"
        case hasMathTable = "has_math_table"
        case codePointCount = "code_point_count"
        case inTextFallbackChain = "in_text_fallback_chain"
        case fallbackPosition = "fallback_position"
    }
}

/// Compact `fonts/1` font introspection report.
public struct FontsReport: Decodable, Equatable, Sendable {
    /// Report schema version.
    public let schemaVersion: String
    /// Default math font identifier.
    public let defaultMathFontID: UInt32?
    /// Default text font identifier.
    public let defaultTextFontID: UInt32?
    /// Explicit text fallback font identifiers in chain order.
    public let textFontFallbacks: [UInt32]
    /// Registered fonts in registration order.
    public let fonts: [FontDescription]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case defaultMathFontID = "default_math_font_id"
        case defaultTextFontID = "default_text_font_id"
        case textFontFallbacks = "text_font_fallbacks"
        case fonts
    }
}

/// Half-open item range in a trace block or text run.
public struct ItemRange: Decodable, Equatable, Sendable {
    /// First item index inclusive.
    public let start: Int
    /// Last item index exclusive.
    public let end: Int
}

/// One block in the editor trace with scene-space placement.
public struct TraceBlock: Decodable, Equatable, Sendable {
    /// Model block identifier.
    public let id: UInt32
    /// Parent block identifier, or nil for the root.
    public let parent: UInt32?
    /// Semantic block role.
    public let role: String
    /// Math IR node identifier, when known.
    public let irNode: UInt32?
    /// Source byte span associated with the block, when known.
    public let sourceSpan: SourceSpan?
    /// Half-open range of scene items covered by this block and its descendants.
    public let itemRange: ItemRange
    /// Scene group index bound to this block, when known.
    public let groupIndex: Int?
    /// Left edge in scene `em` from the root left edge.
    public let x: Double
    /// Block baseline in scene `em` with the root baseline at `y = 0`.
    public let baseline: Double
    /// Box advance width in `em`.
    public let width: Double
    /// Box ascent above the block baseline in `em`.
    public let ascent: Double
    /// Box descent below the block baseline in `em`.
    public let descent: Double
    /// Optional ink bounds in scene `em`.
    public let inkBounds: InkBounds?

    private enum CodingKeys: String, CodingKey {
        case id
        case parent
        case role
        case irNode = "ir_node"
        case sourceSpan = "source_span"
        case itemRange = "item_range"
        case groupIndex = "group_index"
        case x
        case baseline
        case width
        case ascent
        case descent
        case inkBounds = "ink_bounds"
    }
}

/// Bounds of one scene item in scene `em`.
public struct TraceItem: Decodable, Equatable, Sendable {
    /// Index into the scene items.
    public let index: Int
    /// Block that directly owns this item.
    public let blockID: UInt32
    /// Item bounds in scene `em`.
    public let bounds: InkBounds
    /// Whether the item is generated geometry.
    public let generated: Bool

    private enum CodingKeys: String, CodingKey {
        case index
        case blockID = "block_id"
        case bounds
        case generated
    }
}

/// Visible semantic text run with its scene item range.
public struct TraceTextRun: Decodable, Equatable, Sendable {
    /// Block that owns the run.
    public let blockID: UInt32
    /// Half-open range of scene item indices covered by the run.
    public let itemRange: ItemRange
    /// Unicode text represented by the glyph items.
    public let text: String

    private enum CodingKeys: String, CodingKey {
        case blockID = "block_id"
        case itemRange = "item_range"
        case text
    }
}

/// Compact `trace/1` editor trace in scene `em` with y pointing up.
public struct Trace: Decodable, Equatable, Sendable {
    /// Trace schema version.
    public let schemaVersion: String
    /// Units of all coordinates and sizes, always `em`.
    public let units: String
    /// Scene advance width in `em`.
    public let width: Double
    /// Scene height above the root baseline in `em`.
    public let ascent: Double
    /// Scene depth below the root baseline in `em`.
    public let descent: Double
    /// Blocks ordered by ascending block identifier.
    public let blocks: [TraceBlock]
    /// Per-item bounds; empty when disabled by the trace filter.
    public let items: [TraceItem]
    /// Visible semantic text runs in scene order.
    public let textRuns: [TraceTextRun]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case units
        case width
        case ascent
        case descent
        case blocks
        case items
        case textRuns = "text_runs"
    }
}

/// Highlight rectangle in scene `em` for one selected block.
public struct SelectionRect: Decodable, Equatable, Sendable {
    /// Block producing this rectangle.
    public let blockID: UInt32
    /// Left edge in scene `em`.
    public let left: Double
    /// Right edge in scene `em`.
    public let right: Double
    /// Bottom edge in scene `em`.
    public let bottom: Double
    /// Top edge in scene `em`.
    public let top: Double

    private enum CodingKeys: String, CodingKey {
        case blockID = "block_id"
        case left
        case right
        case bottom
        case top
    }
}

/// Result of hit-testing a scene-space point in `em`.
public struct HitTestResult: Equatable, Sendable {
    /// Deepest block containing the point, or nil on a miss.
    public let block: UInt32?
    /// Source byte span resolved for the block, when known.
    public let sourceSpan: SourceSpan?

    /// Creates a hit-test result.
    public init(block: UInt32?, sourceSpan: SourceSpan?) {
        self.block = block
        self.sourceSpan = sourceSpan
    }

    /// Whether the point hit a block.
    public var hit: Bool { block != nil }
}

/// Result of rendering MathML Core markup with frontend diagnostics.
public struct MathmlResult: Equatable, Sendable {
    /// Rendered MathML Core markup.
    public let markup: String
    /// Diagnostics emitted while parsing the input.
    public let warnings: [Diagnostic]

    /// Creates a MathML render result.
    public init(markup: String, warnings: [Diagnostic]) {
        self.markup = markup
        self.warnings = warnings
    }
}

/// Public schema versions reported by capabilities.
public struct SchemaVersions: Decodable, Equatable, Sendable {
    /// Canonical Math IR schema.
    public let mathIR: String
    /// Public virtual model schema.
    public let model: String
    /// Detailed font metrics schema.
    public let fontMetrics: String
    /// Compact font introspection schema.
    public let fonts: String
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
    /// Diagnostic schema identifier.
    public let diagnostic: String
    /// Measurements schema identifier.
    public let measurements: String
    /// Draw commands schema identifier.
    public let drawCommands: String
    /// Editor trace schema identifier.
    public let trace: String
    /// Parsed input response schema identifier.
    public let parsedInput: String
    /// Inspection response schema identifier.
    public let inspection: String
    /// Validation report schema identifier.
    public let validation: String

    private enum CodingKeys: String, CodingKey {
        case mathIR = "math_ir"
        case model
        case fontMetrics = "font_metrics"
        case fonts
        case tex
        case astJSON = "ast_json"
        case mathml
        case unicodeMath = "unicode_math"
        case typstMath = "typst_math"
        case omml
        case diagnostic
        case measurements
        case drawCommands = "draw_commands"
        case trace
        case parsedInput = "parsed_input"
        case inspection
        case validation
    }
}

/// Internal format versions reported separately from public contracts.
public struct InternalVersions: Decodable, Equatable, Sendable {
    /// Internal Scene wire format version.
    public let scene: UInt32
    /// Internal layout algorithm version.
    public let layout: UInt32
}

/// One named limits profile reported by capabilities.
public struct LimitsProfileInfo: Decodable, Equatable, Sendable {
    /// Stable profile name.
    public let name: String
    /// Limits snapshot for this profile.
    public let limits: Limits
}

/// Static capability declaration of one input frontend.
public struct InputCapability: Decodable, Equatable, Sendable {
    /// Stable format identifier.
    public let format: String
    /// Named subset or profile description.
    public let profile: String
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
        case profile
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
    /// Internal format versions kept separate from public contracts.
    public let internalVersions: InternalVersions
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
    /// Named limits profiles available to callers.
    public let limitsProfiles: [LimitsProfileInfo]
    /// Shared error code vocabulary.
    public let errorCodes: [String]
    /// Shared warning and diagnostic code vocabulary.
    public let warningCodes: [String]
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
        case internalVersions = "internal"
        case inputs
        case outputs
        case operations
        case features
        case limits
        case limitsProfiles = "limits_profiles"
        case errorCodes = "error_codes"
        case warningCodes = "warning_codes"
        case threadModel = "thread_model"
        case deterministic
        case deviations
    }
}
