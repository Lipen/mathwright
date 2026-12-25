//! tiny-skia raster backend for Mathwright.
//!
//! Renders internal Scene v1 into an RGBA buffer through tiny-skia with anti-aliasing.
//! Output is straight (non-premultiplied) RGBA by default or premultiplied RGBA when requested for OHOS PixelMap interop.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use mathwright_font::{LimitKind, MathwrightError};
use mathwright_render::{ColorMode, RenderBackend, RenderOptions};
use mathwright_scene::{Color, GlyphItem, PathCmd, PathItem, RuleItem, Scene};
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Shader, Stroke, Transform,
};

/// Raster backend limits and options.
#[derive(Clone, Debug, PartialEq)]
pub struct RasterOptions {
    /// Explicit width in pixels, default is the scene width times `px_per_em`.
    pub width_px: Option<u32>,
    /// Explicit height in pixels, default is the scene height times `px_per_em`.
    pub height_px: Option<u32>,
    /// Emit premultiplied RGBA instead of straight RGBA.
    pub premultiplied: bool,
    /// Optional page background color.
    pub background: Option<Color>,
    /// Maximum raster dimension in pixels.
    pub max_dimension_px: u32,
    /// Maximum raster pixel count.
    pub max_pixels: u64,
    /// Maximum `px_per_em` accepted.
    pub max_font_size_px: f64,
}

impl Default for RasterOptions {
    fn default() -> Self {
        Self {
            width_px: None,
            height_px: None,
            premultiplied: false,
            background: None,
            max_dimension_px: 8192,
            max_pixels: 16 * 1024 * 1024,
            max_font_size_px: 512.0,
        }
    }
}

/// Rendered RGBA image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaBuf {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Bytes per row, always `width * 4`.
    pub row_stride: u32,
    /// Pixel format identifier, always `rgba8`.
    pub pixel_format: String,
    /// Color space identifier, always `srgb`.
    pub color_space: String,
    /// Whether channel values are premultiplied by alpha.
    pub premultiplied: bool,
    /// Row-major RGBA bytes, `row_stride * height`.
    pub data: Vec<u8>,
}

/// Encodes an RGBA buffer as PNG bytes.
#[cfg(feature = "png")]
pub fn encode_png(image: &RgbaBuf) -> Result<Vec<u8>, MathwrightError> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|error| MathwrightError::render(format!("png header: {error}")))?;
        writer
            .write_image_data(&image.data)
            .map_err(|error| MathwrightError::render(format!("png data: {error}")))?;
        writer
            .finish()
            .map_err(|error| MathwrightError::render(format!("png finish: {error}")))?;
    }
    Ok(out)
}

/// Raster backend state.
pub struct RasterBackend {
    options: RasterOptions,
    opts: RenderOptions,
    baseline_y: f32,
    x_origin_px: f32,
    pixmap: Option<Pixmap>,
    error: Option<MathwrightError>,
}

impl RasterBackend {
    /// Creates a raster backend with the given options.
    pub fn new(options: RasterOptions) -> Self {
        Self {
            options,
            opts: RenderOptions::default(),
            baseline_y: 0.0,
            x_origin_px: 0.0,
            pixmap: None,
            error: None,
        }
    }

    fn fail(&mut self, error: MathwrightError) {
        if self.error.is_none() {
            self.error = Some(error);
        }
    }

    fn paint(color: Color) -> Paint<'static> {
        Paint {
            shader: Shader::SolidColor(tiny_skia::Color::from_rgba8(
                color.r, color.g, color.b, color.a,
            )),
            anti_alias: true,
            ..Paint::default()
        }
    }

    fn fill_color(&self, explicit: Option<Color>) -> Color {
        explicit.unwrap_or(self.opts.default_color)
    }

    fn draw_path(
        &mut self,
        path: Path,
        fill: Option<Color>,
        stroke: Option<mathwright_scene::Stroke>,
        stroke_width: f32,
    ) {
        let default_color = self.opts.default_color;
        let Some(pixmap) = self.pixmap.as_mut() else {
            return;
        };
        if let Some(color) = fill {
            let paint = Self::paint(color);
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        if let Some(stroke) = stroke {
            let paint = Self::paint(stroke.color.unwrap_or(default_color));
            let style = Stroke {
                width: stroke_width.max(0.0),
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &style, Transform::identity(), None);
        }
    }

    fn build_pixel_path(
        &self,
        cmds: &[PathCmd],
        map: impl Fn(f64, f64) -> (f32, f32),
    ) -> Option<Path> {
        let mut builder = PathBuilder::new();
        let mut has_contour = false;
        for cmd in cmds {
            match *cmd {
                PathCmd::M(x, y) => {
                    let (x, y) = map(x, y);
                    builder.move_to(x, y);
                    has_contour = true;
                }
                PathCmd::L(x, y) => {
                    let (x, y) = map(x, y);
                    builder.line_to(x, y);
                }
                PathCmd::Q(v) => {
                    let (cx, cy) = map(v[0], v[1]);
                    let (x, y) = map(v[2], v[3]);
                    builder.quad_to(cx, cy, x, y);
                }
                PathCmd::C(v) => {
                    let (c1x, c1y) = map(v[0], v[1]);
                    let (c2x, c2y) = map(v[2], v[3]);
                    let (x, y) = map(v[4], v[5]);
                    builder.cubic_to(c1x, c1y, c2x, c2y, x, y);
                }
                PathCmd::Z => builder.close(),
            }
        }
        if !has_contour {
            return None;
        }
        builder.finish()
    }
}

impl RenderBackend for RasterBackend {
    type Output = RgbaBuf;

    fn begin(&mut self, scene: &Scene, opts: &RenderOptions) {
        self.opts = opts.clone();
        if opts.color_mode == ColorMode::CurrentColor {
            self.fail(MathwrightError::invalid_argument(
                "raster backend requires resolved colors; currentColor is not supported",
            ));
            return;
        }
        let px_per_em = opts.px_per_em;
        if !(px_per_em.is_finite() && px_per_em > 0.0) {
            self.fail(MathwrightError::render(format!(
                "px_per_em must be finite and positive, got {px_per_em}"
            )));
            return;
        }
        if px_per_em > self.options.max_font_size_px {
            self.fail(MathwrightError::ResourceLimit {
                kind: LimitKind::FontSize,
                limit: self.options.max_font_size_px as u64,
                actual: px_per_em.ceil() as u64,
            });
            return;
        }
        let (natural_width, natural_height, x_origin_px, top_y_px) = match opts.viewport {
            Some(viewport) => (
                (viewport.width * px_per_em).ceil().max(1.0),
                (viewport.height * px_per_em).ceil().max(1.0),
                viewport.x * px_per_em,
                (viewport.y + viewport.height) * px_per_em,
            ),
            None => (
                (scene.width * px_per_em).ceil().max(1.0),
                ((scene.ascent + scene.descent) * px_per_em).ceil().max(1.0),
                0.0,
                scene.ascent * px_per_em,
            ),
        };
        if !(natural_width.is_finite() && natural_height.is_finite()) {
            self.fail(MathwrightError::render("non-finite raster dimensions"));
            return;
        }
        let width = self.options.width_px.unwrap_or(natural_width as u32);
        let height = self.options.height_px.unwrap_or(natural_height as u32);
        if width > self.options.max_dimension_px || height > self.options.max_dimension_px {
            self.fail(MathwrightError::ResourceLimit {
                kind: LimitKind::Dimension,
                limit: self.options.max_dimension_px as u64,
                actual: u64::from(width.max(height)),
            });
            return;
        }
        if u64::from(width) * u64::from(height) > self.options.max_pixels {
            self.fail(MathwrightError::ResourceLimit {
                kind: LimitKind::Pixels,
                limit: self.options.max_pixels,
                actual: u64::from(width) * u64::from(height),
            });
            return;
        }
        self.x_origin_px = x_origin_px as f32;
        self.baseline_y = top_y_px as f32;
        match Pixmap::new(width, height) {
            Some(mut pixmap) => {
                if let Some(background) = self.options.background
                    && let Some(rect) =
                        tiny_skia::Rect::from_xywh(0.0, 0.0, width as f32, height as f32)
                {
                    let paint = Self::paint(background);
                    let mut builder = PathBuilder::new();
                    builder.push_rect(rect);
                    if let Some(path) = builder.finish() {
                        pixmap.fill_path(
                            &path,
                            &paint,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                }
                self.pixmap = Some(pixmap);
            }
            None => self.fail(MathwrightError::render(format!(
                "cannot allocate {width}x{height} pixmap"
            ))),
        }
    }

    fn glyph(&mut self, item: &GlyphItem, outline: &[PathCmd]) {
        if self.error.is_some() {
            return;
        }
        let baseline = self.baseline_y;
        let x_origin = self.x_origin_px;
        let Some(path) =
            self.build_pixel_path(outline, |x, y| (x as f32 - x_origin, baseline - y as f32))
        else {
            return;
        };
        let color = self.fill_color(item.color);
        self.draw_path(path, Some(color), None, 0.0);
    }

    fn rule(&mut self, item: &RuleItem) {
        if self.error.is_some() {
            return;
        }
        let px_per_em = self.opts.px_per_em;
        let x = (item.x * px_per_em - f64::from(self.x_origin_px)) as f32;
        let width = (item.width * px_per_em) as f32;
        let thickness = (item.thickness * px_per_em) as f32;
        let y = self.baseline_y - (item.y_top * px_per_em) as f32;
        if !(x.is_finite() && y.is_finite() && width.is_finite() && thickness.is_finite()) {
            return;
        }
        let Some(rect) = tiny_skia::Rect::from_xywh(x, y, width, thickness) else {
            return;
        };
        let mut builder = PathBuilder::new();
        builder.push_rect(rect);
        let Some(path) = builder.finish() else {
            return;
        };
        let color = self.fill_color(item.color);
        self.draw_path(path, Some(color), None, 0.0);
    }

    fn path(&mut self, item: &PathItem) {
        if self.error.is_some() {
            return;
        }
        if item.fill.is_none() && item.stroke.is_none() {
            return;
        }
        let px_per_em = self.opts.px_per_em;
        let baseline = self.baseline_y;
        let x_origin = self.x_origin_px;
        let Some(path) = self.build_pixel_path(&item.cmds, |x, y| {
            (
                (x * px_per_em) as f32 - x_origin,
                baseline - (y * px_per_em) as f32,
            )
        }) else {
            return;
        };
        let fill = item.fill;
        let stroke = item.stroke;
        let stroke_width = stroke
            .map(|style| (style.width * px_per_em) as f32)
            .unwrap_or(0.0);
        self.draw_path(path, fill, stroke, stroke_width);
    }

    fn finish(mut self) -> Result<Self::Output, MathwrightError> {
        if let Some(error) = self.error.take() {
            return Err(error);
        }
        let Some(pixmap) = self.pixmap.take() else {
            return Err(MathwrightError::render(
                "raster backend finish without begin",
            ));
        };
        let width = pixmap.width();
        let height = pixmap.height();
        let mut data = pixmap.data().to_vec();
        if !self.options.premultiplied {
            for pixel in data.as_chunks_mut::<4>().0 {
                let alpha = u32::from(pixel[3]);
                if alpha == 0 {
                    pixel.fill(0);
                } else if alpha < 255 {
                    for channel in &mut pixel[..3] {
                        let value = (u32::from(*channel) * 255 + alpha / 2) / alpha;
                        *channel = value.min(255) as u8;
                    }
                }
            }
        }
        Ok(RgbaBuf {
            width,
            height,
            row_stride: width.saturating_mul(4),
            pixel_format: "rgba8".to_string(),
            color_space: "srgb".to_string(),
            premultiplied: self.options.premultiplied,
            data,
        })
    }
}
