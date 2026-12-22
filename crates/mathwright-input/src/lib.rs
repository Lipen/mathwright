//! Input frontends and the shared frontend contract for Mathwright.
//!
//! This crate depends only on the canonical Math IR and serialization libraries.
//! Frontends never access fonts, layout, Scene, backends or platform hosts.

#![deny(unsafe_code)]
#![allow(clippy::result_large_err)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod ast_json;
pub mod contract;
pub mod error;
pub mod extension;
pub mod limits;
pub mod mathml;
pub mod omml;
pub mod registry;
mod roles;
pub mod tex;
pub mod typst_math;
pub mod unicodemath;

pub use ast_json::{AST_JSON_SCHEMA_VERSION, AstJsonFrontend};
pub use contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
pub use error::InputError;
pub use extension::{
    EXTENSION_PACK_SCHEMA_VERSION, ExtensionBinding, ExtensionDependency, ExtensionError,
    ExtensionPack, ExtensionRegistry, ExtensionSymbol, ExtensionTarget, ExtensionTemplate,
    ExtensionTemplateBody, ResolvedExtension, builtin_packs, builtin_registry,
};
pub use limits::{InputLimitKind, InputLimits, validate_ir_limits};
pub use mathml::{MATHML_INPUT_VERSION, MathMlFrontend};
pub use omml::{OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend};
pub use registry::{
    frontend, frontends, parse_auto, parse_auto_with_registry, parse_with_format,
    parse_with_registry,
};
pub use tex::{TEX_INPUT_VERSION, TexExtensions, TexFrontend};
pub use typst_math::{TYPST_MATH_INPUT_VERSION, TypstMathFrontend};
pub use unicodemath::{UNICODEMATH_INPUT_VERSION, UnicodeMathFrontend};
