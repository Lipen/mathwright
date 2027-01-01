//! Mathwright: cross-platform math formula rendering engine.
//!
//! This facade crate re-exports the stable public API of the workspace.
//!
//! # Quickstart
//!
//! ```no_run
//! use std::sync::Arc;
//! use mathwright::{Engine, LayoutOptions};
//!
//! let mut engine = Engine::new();
//! let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
//! let id = engine.register_math_font("lm-math", data).unwrap();
//! engine.set_default_math_font(id).unwrap();
//! let output = engine.layout(r"\frac{a+b}{c}", LayoutOptions::default()).unwrap();
//! println!("width = {} em", output.scene.width);
//! ```
//!
//! This facade stays thin and re-exports backend-independent core helpers such as inspection
//! filters, pixel measurement scaling and verification.
//! Agent envelopes, artifacts and shared agent operations live in the `mathwright-agent` crate.
//!
//! Rendering a Scene to SVG requires the `svg` feature (enabled by default).
//! Vector PDF output is available through the `pdf` feature (enabled by default).
//! The optional `speech` feature re-exports the neutral `speech/1` plan and a basic English renderer.

#![deny(unsafe_code)]

pub use mathwright_contract::{
    AGENT_RESPONSE_SCHEMA_VERSION, AST_JSON_INPUT_VERSION, C_ABI_VERSION,
    CAPABILITIES_SCHEMA_VERSION, DIAGNOSTIC_SCHEMA_VERSION, DRAW_COMMANDS_SCHEMA_VERSION,
    FONTS_SCHEMA_VERSION, INLINE_FRAGMENTS_SCHEMA_VERSION, INSPECTION_SCHEMA_VERSION,
    MATH_IR_SCHEMA_VERSION, MATHML_INPUT_VERSION, MEASUREMENTS_SCHEMA_VERSION,
    MODEL_SCHEMA_VERSION, OMML_INPUT_VERSION, PARSED_INPUT_SCHEMA_VERSION, PUBLIC_SCHEMAS,
    SPEECH_SCHEMA_VERSION, TEX_INPUT_VERSION, TYPST_MATH_INPUT_VERSION, UNICODEMATH_INPUT_VERSION,
    VALIDATION_SCHEMA_VERSION,
};
pub use mathwright_core::{
    AST_JSON_SCHEMA_VERSION, AccentSpec, Alignment, AstJsonFrontend, BindingOrigin, BlockRole,
    Capabilities, CapabilityLimits, CoverageEntry, CoverageRequest, Diagnostic, DiagnosticSeverity,
    DiagnosticStage, Engine, ErrorGlyph, ErrorInfo, ErrorKind, ErrorLimit, FencedMiddle,
    FontDescription, FontReportRole, FontsReport, Frontend, FrontendCapabilities, FrontendId,
    Geometry, GlyphRef, GridKind, INSPECTION_SECTIONS, IncompletePart, InkBounds,
    InlineBreakPriority, InlineFragment, InlineFragmentPath, InlineFragments, InlineGap,
    InputCapability, InputError, InputFormat, InputLimitKind, InputLimits, InspectOptions,
    Inspection, InspectionFilter, IrColor, IrNode, LAYOUT_VERSION, LayoutOptions, LayoutOutput,
    LayoutRequestOptions, LimitKind, Limits, LimitsPlacement, LimitsProfile, Loss, LossKind,
    MathIrDocument, MathMlFrontend, MathRole, MathStyle, MathVariant, MathwrightError,
    Measurements, ModelBlock, ModelBounds, ModelSceneBinding, ModelSceneGroupBinding,
    NamedFrontend, NamedFrontendCapabilities, NodeKind, OMML_NAMESPACE, OmmlFrontend, ParseOptions,
    ParsedInput, PartialLayoutOutput, PixelMeasurements, Preamble, Presentation, RequestOptions,
    SchemaVersions, SourceIndex, SourceLocation, SourceRegion, SourceRegions, SourceSpan,
    StrikeKind, TexExtensions, TexFrontend, TextExport, TextExportFormat, TextExportLoss,
    TextExportOptions, TextStyle, ThreadModel, TypstMathFrontend, UnicodeMathFrontend,
    ValidationReport, VerifyReport, VirtualModel, WrapAlign, WrapOptions, build_fonts_report,
    collect_coverage_requests, filter_inspection, frontend, frontends, input_limits,
    layout_inline_fragments, layout_ir, layout_ir_with_wrap, map_input_error, parse, parse_auto,
    parse_auto_with_preamble, parse_input, parse_input_format, parse_input_text,
    parse_input_text_with_preamble, parse_input_with_preamble, parse_ir_json, parse_tex_ir,
    parse_tex_ir_with_preamble, parse_tex_parsed, parse_tex_parsed_with_preamble,
    parse_with_display, parse_with_format, parse_with_preamble, scale_measurements, source_regions,
    to_math_ml_document, to_math_ml_document_with_display, to_omml_document, to_tex_document,
    to_unicode_math_document, try_to_math_ml_document, validate_input, verify_bytes,
};
pub use mathwright_font::{
    AssemblyPart, FontData, FontRole, FontSet, GlyphChoice, InkBox, MathConstant, MathFont,
    MathFontProvider, ResolvedGlyph, ShapedGlyph, TextShapeResult, TextShapeWarning,
};
pub use mathwright_scene::Color;

#[cfg(feature = "svg")]
pub use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};

#[cfg(any(feature = "svg", feature = "raster", feature = "pdf"))]
pub use mathwright_render::{
    ColorMode, DrawCommand, DrawCommands, DrawOptions, DrawPaint, DrawUnits, Rect, RenderBackend,
    RenderOptions, render_scene, scene_to_commands, scene_to_commands_with_options,
};

#[cfg(feature = "raster")]
pub use mathwright_raster::{RasterBackend, RasterOptions, RgbaBuf, encode_png};

#[cfg(feature = "pdf")]
pub use mathwright_pdf::{PdfBackend, PdfOptions, PdfTextMode, render_pdf};

#[cfg(feature = "speech")]
pub use mathwright_speech::{
    SpeechCancellationKind, SpeechDocument, SpeechError, SpeechGridKind, SpeechKind, SpeechNode,
    SpeechRole, to_english_text, to_speech_document,
};
