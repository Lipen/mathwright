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
//! Rendering a Scene to SVG requires the `svg` feature (enabled by default).
//! Vector PDF output is available through the `pdf` feature (enabled by default).

#![deny(unsafe_code)]

pub use mathwright_core::{
    Diagnostic, Engine, GlyphRef, LAYOUT_VERSION, LayoutOptions, LayoutOutput, LimitKind, Limits,
    MathStyle, MathwrightError, TextStyle, layout_expr, parse, parse_with_display, to_math_ml,
    to_math_ml_with_display,
};
pub use mathwright_font::{
    AssemblyPart, FontData, FontSet, GlyphChoice, InkBox, MathConstant, MathFont, MathFontProvider,
    ResolvedGlyph, ShapedGlyph,
};
pub use mathwright_scene::{
    Color, FontId, GlyphItem, GroupKind, PathCmd, PathItem, RuleItem, SCENE_FORMAT_VERSION, Scene,
    SceneError, SceneFormat, SceneGroup, SceneItem, Stroke, deserialize, serialize,
    serialize_json_pretty,
};

#[cfg(feature = "svg")]
pub use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};

#[cfg(any(feature = "svg", feature = "raster", feature = "pdf"))]
pub use mathwright_render::{Rect, RenderBackend, RenderOptions, render_scene};

#[cfg(feature = "raster")]
pub use mathwright_raster::{RasterBackend, RasterOptions, RgbaBuf, encode_png};

#[cfg(feature = "pdf")]
pub use mathwright_pdf::{PdfBackend, PdfOptions, render_pdf};
