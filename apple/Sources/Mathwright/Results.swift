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

    private enum CodingKeys: String, CodingKey {
        case code
        case stage
        case severity
        case message
        case span
        case line
        case column
        case inputFormat = "format"
        case details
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
    /// Font inspection report.
    public let fonts: JSONValue
    /// Diagnostics produced by all stages.
    public let diagnostics: [Diagnostic]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case document
        case model
        case fonts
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

/// One span-bearing layout block and its absolute ink bounds in scene em.
public struct SourceRegion: Decodable, Equatable, Sendable {
    /// Owning virtual-model block identifier.
    public let blockID: Int
    /// Corresponding Math IR node identifier when known.
    public let irNode: Int?
    /// Semantic role of the block.
    public let role: String
    /// Nesting depth in the virtual-model tree.
    public let depth: Int
    /// Source span in UTF-8 bytes.
    public let span: SourceSpan
    /// Absolute ink bounds in scene em with y pointing up.
    public let bounds: InkBounds

    private enum CodingKeys: String, CodingKey {
        case blockID = "block_id"
        case irNode = "ir_node"
        case role
        case depth
        case span
        case bounds
    }
}

/// Absolute source regions together with scene metrics and layout warnings.
public struct SourceRegionsResult: Decodable, Equatable, Sendable {
    /// Scene advance width in em.
    public let width: Double
    /// Scene ascent above the baseline in em.
    public let ascent: Double
    /// Scene descent below the baseline in em.
    public let descent: Double
    /// Layout warnings emitted while parsing and laying out the input.
    public let warnings: [Diagnostic]
    /// Deterministic source regions in scene em.
    public let regions: [SourceRegion]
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

/// Coverage result for one requested character and variant.
public struct FontCoverage: Decodable, Equatable, Sendable {
    /// Requested character.
    public let ch: String
    /// Requested alphabet variant.
    public let variant: String
    /// Whether the font covers the request.
    public let covered: Bool
    /// Resolved glyph id, when covered.
    public let glyph: UInt32?
}

/// One compact entry in the `fonts/1` report.
public struct FontDescription: Decodable, Equatable, Sendable {
    /// Registered font identifier.
    public let id: UInt32
    /// Registered font name.
    public let name: String
    /// Font role.
    public let role: FontRole
    /// Whether the font contains an OpenType `MATH` table.
    public let hasMathTable: Bool
    /// Deterministic lowercase hex fingerprint.
    public let fingerprint: String
    /// Units per em.
    public let unitsPerEm: UInt64
    /// Number of glyphs in the font.
    public let glyphCount: UInt32
    /// Number of Unicode code points in the font cmap.
    public let codePointCount: UInt64
    /// Number of `MATH` glyph size variants for math fonts.
    public let variantCount: UInt64?
    /// Number of `MATH` glyph assemblies for math fonts.
    public let assemblyCount: UInt64?
    /// Public `MATH` constants for math fonts.
    public let mathConstants: [String: Double]?
    /// Coverage results for requested symbols.
    public let coverage: [FontCoverage]
    /// Whether this text font participates in the effective fallback chain.
    public let inTextFallbackChain: Bool
    /// Zero-based position in the effective text chain when participating.
    public let fallbackPosition: UInt32?

    private enum CodingKeys: String, CodingKey {
        case id
        case name
        case role
        case hasMathTable = "has_math_table"
        case fingerprint
        case unitsPerEm = "units_per_em"
        case glyphCount = "glyph_count"
        case codePointCount = "code_point_count"
        case variantCount = "variant_count"
        case assemblyCount = "assembly_count"
        case mathConstants = "math_constants"
        case coverage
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

/// One explicit approximation or dropped hint in a text export.
public struct TextExportLoss: Decodable, Equatable, Sendable {
    /// Stable snake_case loss code.
    public let code: String
    /// Identifier of the IR node that caused the loss.
    public let nodeID: Int
    /// Short deterministic explanation of the substitution.
    public let message: String

    private enum CodingKeys: String, CodingKey {
        case code
        case nodeID = "node_id"
        case message
    }
}

/// Result of exporting canonical Math IR to TeX, UnicodeMath or OMML text.
public struct TextExportResult: Decodable, Equatable, Sendable {
    /// Canonical single-line formula text.
    public let text: String
    /// Output syntax of `text`.
    public let format: String
    /// Explicit losses encountered in preorder.
    public let losses: [TextExportLoss]
    /// Diagnostics emitted while parsing the input.
    public let warnings: [Diagnostic]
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

/// Neutral `speech/1` plan returned by the speech operation.
public struct SpeechDocument: Decodable, Equatable, Sendable {
    /// Speech plan schema version.
    public let schemaVersion: String
    /// Root speech node represented as schema-driven JSON.
    public let root: JSONValue

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case root
    }
}

/// Result of building a neutral `speech/1` plan and basic English speech text.
public struct SpeechResult: Decodable, Equatable, Sendable {
    /// Basic English reference text for the speech plan.
    public let text: String
    /// Neutral speech plan.
    public let document: SpeechDocument
    /// Diagnostics emitted while parsing the input.
    public let warnings: [Diagnostic]
}

/// One self-contained path in an inline formula fragment.
public struct InlineFragmentPath: Decodable, Equatable, Sendable {
    /// SVG path data using `M`, `L`, `Q`, `C` and `Z` commands.
    public let d: String
    /// Fill color as CSS text, when filled.
    public let fill: String?
    /// Stroke color as CSS text, when stroked.
    public let stroke: String?
    /// Stroke width in root `em`, when stroked.
    public let strokeWidth: Double?

    private enum CodingKeys: String, CodingKey {
        case d
        case fill
        case stroke
        case strokeWidth = "stroke_width"
    }
}

/// One self-contained fragment of an inline formula.
public struct InlineFragment: Decodable, Equatable, Sendable {
    /// Zero-based fragment index.
    public let index: Int
    /// Optional source span.
    public let span: SourceSpan?
    /// Advance width in root `em`.
    public let width: Double
    /// Ascent above the shared baseline in root `em`.
    public let ascent: Double
    /// Descent below the shared baseline in root `em`.
    public let descent: Double
    /// Baseline in the local top-down fragment canvas.
    public let baseline: Double
    /// Self-contained fragment paths.
    public let paths: [InlineFragmentPath]
}

/// Gap and break priority between adjacent inline fragments.
public struct InlineGap: Decodable, Equatable, Sendable {
    /// Index of the fragment before this gap.
    public let after: Int
    /// Math spacing width in root `em`.
    public let width: Double
    /// Break priority: `forbidden`, `allowed`, `good` or `priority`.
    public let breakBefore: String

    private enum CodingKeys: String, CodingKey {
        case after
        case width
        case breakBefore = "break_before"
    }
}

/// Result of laying out a formula as breakable inline fragments.
public struct InlineFragmentsResult: Decodable, Equatable, Sendable {
    /// Schema identifier.
    public let schemaVersion: String
    /// Coordinate unit, always `em`.
    public let units: String
    /// Paint convention, always `theme`.
    public let paint: String
    /// Total width in root `em`.
    public let width: Double
    /// Maximum ascent in root `em`.
    public let ascent: Double
    /// Maximum descent in root `em`.
    public let descent: Double
    /// Ordered fragments.
    public let fragments: [InlineFragment]
    /// Gaps between adjacent fragments.
    public let gaps: [InlineGap]
    /// Diagnostics emitted while parsing or laying out.
    public let warnings: [Diagnostic]

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case units
        case paint
        case width
        case ascent
        case descent
        case fragments
        case gaps
        case warnings
    }
}

/// Public schema versions reported by capabilities.
public struct SchemaVersions: Decodable, Equatable, Sendable {
    /// Canonical Math IR schema.
    public let mathIR: String
    /// Public virtual model schema.
    public let model: String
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
    /// AsciiMath frontend identifier.
    public let asciiMath: String
    /// Diagnostic schema identifier.
    public let diagnostic: String
    /// Measurements schema identifier.
    public let measurements: String
    /// Draw commands schema identifier.
    public let drawCommands: String
    /// Parsed input response schema identifier.
    public let parsedInput: String
    /// Inspection response schema identifier.
    public let inspection: String
    /// Validation report schema identifier.
    public let validation: String
    /// Speech plan schema identifier.
    public let speech: String
    /// Inline fragments schema identifier.
    public let inlineFragments: String

    private enum CodingKeys: String, CodingKey {
        case mathIR = "math_ir"
        case model
        case fonts
        case tex
        case astJSON = "ast_json"
        case mathml
        case unicodeMath = "unicode_math"
        case typstMath = "typst_math"
        case omml
        case asciiMath = "ascii_math"
        case diagnostic
        case measurements
        case drawCommands = "draw_commands"
        case parsedInput = "parsed_input"
        case inspection
        case validation
        case speech
        case inlineFragments = "inline_fragments"
    }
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
    /// Active resource limits.
    public let limits: Limits
    /// Named limits profiles available to callers.
    public let limitsProfiles: [LimitsProfileInfo]
    /// Host threading model.
    public let threadModel: ThreadModel
    /// Whether output is deterministic.
    public let deterministic: Bool

    private enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case host
        case engineVersion = "engine_version"
        case schemas
        case inputs
        case outputs
        case limits
        case limitsProfiles = "limits_profiles"
        case threadModel = "thread_model"
        case deterministic
    }
}
