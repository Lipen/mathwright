//! Vector PDF backend for Mathwright Scenes.
//!
//! Formulas are emitted as filled glyph outlines, rectangles and stroked paths.
//! The PDF contains no embedded fonts and no text objects, so output is path-only,
//! self-contained and deterministic for a given Scene and set of options.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use mathwright_font::{FontSet, MathwrightError};
use mathwright_render::{RenderBackend, RenderOptions, render_scene};
use mathwright_scene::{Color, GlyphItem, PathCmd, PathItem, RuleItem, Scene};

/// Layout options for the PDF backend.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfOptions {
    /// Scale in PDF points per `em`.
    pub pt_per_em: f64,
    /// Padding around the formula in points.
    pub padding_pt: f64,
    /// Color used for Scene items whose explicit color is `None`.
    pub default_color: Color,
    /// Optional page background color.
    pub background: Option<Color>,
    /// Fixed page size in points `[width, height]`.
    /// When `None`, the page exactly wraps the formula plus padding.
    pub page_size: Option<[f64; 2]>,
    /// Document title. Defaults to the root Scene group TeX when available.
    pub title: Option<String>,
    /// Decimal digits after the point for coordinates and colors.
    pub precision_digits: u8,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            pt_per_em: 24.0,
            padding_pt: 8.0,
            default_color: Color::BLACK,
            background: None,
            page_size: None,
            title: None,
            precision_digits: 3,
        }
    }
}

/// Renders a single Scene to a complete PDF document.
pub fn render_pdf(
    scene: &Scene,
    fonts: &FontSet,
    options: &PdfOptions,
) -> Result<Vec<u8>, MathwrightError> {
    validate_options(options)?;
    let render_options = RenderOptions {
        px_per_em: options.pt_per_em,
        default_color: options.default_color,
        viewport: None,
    };
    render_scene(
        scene,
        fonts,
        PdfBackend::new(options.clone()),
        &render_options,
    )
}

fn validate_options(options: &PdfOptions) -> Result<(), MathwrightError> {
    if !(options.pt_per_em.is_finite() && options.pt_per_em > 0.0) {
        return Err(MathwrightError::render(format!(
            "pt_per_em must be finite and positive, got {}",
            options.pt_per_em
        )));
    }
    if !(options.padding_pt.is_finite() && options.padding_pt >= 0.0) {
        return Err(MathwrightError::render(format!(
            "padding_pt must be finite and non-negative, got {}",
            options.padding_pt
        )));
    }
    if let Some([width, height]) = options.page_size
        && !(width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0)
    {
        return Err(MathwrightError::render(
            "page_size must contain finite positive width and height",
        ));
    }
    Ok(())
}

/// PDF rendering backend for the generic render driver.
pub struct PdfBackend {
    options: PdfOptions,
    content: String,
    width_pt: f64,
    height_pt: f64,
    origin_x: f64,
    baseline_y: f64,
    alphas: BTreeMap<u8, usize>,
    title: Option<String>,
}

impl PdfBackend {
    /// Creates a backend with the given options.
    pub fn new(options: PdfOptions) -> Self {
        Self {
            options,
            content: String::new(),
            width_pt: 0.0,
            height_pt: 0.0,
            origin_x: 0.0,
            baseline_y: 0.0,
            alphas: BTreeMap::new(),
            title: None,
        }
    }

    fn precision(&self) -> usize {
        usize::from(self.options.precision_digits.min(6))
    }

    fn fmt(&self, value: f64) -> String {
        if !value.is_finite() {
            return "0".to_string();
        }
        let precision = self.precision();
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

    fn color_components(&self, color: Color) -> String {
        let precision = self.precision().max(3);
        let mut parts = Vec::with_capacity(3);
        for value in [color.r, color.g, color.b] {
            let component = f64::from(value) / 255.0;
            let mut text = format!("{component:.precision$}");
            while text.ends_with('0') {
                text.pop();
            }
            if text.ends_with('.') {
                text.pop();
            }
            if text.is_empty() || text == "-0" {
                text.push('0');
            }
            parts.push(text);
        }
        parts.join(" ")
    }

    fn ensure_alpha(&mut self, color: Color) -> Option<usize> {
        if color.a == 255 {
            return None;
        }
        let next = self.alphas.len() + 1;
        let index = *self.alphas.entry(color.a).or_insert(next);
        Some(index)
    }

    fn emit_state(&mut self, fill: Option<Color>, stroke: Option<Color>) {
        let alpha = fill.or(stroke).and_then(|color| self.ensure_alpha(color));
        if let Some(index) = alpha {
            let _ = writeln!(self.content, "/GS{index} gs");
        }
        if let Some(color) = fill {
            let _ = writeln!(self.content, "{} rg", self.color_components(color));
        }
        if let Some(color) = stroke {
            let _ = writeln!(self.content, "{} RG", self.color_components(color));
        }
    }

    fn emit_path(&mut self, cmds: &[PathCmd], map: impl Fn(f64, f64) -> (f64, f64)) {
        let mut current = (0.0_f64, 0.0_f64);
        let mut start = (0.0_f64, 0.0_f64);
        let mut open = false;
        for cmd in cmds {
            match *cmd {
                PathCmd::M(x, y) => {
                    let (x, y) = map(x, y);
                    let _ = writeln!(self.content, "{} {} m", self.fmt(x), self.fmt(y));
                    current = (x, y);
                    start = (x, y);
                    open = true;
                }
                PathCmd::L(x, y) => {
                    let (x, y) = map(x, y);
                    if !open {
                        self.content.push_str("0 0 m\n");
                        start = (0.0, 0.0);
                        open = true;
                    }
                    let _ = writeln!(self.content, "{} {} l", self.fmt(x), self.fmt(y));
                    current = (x, y);
                }
                PathCmd::Q(v) => {
                    let (qx, qy) = map(v[0], v[1]);
                    let (px, py) = map(v[2], v[3]);
                    if !open {
                        self.content.push_str("0 0 m\n");
                        current = (0.0, 0.0);
                        start = (0.0, 0.0);
                        open = true;
                    }
                    let (p0x, p0y) = current;
                    let c1x = p0x + 2.0 / 3.0 * (qx - p0x);
                    let c1y = p0y + 2.0 / 3.0 * (qy - p0y);
                    let c2x = px + 2.0 / 3.0 * (qx - px);
                    let c2y = py + 2.0 / 3.0 * (qy - py);
                    let _ = writeln!(
                        self.content,
                        "{} {} {} {} {} {} c",
                        self.fmt(c1x),
                        self.fmt(c1y),
                        self.fmt(c2x),
                        self.fmt(c2y),
                        self.fmt(px),
                        self.fmt(py)
                    );
                    current = (px, py);
                }
                PathCmd::C(v) => {
                    let (c1x, c1y) = map(v[0], v[1]);
                    let (c2x, c2y) = map(v[2], v[3]);
                    let (px, py) = map(v[4], v[5]);
                    if !open {
                        self.content.push_str("0 0 m\n");
                        start = (0.0, 0.0);
                        open = true;
                    }
                    let _ = writeln!(
                        self.content,
                        "{} {} {} {} {} {} c",
                        self.fmt(c1x),
                        self.fmt(c1y),
                        self.fmt(c2x),
                        self.fmt(c2y),
                        self.fmt(px),
                        self.fmt(py)
                    );
                    current = (px, py);
                }
                PathCmd::Z => {
                    if open {
                        self.content.push_str("h\n");
                    }
                    current = start;
                    open = false;
                }
            }
        }
    }

    fn map_formula(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.origin_x + x * self.options.pt_per_em,
            self.baseline_y + y * self.options.pt_per_em,
        )
    }

    fn resolve_title(&self, scene: &Scene) -> Option<String> {
        self.options.title.clone().or_else(|| {
            scene
                .groups
                .first()
                .and_then(|group| group.tex.as_deref())
                .filter(|tex| !tex.is_empty())
                .map(str::to_string)
        })
    }
}

impl RenderBackend for PdfBackend {
    type Output = Vec<u8>;

    fn begin(&mut self, scene: &Scene, opts: &RenderOptions) {
        self.title = self.resolve_title(scene);
        let scale = opts.px_per_em;
        let padding = self.options.padding_pt;
        let formula_width = scene.width * scale;
        let formula_height = (scene.ascent + scene.descent) * scale;
        if let Some([width, height]) = self.options.page_size {
            self.width_pt = width;
            self.height_pt = height;
            self.origin_x = padding;
            self.baseline_y = height - padding - scene.ascent * scale;
        } else {
            self.width_pt = formula_width + padding * 2.0;
            self.height_pt = formula_height + padding * 2.0;
            self.origin_x = padding;
            self.baseline_y = padding + scene.descent * scale;
        }
        self.content.clear();
        self.alphas.clear();
        if let Some(background) = self.options.background {
            self.content.push_str("q\n");
            self.emit_state(Some(background), None);
            let _ = writeln!(
                self.content,
                "0 0 {} {} re",
                self.fmt(self.width_pt),
                self.fmt(self.height_pt)
            );
            self.content.push_str("f\nQ\n");
        }
    }

    fn glyph(&mut self, item: &GlyphItem, outline: &[PathCmd]) {
        if outline.is_empty() {
            return;
        }
        let color = item.color.unwrap_or(self.options.default_color);
        self.content.push_str("q\n");
        self.emit_state(Some(color), None);
        let origin_x = self.origin_x;
        let baseline_y = self.baseline_y;
        self.emit_path(outline, |x, y| (origin_x + x, baseline_y + y));
        self.content.push_str("f\nQ\n");
    }

    fn rule(&mut self, item: &RuleItem) {
        if item.width <= 0.0 || item.thickness <= 0.0 {
            return;
        }
        let color = item.color.unwrap_or(self.options.default_color);
        self.content.push_str("q\n");
        self.emit_state(Some(color), None);
        let (x, bottom) = self.map_formula(item.x, item.y_top - item.thickness);
        let width = item.width * self.options.pt_per_em;
        let height = item.thickness * self.options.pt_per_em;
        let _ = writeln!(
            self.content,
            "{} {} {} {} re",
            self.fmt(x),
            self.fmt(bottom),
            self.fmt(width),
            self.fmt(height)
        );
        self.content.push_str("f\nQ\n");
    }

    fn path(&mut self, item: &PathItem) {
        if item.fill.is_none() && item.stroke.is_none() {
            return;
        }
        let scale = self.options.pt_per_em;
        if let Some(fill) = item.fill {
            self.content.push_str("q\n");
            self.emit_state(Some(fill), None);
            self.emit_path_scaled(&item.cmds, scale);
            self.content.push_str("f\nQ\n");
        }
        if let Some(stroke) = item.stroke {
            let color = stroke.color.unwrap_or(self.options.default_color);
            self.content.push_str("q\n");
            self.emit_state(None, Some(color));
            let _ = writeln!(self.content, "{} w", self.fmt(stroke.width * scale));
            self.content.push_str("1 J\n1 j\n");
            self.emit_path_scaled(&item.cmds, scale);
            self.content.push_str("S\nQ\n");
        }
    }

    fn finish(self) -> Result<Self::Output, MathwrightError> {
        Ok(build_pdf(
            self.width_pt,
            self.height_pt,
            &self.content,
            &self.alphas,
            self.title,
        ))
    }
}

impl PdfBackend {
    fn emit_path_scaled(&mut self, cmds: &[PathCmd], scale: f64) {
        let origin_x = self.origin_x;
        let baseline_y = self.baseline_y;
        self.emit_path(cmds, |x, y| (origin_x + x * scale, baseline_y + y * scale));
    }
}

fn pdf_string(text: &str) -> String {
    let ascii = text.chars().all(|ch| (0x20..=0x7e).contains(&(ch as u32)));
    if ascii {
        let mut out = String::from("(");
        for ch in text.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '(' => out.push_str("\\("),
                ')' => out.push_str("\\)"),
                _ => out.push(ch),
            }
        }
        out.push(')');
        out
    } else {
        let mut out = String::from("<FEFF");
        for unit in text.encode_utf16() {
            let _ = write!(out, "{unit:04X}");
        }
        out.push('>');
        out
    }
}

fn build_pdf(
    width: f64,
    height: f64,
    content: &str,
    alphas: &BTreeMap<u8, usize>,
    title: Option<String>,
) -> Vec<u8> {
    let page_id = 3usize;
    let content_id = 4usize;
    let extgstate_base = 5usize;
    let info_id = extgstate_base + alphas.len();
    let size = info_id + 1;

    let mut content_stream = content.to_string();
    if !content_stream.ends_with('\n') {
        content_stream.push('\n');
    }

    let mut objects: Vec<(usize, Vec<u8>)> = Vec::new();
    objects.push((1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()));
    objects.push((2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec()));
    let mut resources = String::from("<<");
    if !alphas.is_empty() {
        resources.push_str(" /ExtGState <<");
        for index in alphas.values() {
            let object_id = extgstate_base + index - 1;
            let _ = write!(resources, " /GS{index} {object_id} 0 R");
        }
        resources.push_str(" >>");
    }
    resources.push_str(" >>");
    let page = format!(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources {} /Contents {content_id} 0 R >>",
        fmt_number(width),
        fmt_number(height),
        resources
    );
    objects.push((page_id, page.into_bytes()));
    let stream_header = format!("<< /Length {} >>\nstream\n", content_stream.len());
    let mut content_object = Vec::new();
    content_object.extend_from_slice(stream_header.as_bytes());
    content_object.extend_from_slice(content_stream.as_bytes());
    content_object.extend_from_slice(b"endstream");
    objects.push((content_id, content_object));

    let mut ext_entries: Vec<(usize, u8)> = alphas
        .iter()
        .map(|(alpha, index)| (extgstate_base + *index - 1, *alpha))
        .collect();
    ext_entries.sort_by_key(|(object_id, _)| *object_id);
    for (object_id, alpha) in ext_entries {
        let value = f64::from(alpha) / 255.0;
        let entry = format!(
            "<< /Type /ExtGState /ca {} /CA {} >>",
            fmt_number(value),
            fmt_number(value)
        );
        objects.push((object_id, entry.into_bytes()));
    }

    let mut info = String::from("<< /Creator (Mathwright) /Producer (Mathwright)");
    if let Some(title) = title {
        let _ = write!(info, " /Title {}", pdf_string(&title));
    }
    info.push_str(" >>");
    objects.push((info_id, info.into_bytes()));

    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0usize; size];
    for (object_id, body) in objects {
        offsets[object_id] = out.len();
        out.extend_from_slice(format!("{object_id} 0 obj\n").as_bytes());
        out.extend_from_slice(&body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = out.len();
    out.extend_from_slice(format!("xref\n0 {size}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let trailer = format!(
        "trailer\n<< /Size {size} /Root 1 0 R /Info {info_id} 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
    );
    out.extend_from_slice(trailer.as_bytes());
    out
}

fn fmt_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let mut text = format!("{value:.5}");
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

#[cfg(test)]
mod tests {
    use super::*;
    use mathwright_scene::{GroupKind, SCENE_FORMAT_VERSION, SceneGroup, SceneItem, Stroke};
    use std::sync::Arc;

    fn scene(items: Vec<SceneItem>) -> Scene {
        Scene {
            version: SCENE_FORMAT_VERSION,
            width: 2.0,
            ascent: 1.0,
            descent: 0.5,
            groups: vec![SceneGroup {
                range: 0..items.len(),
                kind: GroupKind::Row,
                tex: Some(Arc::from(r"x^2")),
            }],
            items,
        }
    }

    fn render_with(scene: &Scene, options: PdfOptions) -> Vec<u8> {
        let fonts = FontSet::new();
        let render_opts = RenderOptions {
            px_per_em: options.pt_per_em,
            default_color: options.default_color,
            viewport: None,
        };
        render_scene(scene, &fonts, PdfBackend::new(options), &render_opts).unwrap()
    }

    fn pdf_text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    #[test]
    fn rejects_bad_options() {
        let scene = scene(vec![]);
        let fonts = FontSet::new();
        let bad = PdfOptions {
            pt_per_em: 0.0,
            ..PdfOptions::default()
        };
        assert!(render_pdf(&scene, &fonts, &bad).is_err());
        let bad = PdfOptions {
            padding_pt: -1.0,
            ..PdfOptions::default()
        };
        assert!(render_pdf(&scene, &fonts, &bad).is_err());
        let bad = PdfOptions {
            page_size: Some([0.0, 100.0]),
            ..PdfOptions::default()
        };
        assert!(render_pdf(&scene, &fonts, &bad).is_err());
    }

    #[test]
    fn emits_well_formed_single_page_pdf() {
        let bytes = render_with(&scene(vec![]), PdfOptions::default());
        let text = pdf_text(&bytes);
        assert!(text.starts_with("%PDF-1.7\n"));
        assert!(text.contains("/Type /Catalog"));
        assert!(text.contains("/Type /Pages /Kids [3 0 R] /Count 1"));
        assert!(text.contains("/MediaBox [0 0 64 52]"));
        assert!(text.contains("/Title (x^2)"));
        assert!(text.ends_with("%%EOF\n"));
        assert!(text.contains("startxref\n"));
    }

    #[test]
    fn renders_rule_and_stroked_path_with_alpha() {
        let bytes = render_with(
            &scene(vec![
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
                        PathCmd::Z,
                    ],
                    fill: None,
                    stroke: Some(Stroke {
                        width: 0.1,
                        color: Some(Color::rgba(0xAA, 0x00, 0x00, 0x80)),
                    }),
                }),
            ]),
            PdfOptions::default(),
        );
        let text = pdf_text(&bytes);
        assert!(text.contains("/ExtGState"));
        assert!(text.contains("/ca 0.50196"));
        assert!(text.contains("/GS1 gs"));
        assert!(text.contains("re\nf\nQ\n"));
        assert!(text.contains("1 J\n1 j\n"));
        assert!(text.contains("S\nQ\n"));
    }

    #[test]
    fn fixed_page_size_places_formula_at_margin() {
        let options = PdfOptions {
            page_size: Some([200.0, 120.0]),
            padding_pt: 10.0,
            ..PdfOptions::default()
        };
        let bytes = render_with(&scene(vec![]), options);
        let text = pdf_text(&bytes);
        assert!(text.contains("/MediaBox [0 0 200 120]"));
    }

    #[test]
    fn non_ascii_title_uses_utf16_hex() {
        let options = PdfOptions {
            title: Some("формула".to_string()),
            ..PdfOptions::default()
        };
        let bytes = render_with(&scene(vec![]), options);
        assert!(pdf_text(&bytes).contains("/Title <FEFF"));
    }
}
