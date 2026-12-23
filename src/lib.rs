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

#![deny(unsafe_code)]

pub use mathwright_core::{
    AST_JSON_SCHEMA_VERSION, AccentSpec, Alignment, AstJsonFrontend, BindingOrigin, BlockRole,
    CAPABILITIES_SCHEMA_VERSION, Capabilities, CapabilityDeviation, CapabilityLimits,
    CoverageEntry, CoverageRequest, DIAGNOSTIC_SCHEMA_VERSION, Diagnostic, DiagnosticSeverity,
    DiagnosticStage, Engine, ErrorInfo, ErrorKind, FONT_METRICS_SCHEMA_VERSION, FontMetricsEntry,
    FontMetricsReport, Frontend, FrontendCapabilities, FrontendId, Geometry, GlyphRef, GridKind,
    INSPECTION_SECTIONS, InkBounds, InputError, InputFormat, InputLimitKind, InputLimits,
    Inspection, InspectionFilter, IrColor, IrNode, LAYOUT_VERSION, LayoutOptions, LayoutOutput,
    LimitKind, Limits, LimitsPlacement, Loss, LossKind, MATH_IR_SCHEMA_VERSION,
    MATHML_INPUT_VERSION, MEASUREMENTS_SCHEMA_VERSION, MODEL_SCHEMA_VERSION, MathIrDocument,
    MathMlFrontend, MathRole, MathStyle, MathVariant, MathwrightError, Measurements, ModelBlock,
    ModelBounds, ModelSceneBinding, ModelSceneGroupBinding, NamedFrontend,
    NamedFrontendCapabilities, NodeKind, OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend,
    ParseOptions, ParsedInput, PixelMeasurements, Preamble, Presentation, SchemaVersions,
    SourceIndex, SourceLocation, SourceSpan, TEX_INPUT_VERSION, TYPST_MATH_INPUT_VERSION,
    TexExtensions, TexFrontend, TextStyle, ThreadModel, TypstMathFrontend,
    UNICODEMATH_INPUT_VERSION, UnicodeMathFrontend, ValidationReport, VerifyReport, VirtualModel,
    build_font_metrics_report, collect_coverage_requests, filter_inspection, frontend, frontends,
    input_limits, layout_ir, map_input_error, parse, parse_auto, parse_auto_with_preamble,
    parse_input, parse_input_format, parse_input_text, parse_input_text_with_preamble,
    parse_input_with_preamble, parse_ir_json, parse_tex_ir, parse_tex_ir_with_preamble,
    parse_tex_parsed, parse_tex_parsed_with_preamble, parse_with_display, parse_with_format,
    parse_with_preamble, scale_measurements, to_math_ml_document, to_math_ml_document_with_display,
    try_to_math_ml_document, validate_input, verify_bytes,
};
pub use mathwright_font::{
    AssemblyPart, FontData, FontSet, GlyphChoice, InkBox, MathConstant, MathFont, MathFontProvider,
    ResolvedGlyph, ShapedGlyph,
};
pub use mathwright_scene::Color;

#[cfg(feature = "svg")]
pub use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};

#[cfg(any(feature = "svg", feature = "raster", feature = "pdf"))]
pub use mathwright_render::{
    DrawCommand, DrawCommands, Rect, RenderBackend, RenderOptions, render_scene, scene_to_commands,
};

#[cfg(feature = "raster")]
pub use mathwright_raster::{RasterBackend, RasterOptions, RgbaBuf, encode_png};

#[cfg(feature = "pdf")]
pub use mathwright_pdf::{PdfBackend, PdfOptions, PdfTextMode, render_pdf};
