//! RenderBackend driver for Mathwright internal Scene v1.
//!
//! The driver resolves glyph outlines through the [`FontSet`], applies the `em` to pixel transform (including glyph scale and the y-up to backend coordinate system convention is left to backends), validates glyph ids and dispatches primitives to a [`RenderBackend`].

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod commands;

pub use commands::{
    DRAW_COMMANDS_SCHEMA_VERSION, DrawCommand, DrawCommands, DrawOptions, DrawPaint, DrawUnits,
    scene_to_commands, scene_to_commands_with_options,
};

use mathwright_font::{FontSet, MathwrightError};
use mathwright_scene::{Color, GlyphItem, PathCmd, PathItem, RuleItem, Scene, SceneItem};

/// How a backend resolves an item without an explicit scene color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ColorMode {
    /// Resolve to an explicit color such as `RenderOptions::default_color`.
    #[default]
    Resolved,
    /// Emit `currentColor` so the host theme controls the ink color.
    CurrentColor,
}

impl ColorMode {
    /// Returns the stable machine-readable mode name.
    pub const fn as_str(self) -> &'static str {
        match self {
            ColorMode::Resolved => "resolved",
            ColorMode::CurrentColor => "current_color",
        }
    }
}

/// Axis-aligned rectangle in `em` with y pointing up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left edge in `em`.
    pub x: f64,
    /// Bottom edge in `em`.
    pub y: f64,
    /// Width in `em`.
    pub width: f64,
    /// Height in `em`.
    pub height: f64,
}

impl Rect {
    /// Returns whether this rectangle has finite positive dimensions.
    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    /// Returns whether two half-open rectangles overlap.
    pub fn intersects(self, other: Rect) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

/// Options passed to every backend.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOptions {
    /// Scale in device pixels per `em`.
    pub px_per_em: f64,
    /// Color substituted for items whose explicit color is `None` in resolved mode.
    pub default_color: Color,
    /// Optional clip rectangle in `em`.
    pub viewport: Option<Rect>,
    /// Color resolution mode shared by render backends.
    pub color_mode: ColorMode,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            px_per_em: 1.0,
            default_color: Color::BLACK,
            viewport: None,
            color_mode: ColorMode::Resolved,
        }
    }
}

/// Validates an optional viewport rectangle at the render boundary.
pub fn validate_viewport(viewport: Option<Rect>) -> Result<(), MathwrightError> {
    if let Some(viewport) = viewport
        && !viewport.is_valid()
    {
        return Err(MathwrightError::invalid_argument(format!(
            "viewport must have finite coordinates and positive width and height, got ({}, {}) {}x{}",
            viewport.x, viewport.y, viewport.width, viewport.height
        )));
    }
    Ok(())
}

/// A rendering backend for internal Scene v1.
pub trait RenderBackend {
    /// Backend output produced by [`RenderBackend::finish`].
    type Output;

    /// Called once before any primitive.
    fn begin(&mut self, scene: &Scene, opts: &RenderOptions);

    /// A glyph outline already transformed into target pixel units with y pointing up.
    fn glyph(&mut self, item: &GlyphItem, outline: &[PathCmd]);

    /// A filled rule.
    fn rule(&mut self, item: &RuleItem);

    /// A vector path.
    fn path(&mut self, item: &PathItem);

    /// Called once after all primitives, returning the backend output.
    fn finish(self) -> Result<Self::Output, MathwrightError>;
}

/// Transforms a glyph outline from font `em` into target pixel units with y pointing up.
pub fn transform_glyph_outline(
    outline: &[PathCmd],
    item: &GlyphItem,
    px_per_em: f64,
) -> Vec<PathCmd> {
    let map_x = |x: f64| (item.x + x * item.size) * px_per_em;
    let map_y = |y: f64| (item.y + y * item.size) * px_per_em;
    outline
        .iter()
        .map(|cmd| match *cmd {
            PathCmd::M(x, y) => PathCmd::M(map_x(x), map_y(y)),
            PathCmd::L(x, y) => PathCmd::L(map_x(x), map_y(y)),
            PathCmd::Q(v) => PathCmd::Q([map_x(v[0]), map_y(v[1]), map_x(v[2]), map_y(v[3])]),
            PathCmd::C(v) => PathCmd::C([
                map_x(v[0]),
                map_y(v[1]),
                map_x(v[2]),
                map_y(v[3]),
                map_x(v[4]),
                map_y(v[5]),
            ]),
            PathCmd::Z => PathCmd::Z,
        })
        .collect()
}

/// Validates the scene and dispatches every primitive to `backend`.
pub fn render_scene<B: RenderBackend>(
    scene: &Scene,
    fonts: &FontSet,
    mut backend: B,
    opts: &RenderOptions,
) -> Result<B::Output, MathwrightError> {
    scene
        .validate()
        .map_err(|error| MathwrightError::scene(error.message().to_string()))?;
    if !(opts.px_per_em.is_finite() && opts.px_per_em > 0.0) {
        return Err(MathwrightError::render(format!(
            "px_per_em must be finite and positive, got {}",
            opts.px_per_em
        )));
    }
    validate_viewport(opts.viewport)?;
    for item in &scene.items {
        if let SceneItem::Glyph(glyph) = item
            && !fonts.has_glyph(glyph.font, glyph.glyph)
        {
            return Err(MathwrightError::render(format!(
                "glyph {} is out of range for font {} (num glyphs {})",
                glyph.glyph,
                glyph.font,
                fonts.num_glyphs_of(glyph.font).unwrap_or(0)
            )));
        }
    }
    backend.begin(scene, opts);
    for item in &scene.items {
        match item {
            SceneItem::Glyph(glyph) => {
                let outline = fonts.outline(glyph.font, glyph.glyph);
                let empty: Vec<PathCmd> = Vec::new();
                let source: &[PathCmd] = match &outline {
                    Some(arc) => arc.as_ref(),
                    None => &empty,
                };
                let transformed = transform_glyph_outline(source, glyph, opts.px_per_em);
                backend.glyph(glyph, &transformed);
            }
            SceneItem::Rule(rule) => backend.rule(rule),
            SceneItem::Path(path) => backend.path(path),
        }
    }
    backend.finish()
}
