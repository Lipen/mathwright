//! Input frontends and the shared frontend contract for Mathwright.
//!
//! This crate depends only on the canonical Math IR and serialization libraries.
//! Frontends never access fonts, layout, Scene, backends or platform hosts.

#![deny(unsafe_code)]
#![allow(clippy::result_large_err)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod asciimath;
pub mod ast_json;
pub mod contract;
pub mod error;
#[allow(dead_code)]
pub(crate) mod extension;
pub mod limits;
pub mod mathml;
pub mod omml;
mod partial;
pub mod plugin;
pub mod preamble;
pub mod registry;
mod roles;
pub mod tex;
pub mod typst_math;
pub mod unicodemath;

pub use asciimath::{ASCIIMATH_INPUT_VERSION, AsciiMathFrontend};
pub use ast_json::{AST_JSON_SCHEMA_VERSION, AstJsonFrontend};
pub use contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
pub use error::InputError;
pub use limits::{InputLimitKind, InputLimits, validate_ir_limits};
pub use mathml::{MATHML_INPUT_VERSION, MathMlFrontend};
pub use omml::{OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend};
pub use partial::{
    IncompletePart, PartialParsedInput, parse_partial_with_format, parse_partial_with_preamble,
};
pub use plugin::{FrontendId, NamedFrontend, NamedFrontendCapabilities};
pub use preamble::Preamble;
pub use registry::{
    frontend, frontends, parse_auto, parse_auto_with_preamble, parse_with_format,
    parse_with_preamble,
};
pub use tex::{TEX_INPUT_VERSION, TexExtensions, TexFrontend};
pub use typst_math::{TYPST_MATH_INPUT_VERSION, TypstMathFrontend};
pub use unicodemath::{UNICODEMATH_INPUT_VERSION, UnicodeMathFrontend};
