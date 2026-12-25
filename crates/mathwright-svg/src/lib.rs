//! Self-contained SVG backend for Mathwright.
//!
//! Output uses only `<path>`, `<rect>`, `<title>` and plain attributes.
//! No `<text>`, `@font-face`, CSS or external references are emitted, so the SVG renders identically in browsers, `<img>` tags and standalone SVG viewers.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use mathwright_font::MathwrightError;
use mathwright_render::{ColorMode, RenderBackend, RenderOptions};
use mathwright_scene::{Color, GlyphItem, PathCmd, PathItem, RuleItem, Scene};

/// SVG output mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SvgMode {
    /// Every glyph is emitted as a filled `<path>`.
    #[default]
    PathOnly,
}

/// SVG backend options.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgOptions {
    /// Decimal digits after the point for coordinates in pixels.
    pub precision_digits: u8,
    /// Include `<title>` with the original TeX source when available.
    pub include_title_tex: bool,
    /// Emit `role="img"` and `aria-label` attributes.
    pub role_img_aria: bool,
    /// Optional background rectangle color.
    pub background: Option<Color>,
    /// Color resolution mode; SVG defaults to theme-aware `currentColor`.
    pub color_mode: ColorMode,
    /// Output mode.
    pub mode: SvgMode,
}

impl Default for SvgOptions {
    fn default() -> Self {
        Self {
            precision_digits: 3,
            include_title_tex: true,
            role_img_aria: true,
            background: None,
            color_mode: ColorMode::CurrentColor,
            mode: SvgMode::PathOnly,
        }
    }
}

/// Self-contained SVG backend.
pub struct SvgBackend {
    options: SvgOptions,
    out: String,
    ascent_px: f64,
    x_origin_px: f64,
    inherited_opts: RenderOptions,
}

impl SvgBackend {
    /// Creates a new SVG backend with the given options.
    pub fn new(options: SvgOptions) -> Self {
        Self {
            options,
            out: String::new(),
            ascent_px: 0.0,
            x_origin_px: 0.0,
            inherited_opts: RenderOptions::default(),
        }
    }

    fn precision(&self) -> usize {
        usize::from(self.options.precision_digits.min(6))
    }

    fn fmt(&self, value: f64) -> String {
        let precision = self.precision();
        if !value.is_finite() {
            return "0".to_string();
        }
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

    fn fill_color(&self, explicit: Option<Color>) -> String {
        match explicit {
            Some(color) => color.to_css_hex(),
            None => match self.options.color_mode {
                ColorMode::CurrentColor => "currentColor".to_string(),
                ColorMode::Resolved => self.inherited_opts.default_color.to_css_hex(),
            },
        }
    }

    fn path_d(&self, cmds: &[PathCmd], transform: impl Fn(f64, f64) -> (f64, f64)) -> String {
        let mut d = String::new();
        for cmd in cmds {
            if !d.is_empty() {
                d.push(' ');
            }
            match *cmd {
                PathCmd::M(x, y) => {
                    let (x, y) = transform(x, y);
                    d.push_str(&format!("M{} {}", self.fmt(x), self.fmt(y)));
                }
                PathCmd::L(x, y) => {
                    let (x, y) = transform(x, y);
                    d.push_str(&format!("L{} {}", self.fmt(x), self.fmt(y)));
                }
                PathCmd::Q(v) => {
                    let (cx, cy) = transform(v[0], v[1]);
                    let (x, y) = transform(v[2], v[3]);
                    d.push_str(&format!(
                        "Q{} {} {} {}",
                        self.fmt(cx),
                        self.fmt(cy),
                        self.fmt(x),
                        self.fmt(y)
                    ));
                }
                PathCmd::C(v) => {
                    let (c1x, c1y) = transform(v[0], v[1]);
                    let (c2x, c2y) = transform(v[2], v[3]);
                    let (x, y) = transform(v[4], v[5]);
                    d.push_str(&format!(
                        "C{} {} {} {} {} {}",
                        self.fmt(c1x),
                        self.fmt(c1y),
                        self.fmt(c2x),
                        self.fmt(c2y),
                        self.fmt(x),
                        self.fmt(y)
                    ));
                }
                PathCmd::Z => d.push('Z'),
            }
        }
        d
    }
}

fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

impl RenderBackend for SvgBackend {
    type Output = String;

    fn begin(&mut self, scene: &Scene, opts: &RenderOptions) {
        self.inherited_opts = opts.clone();
        let px_per_em = opts.px_per_em;
        let (width_px, height_px, x_origin_px, top_px) = match opts.viewport {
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
        self.x_origin_px = x_origin_px;
        self.ascent_px = top_px;
        let width_text = self.fmt(width_px);
        let height_text = self.fmt(height_px);
        let tex = scene
            .groups
            .first()
            .and_then(|group| group.tex.as_deref())
            .filter(|value| !value.is_empty());
        self.out.clear();
        self.out.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width_text}\" height=\"{height_text}\" viewBox=\"0 0 {width_text} {height_text}\""
        ));
        if self.options.role_img_aria {
            self.out.push_str(" role=\"img\"");
            if let Some(tex) = tex {
                self.out
                    .push_str(&format!(" aria-label=\"{}\"", escape_xml(tex)));
            }
        }
        self.out.push_str(">\n");
        if self.options.include_title_tex
            && let Some(tex) = tex
        {
            self.out
                .push_str(&format!("<title>{}</title>\n", escape_xml(tex)));
        }
        if let Some(background) = self.options.background {
            self.out.push_str(&format!(
                "<rect x=\"0\" y=\"0\" width=\"{width_text}\" height=\"{height_text}\" fill=\"{}\"/>\n",
                background.to_css_hex()
            ));
        }
    }

    fn glyph(&mut self, item: &GlyphItem, outline: &[PathCmd]) {
        if outline.is_empty() {
            return;
        }
        let ascent_px = self.ascent_px;
        let x_origin_px = self.x_origin_px;
        let d = self.path_d(outline, |x, y| (x - x_origin_px, ascent_px - y));
        let fill = self.fill_color(item.color);
        self.out
            .push_str(&format!("<path d=\"{d}\" fill=\"{fill}\"/>\n"));
    }

    fn rule(&mut self, item: &RuleItem) {
        let px_per_em = self.inherited_opts.px_per_em;
        let x = item.x * px_per_em - self.x_origin_px;
        let top = item.y_top * px_per_em;
        let height = item.thickness * px_per_em;
        let width = item.width * px_per_em;
        let y = self.ascent_px - top;
        let fill = self.fill_color(item.color);
        self.out.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"/>\n",
            self.fmt(x),
            self.fmt(y),
            self.fmt(width),
            self.fmt(height)
        ));
    }

    fn path(&mut self, item: &PathItem) {
        if item.fill.is_none() && item.stroke.is_none() {
            return;
        }
        let px_per_em = self.inherited_opts.px_per_em;
        let ascent_px = self.ascent_px;
        let x_origin_px = self.x_origin_px;
        let d = self.path_d(&item.cmds, |x, y| {
            (x * px_per_em - x_origin_px, ascent_px - y * px_per_em)
        });
        if d.is_empty() {
            return;
        }
        let fill = match item.fill {
            Some(color) => color.to_css_hex(),
            None => "none".to_string(),
        };
        let mut attrs = format!(" d=\"{d}\" fill=\"{fill}\"");
        if let Some(stroke) = item.stroke {
            attrs.push_str(&format!(
                " stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"",
                self.fill_color(stroke.color),
                self.fmt(stroke.width * px_per_em)
            ));
        }
        self.out.push_str(&format!("<path{attrs}/>\n"));
    }

    fn finish(mut self) -> Result<Self::Output, MathwrightError> {
        self.out.push_str("</svg>\n");
        Ok(self.out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathwright_render::{Rect, render_scene};
    use mathwright_scene::{GroupKind, SCENE_FORMAT_VERSION, SceneGroup, SceneItem, Stroke};
    use std::sync::Arc;

    fn base_scene(items: Vec<SceneItem>) -> Scene {
        Scene {
            version: SCENE_FORMAT_VERSION,
            width: 2.0,
            ascent: 1.0,
            descent: 0.5,
            groups: vec![SceneGroup {
                range: 0..items.len(),
                kind: GroupKind::Row,
                tex: Some(Arc::from(r"\frac{a}{b}")),
            }],
            items,
            text_runs: Vec::new(),
        }
    }

    fn render_with(scene: &Scene, options: SvgOptions, opts: RenderOptions) -> String {
        let fonts = mathwright_font::FontSet::new();
        render_scene(scene, &fonts, SvgBackend::new(options), &opts).unwrap()
    }

    fn render(scene: &Scene, options: SvgOptions) -> String {
        render_with(
            scene,
            options,
            RenderOptions {
                px_per_em: 10.0,
                default_color: Color::rgb(0x11, 0x22, 0x33),
                viewport: None,
                color_mode: ColorMode::Resolved,
            },
        )
    }

    #[test]
    fn emits_self_contained_svg_with_title_and_aria() {
        let scene = base_scene(vec![]);
        let svg = render(&scene, SvgOptions::default());
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("viewBox=\"0 0 20 15\""));
        assert!(svg.contains("role=\"img\""));
        assert!(svg.contains("aria-label=\"\\frac{a}{b}\""));
        assert!(svg.contains("<title>\\frac{a}{b}</title>"));
        assert!(!svg.contains("<text"));
        assert!(!svg.contains("@font-face"));
        assert!(!svg.contains("href"));
        assert!(svg.ends_with("</svg>\n"));
    }

    #[test]
    fn escapes_title_and_aria() {
        let mut scene = base_scene(vec![]);
        scene.groups[0].tex = Some(Arc::from("a < b & \"c\""));
        let svg = render(&scene, SvgOptions::default());
        assert!(svg.contains("aria-label=\"a &lt; b &amp; &quot;c&quot;\""));
        assert!(svg.contains("<title>a &lt; b &amp; &quot;c&quot;</title>"));
    }

    #[test]
    fn renders_rule_and_path_in_flipped_coordinates() {
        let scene = base_scene(vec![
            SceneItem::Rule(RuleItem {
                x: 0.5,
                y_top: 0.5,
                width: 1.0,
                thickness: 0.1,
                color: None,
            }),
            SceneItem::Path(PathItem {
                cmds: vec![
                    PathCmd::M(0.0, 0.0),
                    PathCmd::L(1.0, 1.0),
                    PathCmd::Q([0.2, 0.2, 0.5, 0.5]),
                    PathCmd::C([0.1, 0.2, 0.3, 0.4, 0.5, 0.6]),
                    PathCmd::Z,
                ],
                fill: None,
                stroke: Some(Stroke {
                    width: 0.1,
                    color: Some(Color::rgb(0xAA, 0x00, 0x00)),
                }),
            }),
        ]);
        let svg = render(&scene, SvgOptions::default());
        assert!(
            svg.contains("<rect x=\"5\" y=\"5\" width=\"10\" height=\"1\" fill=\"currentColor\"/>")
        );
        assert!(svg.contains("fill=\"none\""));
        assert!(svg.contains("stroke=\"#aa0000\""));
        assert!(svg.contains("stroke-width=\"1\""));
        assert!(svg.contains("stroke-linecap=\"round\""));
        assert!(svg.contains("M0 10 L10 0"));
        assert!(svg.contains("Q2 8 5 5"));
        assert!(svg.contains("Z"));
    }

    #[test]
    fn default_uses_current_color_and_resolved_uses_default_color() {
        let scene = base_scene(vec![
            SceneItem::Rule(RuleItem {
                x: 0.0,
                y_top: 0.5,
                width: 1.0,
                thickness: 0.1,
                color: None,
            }),
            SceneItem::Path(PathItem {
                cmds: vec![PathCmd::M(0.0, 0.0), PathCmd::L(1.0, 1.0)],
                fill: None,
                stroke: Some(Stroke {
                    width: 0.1,
                    color: None,
                }),
            }),
            SceneItem::Path(PathItem {
                cmds: vec![PathCmd::M(0.0, 0.0), PathCmd::L(1.0, 0.0)],
                fill: None,
                stroke: Some(Stroke {
                    width: 0.1,
                    color: Some(Color::rgb(0x00, 0xFF, 0x00)),
                }),
            }),
        ]);
        let inherited = render(&scene, SvgOptions::default());
        assert!(inherited.contains("fill=\"currentColor\""));
        assert_eq!(inherited.matches("stroke=\"currentColor\"").count(), 1);
        assert!(inherited.contains("stroke=\"#00ff00\""));

        let resolved = render(
            &scene,
            SvgOptions {
                color_mode: ColorMode::Resolved,
                ..SvgOptions::default()
            },
        );
        assert!(resolved.contains("fill=\"#112233\""));
        assert_eq!(resolved.matches("stroke=\"#112233\"").count(), 1);
        assert!(resolved.contains("stroke=\"#00ff00\""));
        assert!(!resolved.contains("currentColor"));
    }

    #[test]
    fn background_precision_and_color_options() {
        let scene = base_scene(vec![SceneItem::Rule(RuleItem {
            x: 0.1234,
            y_top: 0.5,
            width: 1.0,
            thickness: 0.05,
            color: Some(Color::rgb(0x00, 0x80, 0x00)),
        })]);
        let options = SvgOptions {
            precision_digits: 2,
            include_title_tex: false,
            role_img_aria: false,
            background: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
            color_mode: ColorMode::Resolved,
            mode: SvgMode::PathOnly,
        };
        let svg = render(&scene, options);
        assert!(!svg.contains("<title>"));
        assert!(!svg.contains("role=\"img\""));
        assert!(!svg.contains("width=\"0\" height=\"15\" fill=\"#ffffff\""));
        assert!(
            svg.contains("<rect x=\"0\" y=\"0\" width=\"20\" height=\"15\" fill=\"#ffffff\"/>")
        );
        assert!(svg.contains("x=\"1.23\""));
        assert!(svg.contains("fill=\"#008000\""));
    }

    #[test]
    fn viewport_sets_output_size_translates_geometry_and_clips_to_viewbox() {
        let scene = base_scene(vec![
            SceneItem::Rule(RuleItem {
                x: 0.5,
                y_top: 0.5,
                width: 1.0,
                thickness: 0.1,
                color: None,
            }),
            SceneItem::Rule(RuleItem {
                x: 1.5,
                y_top: 0.2,
                width: 0.5,
                thickness: 0.1,
                color: None,
            }),
        ]);
        let svg = render_with(
            &scene,
            SvgOptions {
                background: Some(Color::rgb(0xFF, 0xFF, 0xFF)),
                ..SvgOptions::default()
            },
            RenderOptions {
                px_per_em: 10.0,
                default_color: Color::rgb(0x11, 0x22, 0x33),
                viewport: Some(Rect {
                    x: 0.25,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0,
                }),
                color_mode: ColorMode::Resolved,
            },
        );
        assert!(svg.contains("width=\"10\" height=\"10\" viewBox=\"0 0 10 10\""));
        assert!(
            svg.contains("<rect x=\"0\" y=\"0\" width=\"10\" height=\"10\" fill=\"#ffffff\"/>")
        );
        assert!(
            svg.contains(
                "<rect x=\"2.5\" y=\"5\" width=\"10\" height=\"1\" fill=\"currentColor\"/>"
            )
        );
        // Geometry outside the viewport stays in the document and is clipped by the root viewBox.
        assert!(
            svg.contains(
                "<rect x=\"12.5\" y=\"8\" width=\"5\" height=\"1\" fill=\"currentColor\"/>"
            )
        );

        let negative = render_with(
            &scene,
            SvgOptions::default(),
            RenderOptions {
                px_per_em: 10.0,
                default_color: Color::rgb(0x11, 0x22, 0x33),
                viewport: Some(Rect {
                    x: -0.25,
                    y: -0.5,
                    width: 1.0,
                    height: 1.0,
                }),
                color_mode: ColorMode::Resolved,
            },
        );
        assert!(negative.contains("width=\"10\" height=\"10\" viewBox=\"0 0 10 10\""));
        assert!(
            negative.contains(
                "<rect x=\"7.5\" y=\"0\" width=\"10\" height=\"1\" fill=\"currentColor\"/>"
            )
        );
    }

    #[test]
    fn glyph_is_emitted_as_path_from_font_outline() {
        let path: std::path::PathBuf = [
            env!("CARGO_MANIFEST_DIR"),
            "..",
            "..",
            "fonts",
            "latinmodern-math.otf",
        ]
        .iter()
        .collect();
        let data: Arc<[u8]> = Arc::from(std::fs::read(path).unwrap());
        let mut fonts = mathwright_font::FontSet::new();
        let id = fonts.register_math_font("lm", data).unwrap();
        fonts.set_default_math_font(id).unwrap();
        let glyph = fonts
            .default_math()
            .unwrap()
            .glyph_for_code_point('x' as u32)
            .unwrap();
        let scene = base_scene(vec![SceneItem::Glyph(GlyphItem {
            font: id,
            glyph: glyph.glyph,
            x: 0.25,
            y: 0.0,
            size: 1.0,
            color: Some(Color::rgb(0x01, 0x02, 0x03)),
        })]);
        let opts = RenderOptions {
            px_per_em: 20.0,
            default_color: Color::BLACK,
            viewport: Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            }),
            color_mode: ColorMode::Resolved,
        };
        let svg = render_scene(
            &scene,
            &fonts,
            SvgBackend::new(SvgOptions::default()),
            &opts,
        )
        .unwrap();
        assert!(svg.contains("<path d=\"M"));
        assert!(svg.contains("fill=\"#010203\""));
        assert!(!svg.contains("<text"));
    }

    #[test]
    fn rejects_out_of_range_glyph() {
        let fonts = mathwright_font::FontSet::new();
        let scene = base_scene(vec![SceneItem::Glyph(GlyphItem {
            font: 7,
            glyph: 100,
            x: 0.0,
            y: 0.0,
            size: 1.0,
            color: None,
        })]);
        let error = render_scene(
            &scene,
            &fonts,
            SvgBackend::new(SvgOptions::default()),
            &RenderOptions::default(),
        )
        .unwrap_err();
        assert!(error.message().contains("render error"));
    }

    #[test]
    fn output_is_deterministic() {
        let scene = base_scene(vec![SceneItem::Rule(RuleItem {
            x: 0.0,
            y_top: 0.3,
            width: 1.0,
            thickness: 0.05,
            color: None,
        })]);
        let first = render(&scene, SvgOptions::default());
        let second = render(&scene, SvgOptions::default());
        assert_eq!(first, second);
    }
}
