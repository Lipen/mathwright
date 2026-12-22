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
pub mod verify;

pub use canonical::{
    TEX_INPUT_FORMAT, input_limits, lower_ir_to_expr, map_input_error, parse, parse_input,
    parse_input_text, parse_input_text_with_registry, parse_input_with_registry, parse_ir_json,
    parse_tex_ir, parse_tex_ir_with_registry, parse_tex_parsed, parse_tex_parsed_with_registry,
    parse_with_display,
};
pub use capabilities::{
    CAPABILITIES_SCHEMA_VERSION, Capabilities, CapabilityDeviation, CapabilityLimits,
    InputCapability, SchemaVersions, ThreadModel, ValidationReport, parse_input_format,
    validate_input,
};
pub use engine::{Engine, LayoutOptions};
pub use inspect::{
    INSPECTION_SECTIONS, Inspection, InspectionFilter, MEASUREMENTS_SCHEMA_VERSION, Measurements,
    PixelMeasurements, build_font_metrics_report, collect_coverage_requests, filter_inspection,
    scale_measurements,
};
pub use layout::{LAYOUT_VERSION, LayoutOutput, layout_ir};
pub use limits::Limits;
pub use mathml::{to_math_ml_document, to_math_ml_document_with_display, try_to_math_ml_document};
pub use mathwright_font::{
    Diagnostic, GlyphRef, LimitKind, MathStyle, MathwrightError, TextStyle, styled_code_point,
};
pub use mathwright_input::{
    AST_JSON_SCHEMA_VERSION, AstJsonFrontend, EXTENSION_PACK_SCHEMA_VERSION, ExtensionBinding,
    ExtensionDependency, ExtensionError, ExtensionPack, ExtensionRegistry, ExtensionSymbol,
    ExtensionTarget, ExtensionTemplate, ExtensionTemplateBody, Frontend, FrontendCapabilities,
    InputError, InputFormat, InputLimitKind, InputLimits, Loss, LossKind, MATHML_INPUT_VERSION,
    MathMlFrontend, OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend, ParseOptions, ParsedInput,
    TEX_INPUT_VERSION, TYPST_MATH_INPUT_VERSION, TexExtensions, TexFrontend, TypstMathFrontend,
    UNICODEMATH_INPUT_VERSION, UnicodeMathFrontend, builtin_packs, builtin_registry, frontend,
    frontends, parse_auto, parse_auto_with_registry, parse_with_format, parse_with_registry,
};
pub use mathwright_ir::{
    AccentSpec, Alignment, DIAGNOSTIC_SCHEMA_VERSION, DiagnosticSeverity, DiagnosticStage,
    FencedMiddle, GridKind, IrColor, IrNode, LimitsPlacement, MATH_IR_SCHEMA_VERSION,
    MathIrDocument, MathRole, MathVariant, NodeKind, Presentation, SourceSpan, StrikeKind,
};
pub use mathwright_model::{
    BlockRole, CoverageEntry, CoverageRequest, FONT_METRICS_SCHEMA_VERSION, FontMetricsEntry,
    FontMetricsReport, Geometry, InkBounds, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds,
    VirtualModel,
};
pub use verify::{VerifyReport, verify_bytes};
