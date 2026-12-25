//! Scene to path draw commands conversion for Canvas, Path2D and ArkUI hosts.
//!
//! Coordinates grow right and down from the top-left corner of the output canvas.
//! In `px` mode they are device pixels at `px_per_em`; in `em` mode they are root `em` units that the host scales with its own transform.
//! The baseline always sits at `y = ascent`.

pub use mathwright_contract::DRAW_COMMANDS_SCHEMA_VERSION;
use mathwright_font::{FontSet, MathwrightError};
use mathwright_scene::{Color, PathCmd, PathItem, RuleItem, Scene, SceneItem};

use crate::{ColorMode, Rect, RenderOptions, transform_glyph_outline, validate_viewport};

/// Output unit for draw commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DrawUnits {
    /// Device pixels at `px_per_em`.
    #[default]
    Px,
    /// Root `em` units independent of host scale.
    Em,
}

impl DrawUnits {
    /// Stable wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            DrawUnits::Px => "px",
            DrawUnits::Em => "em",
        }
    }
}

/// Color resolution mode for draw commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DrawPaint {
    /// Resolve default colors to explicit CSS hex values.
    #[default]
    Resolved,
    /// Emit `currentColor` for items that used the default color.
    Theme,
}

impl DrawPaint {
    /// Stable wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            DrawPaint::Resolved => "resolved",
            DrawPaint::Theme => "theme",
        }
    }
}

/// Options for one draw-command conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawOptions {
    /// Scale in pixels per `em`; ignored in `em` mode.
    pub px_per_em: f64,
    /// Default ink color for `resolved` paint mode.
    pub default_color: Color,
    /// Output coordinate units.
    pub units: DrawUnits,
    /// Paint resolution mode.
    pub paint: DrawPaint,
    /// Optional viewport in `em` scene coordinates.
    pub viewport: Option<Rect>,
    /// Drop items whose bounds do not intersect the viewport.
    pub cull: bool,
    /// Maximum digits after the decimal point, capped at six.
    pub precision_digits: u8,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            px_per_em: 1.0,
            default_color: Color::BLACK,
            units: DrawUnits::Px,
            paint: DrawPaint::Resolved,
            viewport: None,
            cull: false,
            precision_digits: 6,
        }
    }
}

impl DrawOptions {
    /// Builds default pixel-mode options from shared render options.
    pub fn from_render_options(options: &RenderOptions) -> Self {
        Self {
            px_per_em: options.px_per_em,
            default_color: options.default_color,
            paint: match options.color_mode {
                ColorMode::Resolved => DrawPaint::Resolved,
                ColorMode::CurrentColor => DrawPaint::Theme,
            },
            viewport: options.viewport,
            ..Self::default()
        }
    }
}

/// One draw command with an SVG-compatible path string.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawCommand {
    /// Path data string (`M`, `L`, `Q`, `C`, `Z` commands).
    pub d: String,
    /// Fill color as CSS hex or `currentColor`.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub fill: Option<String>,
    /// Stroke color as CSS hex or `currentColor`.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub stroke: Option<String>,
    /// Stroke width in output units.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub stroke_width: Option<f64>,
}

/// All draw commands for a rendered scene.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DrawCommands {
    /// Stable draw command schema identifier.
    pub schema_version: String,
    /// Coordinate unit.
    pub units: DrawUnits,
    /// Paint resolution mode.
    pub paint: DrawPaint,
    /// Pixel scale; absent in `em` mode.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub px_per_em: Option<f64>,
    /// Canvas width in output units.
    pub width: f64,
    /// Canvas height in output units.
    pub height: f64,
    /// Baseline offset from the canvas top in output units.
    pub ascent: f64,
    /// Canvas bottom minus baseline in output units.
    pub descent: f64,
    /// Commands in paint order.
    pub items: Vec<DrawCommand>,
}

fn format_number(value: f64, precision_digits: u8) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let precision = usize::from(precision_digits.min(6));
    let mut text = format!("{value:.precision$}");
    if precision > 0 {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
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

fn path_string(cmds: &[PathCmd], precision_digits: u8) -> String {
    let mut out = String::new();
    for cmd in cmds {
        if !out.is_empty() {
            out.push(' ');
        }
        match *cmd {
            PathCmd::M(x, y) => {
                out.push_str(&format!(
                    "M{} {}",
                    format_number(x, precision_digits),
                    format_number(y, precision_digits)
                ));
            }
            PathCmd::L(x, y) => {
                out.push_str(&format!(
                    "L{} {}",
                    format_number(x, precision_digits),
                    format_number(y, precision_digits)
                ));
            }
            PathCmd::Q(v) => {
                out.push_str(&format!(
                    "Q{} {} {} {}",
                    format_number(v[0], precision_digits),
                    format_number(v[1], precision_digits),
                    format_number(v[2], precision_digits),
                    format_number(v[3], precision_digits)
                ));
            }
            PathCmd::C(v) => {
                out.push_str(&format!(
                    "C{} {} {} {} {} {}",
                    format_number(v[0], precision_digits),
                    format_number(v[1], precision_digits),
                    format_number(v[2], precision_digits),
                    format_number(v[3], precision_digits),
                    format_number(v[4], precision_digits),
                    format_number(v[5], precision_digits)
                ));
            }
            PathCmd::Z => out.push('Z'),
        }
    }
    out
}

fn path_bounds(path: &PathItem) -> Option<Rect> {
    let mut points = Vec::new();
    for cmd in &path.cmds {
        match *cmd {
            PathCmd::M(x, y) | PathCmd::L(x, y) => points.push((x, y)),
            PathCmd::Q(v) => {
                points.push((v[0], v[1]));
                points.push((v[2], v[3]));
            }
            PathCmd::C(v) => {
                points.push((v[0], v[1]));
                points.push((v[2], v[3]));
                points.push((v[4], v[5]));
            }
            PathCmd::Z => {}
        }
    }
    if points.is_empty() {
        return None;
    }
    let mut left = f64::INFINITY;
    let mut right = f64::NEG_INFINITY;
    let mut bottom = f64::INFINITY;
    let mut top = f64::NEG_INFINITY;
    for (x, y) in points {
        left = left.min(x);
        right = right.max(x);
        bottom = bottom.min(y);
        top = top.max(y);
    }
    let half_stroke = path
        .stroke
        .as_ref()
        .map(|stroke| stroke.width.max(0.0) / 2.0)
        .unwrap_or(0.0);
    Some(Rect {
        x: left - half_stroke,
        y: bottom - half_stroke,
        width: (right - left) + 2.0 * half_stroke,
        height: (top - bottom) + 2.0 * half_stroke,
    })
}

fn rule_bounds(rule: &RuleItem) -> Rect {
    Rect {
        x: rule.x,
        y: rule.y_top - rule.thickness,
        width: rule.width,
        height: rule.thickness,
    }
}

fn glyph_bounds(glyph: &mathwright_scene::GlyphItem, fonts: &FontSet) -> Option<Rect> {
    let metrics = fonts.metrics(glyph.font, glyph.glyph)?;
    let ink = metrics.ink?;
    let left = glyph.x + ink.left * glyph.size;
    let right = glyph.x + ink.right * glyph.size;
    let bottom = glyph.y + ink.bottom * glyph.size;
    let top = glyph.y + ink.top * glyph.size;
    Some(Rect {
        x: left,
        y: bottom,
        width: right - left,
        height: top - bottom,
    })
}

fn item_bounds_em(item: &SceneItem, fonts: &FontSet) -> Option<Rect> {
    match item {
        SceneItem::Glyph(glyph) => glyph_bounds(glyph, fonts),
        SceneItem::Rule(rule) => Some(rule_bounds(rule)),
        SceneItem::Path(path) => path_bounds(path),
    }
}

/// Converts a Scene into draw commands using legacy render options.
pub fn scene_to_commands(
    scene: &Scene,
    fonts: &FontSet,
    opts: &RenderOptions,
) -> Result<DrawCommands, MathwrightError> {
    let draw = DrawOptions::from_render_options(opts);
    scene_to_commands_with_options(scene, fonts, &draw)
}

/// Converts a Scene into draw commands with explicit units, paint, viewport and precision options.
pub fn scene_to_commands_with_options(
    scene: &Scene,
    fonts: &FontSet,
    opts: &DrawOptions,
) -> Result<DrawCommands, MathwrightError> {
    scene
        .validate()
        .map_err(|error| MathwrightError::scene(error.message().to_string()))?;
    validate_viewport(opts.viewport)?;
    let scale = match opts.units {
        DrawUnits::Px => {
            if !(opts.px_per_em.is_finite() && opts.px_per_em > 0.0) {
                return Err(MathwrightError::invalid_argument(format!(
                    "px_per_em must be finite and positive, got {}",
                    opts.px_per_em
                )));
            }
            opts.px_per_em
        }
        DrawUnits::Em => 1.0,
    };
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
    let (width, height, x_origin, top) = match opts.viewport {
        Some(viewport) => (
            viewport.width * scale,
            viewport.height * scale,
            viewport.x * scale,
            (viewport.y + viewport.height) * scale,
        ),
        None => (
            scene.width * scale,
            (scene.ascent + scene.descent) * scale,
            0.0,
            scene.ascent * scale,
        ),
    };
    let ascent = top;
    let descent = height - top;
    let default_paint = || match opts.paint {
        DrawPaint::Resolved => opts.default_color.to_css_hex(),
        DrawPaint::Theme => "currentColor".to_string(),
    };
    let mut items = Vec::with_capacity(scene.items.len());
    for item in &scene.items {
        if opts.cull
            && let Some(viewport) = opts.viewport
            && let Some(bounds) = item_bounds_em(item, fonts)
            && !bounds.intersects(viewport)
        {
            continue;
        }
        match item {
            SceneItem::Glyph(glyph) => {
                let outline = fonts.outline(glyph.font, glyph.glyph);
                let Some(outline) = outline else {
                    continue;
                };
                let transformed = transform_glyph_outline(&outline, glyph, scale);
                let flipped = map_cmds(&transformed, |x, y| (x - x_origin, top - y));
                let d = path_string(&flipped, opts.precision_digits);
                if d.is_empty() {
                    continue;
                }
                let fill = match glyph.color {
                    Some(color) => color.to_css_hex(),
                    None => default_paint(),
                };
                items.push(DrawCommand {
                    d,
                    fill: Some(fill),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Rule(rule) => {
                let x0 = rule.x * scale - x_origin;
                let x1 = (rule.x + rule.width) * scale - x_origin;
                let rule_top = top - rule.y_top * scale;
                let rule_bottom = top - (rule.y_top - rule.thickness) * scale;
                let cmds = vec![
                    PathCmd::M(x0, rule_top),
                    PathCmd::L(x1, rule_top),
                    PathCmd::L(x1, rule_bottom),
                    PathCmd::L(x0, rule_bottom),
                    PathCmd::Z,
                ];
                let fill = match rule.color {
                    Some(color) => color.to_css_hex(),
                    None => default_paint(),
                };
                items.push(DrawCommand {
                    d: path_string(&cmds, opts.precision_digits),
                    fill: Some(fill),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Path(path) => {
                if path.fill.is_none() && path.stroke.is_none() {
                    continue;
                }
                let cmds = map_cmds(&path.cmds, |x, y| (x * scale - x_origin, top - y * scale));
                let d = path_string(&cmds, opts.precision_digits);
                if d.is_empty() {
                    continue;
                }
                let fill = path.fill.map(|color| color.to_css_hex());
                let (stroke, stroke_width) = match path.stroke {
                    Some(style) => {
                        let color = match style.color {
                            Some(color) => color.to_css_hex(),
                            None => default_paint(),
                        };
                        (Some(color), Some(style.width * scale))
                    }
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
        schema_version: DRAW_COMMANDS_SCHEMA_VERSION.to_string(),
        units: opts.units,
        paint: opts.paint,
        px_per_em: match opts.units {
            DrawUnits::Px => Some(opts.px_per_em),
            DrawUnits::Em => None,
        },
        width,
        height,
        ascent,
        descent,
        items,
    })
}
