//! RenderBackend driver for Mathwright Scene v1.
//!
//! The driver resolves glyph outlines through the [`FontSet`], applies the `em` to pixel
//! transform (including glyph scale and the y-up to backend coordinate system convention is
//! left to backends), validates glyph ids and dispatches primitives to a [`RenderBackend`].

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use mathwright_font::{FontSet, MathwrightError};
use mathwright_scene::{Color, GlyphItem, PathCmd, PathItem, RuleItem, Scene, SceneItem};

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

/// Options passed to every backend.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOptions {
    /// Scale in device pixels per `em`.
    pub px_per_em: f64,
    /// Color substituted for items whose explicit color is `None`.
    pub default_color: Color,
    /// Optional clip rectangle in `em`.
    pub viewport: Option<Rect>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            px_per_em: 1.0,
            default_color: Color::BLACK,
            viewport: None,
        }
    }
}

/// A rendering backend for Scene v1.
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
                    None if glyph.glyph == 0 => &empty,
                    None => {
                        return Err(MathwrightError::render(format!(
                            "font {} has no outline for glyph {}",
                            glyph.font, glyph.glyph
                        )));
                    }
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
