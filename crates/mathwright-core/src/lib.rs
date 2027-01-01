//! Input frontend integration, layout engine and [`Engine`] facade.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod canonical;
pub mod capabilities;
pub mod engine;
pub mod inspect;
#[doc(hidden)]
pub mod ir;
pub mod layout;
pub mod limits;
pub mod mathml;
mod omml_export;
pub mod request;
pub mod text_export;
pub mod verify;

pub use canonical::{
    TEX_INPUT_FORMAT, input_limits, lower_ir_to_expr, map_input_error, parse, parse_input,
    parse_input_text, parse_input_text_with_preamble, parse_input_with_preamble, parse_ir_json,
    parse_tex_ir, parse_tex_ir_with_preamble, parse_tex_parsed, parse_tex_parsed_with_preamble,
    parse_with_display,
};
pub use capabilities::{
    CAPABILITIES_SCHEMA_VERSION, Capabilities, CapabilityLimits, InputCapability, SchemaVersions,
    ThreadModel, ValidationReport, parse_input_format, validate_input,
};
pub use engine::{Engine, LayoutOptions, PartialLayoutOutput};
pub use inspect::{
    INSPECTION_SECTIONS, Inspection, InspectionFilter, MEASUREMENTS_SCHEMA_VERSION, Measurements,
    PixelMeasurements, build_fonts_report, collect_coverage_requests, filter_inspection,
    scale_measurements,
};
pub use layout::{
    InlineBreakPriority, InlineFragment, InlineFragmentPath, InlineFragments, InlineGap,
    LAYOUT_VERSION, LayoutOutput, SourceRegion, SourceRegions, layout_inline_fragments, layout_ir,
    layout_ir_with_wrap, source_regions,
};
pub use limits::{Limits, LimitsProfile};
pub use mathml::{to_math_ml_document, to_math_ml_document_with_display, try_to_math_ml_document};
pub use mathwright_font::{
    Diagnostic, ErrorGlyph, ErrorInfo, ErrorKind, ErrorLimit, FontRole, GlyphRef, LimitKind,
    MathStyle, MathwrightError, TextStyle, styled_code_point,
};
pub use mathwright_input::{
    ASCIIMATH_INPUT_VERSION, AST_JSON_SCHEMA_VERSION, AsciiMathFrontend, AstJsonFrontend, Frontend,
    FrontendCapabilities, FrontendId, IncompletePart, InputError, InputFormat, InputLimitKind,
    InputLimits, Loss, LossKind, MATHML_INPUT_VERSION, MathMlFrontend, NamedFrontend,
    NamedFrontendCapabilities, OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend, ParseOptions,
    ParsedInput, Preamble, TEX_INPUT_VERSION, TYPST_MATH_INPUT_VERSION, TexExtensions, TexFrontend,
    TypstMathFrontend, UNICODEMATH_INPUT_VERSION, UnicodeMathFrontend, frontend, frontends,
    parse_auto, parse_auto_with_preamble, parse_with_format, parse_with_preamble,
};
pub use mathwright_ir::{
    AccentSpec, Alignment, DIAGNOSTIC_SCHEMA_VERSION, DiagnosticSeverity, DiagnosticStage,
    FencedMiddle, GridKind, IrColor, IrNode, LimitsPlacement, MATH_IR_SCHEMA_VERSION,
    MathIrDocument, MathRole, MathVariant, NodeKind, Presentation, SourceIndex, SourceLocation,
    SourceSpan, StrikeKind,
};
pub use mathwright_model::{
    BindingOrigin, BlockRole, CoverageEntry, CoverageRequest, FONTS_SCHEMA_VERSION,
    FontDescription, FontReportRole, FontsReport, Geometry, InkBounds, MODEL_SCHEMA_VERSION,
    ModelBlock, ModelBounds, ModelSceneBinding, ModelSceneGroupBinding, VirtualModel,
};
pub use omml_export::to_omml_document;
pub use request::{InspectOptions, LayoutRequestOptions, RequestOptions, WrapAlign, WrapOptions};
pub use text_export::{
    TextExport, TextExportFormat, TextExportLoss, TextExportOptions, to_tex_document,
    to_unicode_math_document,
};
pub use verify::{VerifyReport, verify_bytes};
