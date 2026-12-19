//! TeX parser, expression IR, layout engine and [`Engine`] facade.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod engine;
pub mod ir;
pub mod layout;
pub mod limits;
pub mod mathml;
pub mod parser;
pub mod vocabulary;

pub use engine::{Engine, LayoutOptions};
pub use ir::*;
pub use layout::{LAYOUT_VERSION, LayoutOutput, layout_expr};
pub use limits::Limits;
pub use mathml::{to_math_ml, to_math_ml_with_display};
pub use mathwright_font::{
    Diagnostic, GlyphRef, LimitKind, MathStyle, MathwrightError, TextStyle, styled_code_point,
};
pub use parser::{parse, parse_with_display};
