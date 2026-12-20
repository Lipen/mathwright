//! Canonical Math IR, diagnostics and serialization contract for Mathwright.
//!
//! This crate is independent of the TeX parser, font library, layout engine, Scene and
//! platform adapters. Other layers depend on this crate instead of the other way around.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod diagnostic;
pub mod document;
pub mod node;

pub use diagnostic::{
    DIAGNOSTIC_SCHEMA_VERSION, Diagnostic, DiagnosticSeverity, DiagnosticStage, IrError,
    SourceMapEntry,
};
pub use document::{MATH_IR_SCHEMA_VERSION, MathIrDocument, Metadata, validate_span};
pub use node::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, Extensions, FencedMiddle, GridKind,
    IrColor, IrNode, LimitsPlacement, MathRole, MathVariant, NodeId, NodeKind, PhantomMode,
    Presentation, SmashMode, SourceSpan, StrikeKind, TextStyle,
};
