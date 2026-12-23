//! Scene to path draw commands conversion for Canvas, Path2D and ArkUI hosts.
//!
//! Coordinates are in device pixels with x growing right and y growing down from the top left corner of the canvas, matching HTML Canvas, OHOS Path2D and SVG user space.

use mathwright_font::{FontSet, MathwrightError};
use mathwright_scene::{Color, PathCmd, Scene, SceneItem};

use crate::{RenderOptions, transform_glyph_outline};

/// One draw command with an SVG-compatible path string.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct DrawCommand {
    /// Path data string (`M`, `L`, `Q`, `C`, `Z` commands).
    pub d: String,
    /// Fill color as CSS hex, `None` for unfilled paths.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub fill: Option<String>,
    /// Stroke color as CSS hex.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub stroke: Option<String>,
    /// Stroke width in pixels.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub stroke_width: Option<f64>,
}

/// All draw commands for a rendered scene.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct DrawCommands {
    /// Stable draw command schema identifier.
    pub schema_version: String,
    /// Canvas width in pixels.
    pub width: f64,
    /// Canvas height in pixels.
    pub height: f64,
    /// Scale in device pixels per `em`.
    pub px_per_em: f64,
    /// Baseline offset from the canvas top in pixels.
    pub ascent: f64,
    /// Descent below the baseline in pixels.
    pub descent: f64,
    /// Commands in paint order.
    pub items: Vec<DrawCommand>,
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let mut text = format!("{value:.3}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" || text.is_empty() {
        "0".to_string()
    } else {
        text
    }
}

fn map_cmds(cmds: &[PathCmd], map: impl Fn(f64, f64) -> (f64, f64)) -> Vec<PathCmd> {
    cmds.iter()
        .map(|cmd| match *cmd {
            PathCmd::M(x, y) => {
                let (x, y) = map(x, y);
                PathCmd::M(x, y)
            }
            PathCmd::L(x, y) => {
                let (x, y) = map(x, y);
                PathCmd::L(x, y)
            }
            PathCmd::Q(v) => {
                let (cx, cy) = map(v[0], v[1]);
                let (x, y) = map(v[2], v[3]);
                PathCmd::Q([cx, cy, x, y])
            }
            PathCmd::C(v) => {
                let (c1x, c1y) = map(v[0], v[1]);
                let (c2x, c2y) = map(v[2], v[3]);
                let (x, y) = map(v[4], v[5]);
                PathCmd::C([c1x, c1y, c2x, c2y, x, y])
            }
            PathCmd::Z => PathCmd::Z,
        })
        .collect()
}

fn path_string(cmds: &[PathCmd]) -> String {
    let mut out = String::new();
    for cmd in cmds {
        if !out.is_empty() {
            out.push(' ');
        }
        match *cmd {
            PathCmd::M(x, y) => {
                out.push_str(&format!("M{} {}", format_number(x), format_number(y)));
            }
            PathCmd::L(x, y) => {
                out.push_str(&format!("L{} {}", format_number(x), format_number(y)));
            }
            PathCmd::Q(v) => {
                out.push_str(&format!(
                    "Q{} {} {} {}",
                    format_number(v[0]),
                    format_number(v[1]),
                    format_number(v[2]),
                    format_number(v[3])
                ));
            }
            PathCmd::C(v) => {
                out.push_str(&format!(
                    "C{} {} {} {} {} {}",
                    format_number(v[0]),
                    format_number(v[1]),
                    format_number(v[2]),
                    format_number(v[3]),
                    format_number(v[4]),
                    format_number(v[5])
                ));
            }
            PathCmd::Z => out.push('Z'),
        }
    }
    out
}

/// Converts a Scene into pixel-space draw commands.
pub fn scene_to_commands(
    scene: &Scene,
    fonts: &FontSet,
    opts: &RenderOptions,
) -> Result<DrawCommands, MathwrightError> {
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
                "glyph {} is out of range for font {}",
                glyph.glyph, glyph.font
            )));
        }
    }
    let px_per_em = opts.px_per_em;
    let (width, height, x_origin_px, top_px) = match opts.viewport {
        Some(viewport) => (
            viewport.width * px_per_em,
            viewport.height * px_per_em,
            viewport.x * px_per_em,
            (viewport.y + viewport.height) * px_per_em,
        ),
        None => (
            scene.width * px_per_em,
            (scene.ascent + scene.descent) * px_per_em,
            0.0,
            scene.ascent * px_per_em,
        ),
    };
    let mut items = Vec::with_capacity(scene.items.len());
    for item in &scene.items {
        match item {
            SceneItem::Glyph(glyph) => {
                let outline = fonts.outline(glyph.font, glyph.glyph);
                let Some(outline) = outline else {
                    continue;
                };
                let transformed = transform_glyph_outline(&outline, glyph, px_per_em);
                let flipped = map_cmds(&transformed, |x, y| (x - x_origin_px, top_px - y));
                let d = path_string(&flipped);
                if d.is_empty() {
                    continue;
                }
                let color = glyph.color.unwrap_or(opts.default_color);
                items.push(DrawCommand {
                    d,
                    fill: Some(color.to_css_hex()),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Rule(rule) => {
                let x0 = rule.x * px_per_em - x_origin_px;
                let x1 = (rule.x + rule.width) * px_per_em - x_origin_px;
                let top = top_px - rule.y_top * px_per_em;
                let bottom = top_px - (rule.y_top - rule.thickness) * px_per_em;
                let cmds = vec![
                    PathCmd::M(x0, top),
                    PathCmd::L(x1, top),
                    PathCmd::L(x1, bottom),
                    PathCmd::L(x0, bottom),
                    PathCmd::Z,
                ];
                let color = rule.color.unwrap_or(opts.default_color);
                items.push(DrawCommand {
                    d: path_string(&cmds),
                    fill: Some(color.to_css_hex()),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Path(path) => {
                if path.fill.is_none() && path.stroke.is_none() {
                    continue;
                }
                let cmds = map_cmds(&path.cmds, |x, y| {
                    (x * px_per_em - x_origin_px, top_px - y * px_per_em)
                });
                let d = path_string(&cmds);
                if d.is_empty() {
                    continue;
                }
                let fill: Option<String> = path.fill.map(|color: Color| color.to_css_hex());
                let (stroke, stroke_width) = match path.stroke {
                    Some(style) => (
                        Some(style.color.unwrap_or(opts.default_color).to_css_hex()),
                        Some(style.width * px_per_em),
                    ),
                    None => (None, None),
                };
                items.push(DrawCommand {
                    d,
                    fill,
                    stroke,
                    stroke_width,
                });
            }
        }
    }
    Ok(DrawCommands {
        schema_version: "draw-commands/1".to_string(),
        width,
        height,
        px_per_em,
        ascent: scene.ascent * px_per_em,
        descent: scene.descent * px_per_em,
        items,
    })
}
