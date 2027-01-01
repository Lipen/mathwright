//! Canonical Math IR, diagnostics and serialization contract for Mathwright.
//!
//! This crate is independent of the TeX parser, font library, layout engine, Scene and platform adapters.
//! Other layers depend on this crate instead of the other way around.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod diagnostic;
pub mod document;
pub mod error;
pub mod node;
pub mod source_index;

pub use diagnostic::{
    DIAGNOSTIC_SCHEMA_VERSION, Diagnostic, DiagnosticSeverity, DiagnosticStage, IrError,
    SourceMapEntry,
};
pub use document::{MATH_IR_SCHEMA_VERSION, MathIrDocument, Metadata, validate_span};
pub use error::{ErrorGlyph, ErrorInfo, ErrorKind, ErrorLimit};
pub use node::{
    AccentSpec, Alignment, BreakHint, DelimiterSize, DelimiterSpec, Extensions, FencedMiddle,
    GridKind, IrColor, IrNode, LimitsPlacement, MathRole, MathVariant, NodeId, NodeKind,
    PhantomMode, Presentation, SmashMode, SourceSpan, StrikeKind, TextStyle,
};
pub use source_index::{SourceIndex, SourceLocation};

#[cfg(kani)]
mod kani_proofs {
    use crate::SourceSpan;
    use crate::document::span_is_valid;

    #[kani::proof]
    fn span_predicate_accepts_exactly_non_reversed_spans() {
        let start: usize = kani::any();
        let end: usize = kani::any();
        assert_eq!(span_is_valid(SourceSpan { start, end }), start <= end);
    }
}
