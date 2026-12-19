//! TeX parser, expression IR, layout engine and [`Engine`] facade.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod canonical;
pub mod engine;
pub mod inspect;
#[doc(hidden)]
pub mod ir;
pub mod layout;
pub mod limits;
pub mod mathml;
pub(crate) mod parser;
pub mod vocabulary;

pub use canonical::{
    TEX_INPUT_FORMAT, expr_to_document, lower_ir_to_expr, parse, parse_ir_json, parse_tex_ir,
    parse_with_display,
};
pub use engine::{Engine, LayoutOptions};
pub use inspect::{Inspection, Measurements, build_font_metrics_report, collect_coverage_requests};
pub use layout::{LAYOUT_VERSION, LayoutOutput, layout_ir};
pub use limits::Limits;
pub use mathml::{to_math_ml_document, to_math_ml_document_with_display, try_to_math_ml_document};
pub use mathwright_font::{
    Diagnostic, GlyphRef, LimitKind, MathStyle, MathwrightError, TextStyle, styled_code_point,
};
pub use mathwright_ir::{
    AccentSpec, Alignment, DiagnosticSeverity, DiagnosticStage, GridKind, IrColor, IrNode,
    LimitsPlacement, MATH_IR_SCHEMA_VERSION, MathIrDocument, MathRole, MathVariant, NodeKind,
    Presentation, SourceSpan,
};
pub use mathwright_model::{
    BlockRole, CoverageEntry, CoverageRequest, FONT_METRICS_SCHEMA_VERSION, FontMetricsEntry,
    FontMetricsReport, Geometry, InkBounds, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds,
    VirtualModel,
};
