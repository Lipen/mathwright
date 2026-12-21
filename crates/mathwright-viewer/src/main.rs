//! Desktop viewer and exporter for Mathwright.
//!
//! Edit TeX in the left panel, inspect the raster preview on the right, and export the same Scene as SVG, PNG or vector PDF.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, ColorImage, RichText, TextureHandle, TextureOptions};
use mathwright::{
    Engine, FontData, LayoutOptions, LayoutOutput, PdfOptions, RasterBackend, RasterOptions,
    RenderOptions, RgbaBuf, SvgBackend, SvgOptions, encode_png, render_pdf, render_scene,
};
use mathwright_scene::Color;

const LATIN_MODERN: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");
const STIX_TWO: &[u8] = include_bytes!("../../../fonts/STIXTwoMath-Regular.otf");
const PREVIEW_LIGHT_INK: Color = Color::BLACK;
const PREVIEW_DARK_INK: Color = Color::rgb(244, 247, 252);
const EXPORT_WHITE_INK: Color = Color::rgb(255, 255, 255);

struct Preset {
    name: &'static str,
    tex: &'static str,
}

const PRESETS: &[Preset] = &[
    Preset {
        name: "Fraction",
        tex: r"\frac{a+b}{c} = \sqrt{x^2 + y^2}",
    },
    Preset {
        name: "Quadratic",
        tex: r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
    },
    Preset {
        name: "Matrix",
        tex: r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
    },
    Preset {
        name: "Integral",
        tex: r"\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}",
    },
    Preset {
        name: "Sum",
        tex: r"\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}",
    },
    Preset {
        name: "Cases",
        tex: r"f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}",
    },
    Preset {
        name: "Aligned",
        tex: r"\begin{aligned} (a+b)^2 &= a^2 + 2ab + b^2 \\ (a-b)^2 &= a^2 - 2ab + b^2 \end{aligned}",
    },
    Preset {
        name: "Limit",
        tex: r"\lim_{x \to 0} \frac{\sin x}{x} = 1",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportInk {
    Black,
    White,
}

impl ExportInk {
    fn color(self) -> Color {
        match self {
            Self::Black => Color::BLACK,
            Self::White => EXPORT_WHITE_INK,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PngBackground {
    Transparent,
    White,
    Dark,
}

impl PngBackground {
    fn rgb(self) -> Option<[u8; 3]> {
        match self {
            Self::Transparent => None,
            Self::White => Some([255, 255, 255]),
            Self::Dark => Some([15, 23, 42]),
        }
    }
}

fn preview_color(dark: bool) -> Color {
    if dark {
        PREVIEW_DARK_INK
    } else {
        PREVIEW_LIGHT_INK
    }
}

fn flatten_rgba(image: &RgbaBuf, background: [u8; 3]) -> RgbaBuf {
    let mut data = Vec::with_capacity(image.data.len());
    let (pixels, _) = image.data.as_chunks::<4>();
    for pixel in pixels {
        let alpha = u16::from(pixel[3]);
        let inverse = 255 - alpha;
        let blend = |channel: u8, background: u8| -> u8 {
            ((u16::from(channel) * alpha + u16::from(background) * inverse + 127) / 255) as u8
        };
        data.extend_from_slice(&[
            blend(pixel[0], background[0]),
            blend(pixel[1], background[1]),
            blend(pixel[2], background[2]),
            255,
        ]);
    }
    RgbaBuf {
        width: image.width,
        height: image.height,
        data,
    }
}

struct ViewerApp {
    engine: Engine,
    font_ids: Vec<u32>,
    font_index: usize,
    tex: String,
    display: bool,
    size: f64,
    export_dir: String,
    export_ink: ExportInk,
    png_background: PngBackground,
    theme_preference: egui::ThemePreference,
    rendered_color: Option<Color>,
    output: Option<LayoutOutput>,
    texture: Option<TextureHandle>,
    status: String,
    error: Option<String>,
    dirty: bool,
}

impl ViewerApp {
    fn new() -> Self {
        let mut engine = Engine::new();
        let mut font_ids = Vec::new();
        for (name, bytes) in [
            ("Latin Modern Math", LATIN_MODERN),
            ("STIX Two Math", STIX_TWO),
        ] {
            let data: FontData = Arc::from(bytes);
            match engine.register_math_font(name, data) {
                Ok(id) => font_ids.push(id),
                Err(error) => {
                    return Self {
                        engine,
                        font_ids,
                        font_index: 0,
                        tex: r"\frac{a+b}{c}".to_string(),
                        display: true,
                        size: 32.0,
                        export_dir: "exports".to_string(),
                        export_ink: ExportInk::Black,
                        png_background: PngBackground::White,
                        theme_preference: egui::ThemePreference::System,
                        rendered_color: None,
                        output: None,
                        texture: None,
                        status: String::new(),
                        error: Some(error.message()),
                        dirty: false,
                    };
                }
            }
        }
        if let Some(&id) = font_ids.first() {
            let _ = engine.set_default_math_font(id);
        }
        Self {
            engine,
            font_ids,
            font_index: 0,
            tex: r"\frac{a+b}{c} = \sqrt{x^2 + y^2}".to_string(),
            display: true,
            size: 32.0,
            export_dir: "exports".to_string(),
            export_ink: ExportInk::Black,
            png_background: PngBackground::White,
            theme_preference: egui::ThemePreference::System,
            rendered_color: None,
            output: None,
            texture: None,
            status: String::new(),
            error: None,
            dirty: true,
        }
    }

    fn select_font(&mut self) -> Result<(), String> {
        let id = *self
            .font_ids
            .get(self.font_index)
            .ok_or_else(|| "no math font registered".to_string())?;
        self.engine
            .set_default_math_font(id)
            .map_err(|error| error.message())
    }

    fn rebuild(&mut self, ctx: &egui::Context) {
        self.dirty = false;
        self.error = None;
        self.output = None;
        self.texture = None;
        let preview_color = preview_color(matches!(ctx.theme(), egui::Theme::Dark));
        self.rendered_color = Some(preview_color);
        if let Err(message) = self.select_font() {
            self.error = Some(message);
            return;
        }
        let options = LayoutOptions {
            display: self.display,
        };
        let output = match self.engine.layout(&self.tex, options) {
            Ok(output) => output,
            Err(error) => {
                self.error = Some(error.message());
                return;
            }
        };
        let ppp = f64::from(ctx.pixels_per_point());
        let render_opts = RenderOptions {
            px_per_em: self.size * ppp,
            default_color: preview_color,
            viewport: None,
        };
        match render_scene(
            &output.scene,
            self.engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &render_opts,
        ) {
            Ok(image) => {
                let color = ColorImage::from_rgba_unmultiplied(
                    [image.width as usize, image.height as usize],
                    &image.data,
                );
                self.texture =
                    Some(ctx.load_texture("mathwright-preview", color, TextureOptions::LINEAR));
            }
            Err(error) => {
                self.error = Some(error.message());
            }
        }
        self.output = Some(output);
    }

    fn export_color(&self) -> Color {
        self.export_ink.color()
    }

    fn export_svg(&self) -> Result<String, String> {
        let output = self
            .output
            .as_ref()
            .ok_or_else(|| "nothing rendered yet".to_string())?;
        let opts = RenderOptions {
            px_per_em: self.size,
            default_color: self.export_color(),
            viewport: None,
        };
        let svg = render_scene(
            &output.scene,
            self.engine.fonts(),
            SvgBackend::new(SvgOptions::default()),
            &opts,
        )
        .map_err(|error| error.message())?;
        self.write_file("formula.svg", svg.as_bytes())?;
        Ok("formula.svg".to_string())
    }

    fn export_png(&self) -> Result<String, String> {
        let output = self
            .output
            .as_ref()
            .ok_or_else(|| "nothing rendered yet".to_string())?;
        let opts = RenderOptions {
            px_per_em: self.size,
            default_color: self.export_color(),
            viewport: None,
        };
        let image = render_scene(
            &output.scene,
            self.engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &opts,
        )
        .map_err(|error| error.message())?;
        let image = match self.png_background.rgb() {
            Some(background) => flatten_rgba(&image, background),
            None => image,
        };
        let png = encode_png(&image).map_err(|error| error.message())?;
        self.write_file("formula.png", &png)?;
        Ok("formula.png".to_string())
    }

    fn export_pdf(&self) -> Result<String, String> {
        let output = self
            .output
            .as_ref()
            .ok_or_else(|| "nothing rendered yet".to_string())?;
        let options = PdfOptions {
            pt_per_em: self.size,
            default_color: self.export_color(),
            ..PdfOptions::default()
        };
        let pdf = render_pdf(&output.scene, self.engine.fonts(), &options)
            .map_err(|error| error.message())?;
        self.write_file("formula.pdf", &pdf)?;
        Ok("formula.pdf".to_string())
    }

    fn write_file(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let directory = PathBuf::from(self.export_dir.trim());
        if !directory.as_os_str().is_empty() {
            std::fs::create_dir_all(&directory)
                .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
        }
        let path = directory.join(name);
        std::fs::write(&path, bytes)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }
}

fn metric_card(ui: &mut egui::Ui, label: &str, value: String, accent: egui::Color32) {
    let visuals = ui.visuals().clone();
    egui::Frame::new()
        .fill(visuals.extreme_bg_color)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_min_width(78.0);
            ui.label(
                RichText::new(label)
                    .size(10.5)
                    .color(visuals.weak_text_color()),
            );
            ui.label(RichText::new(value).size(15.0).strong().color(accent));
        });
}

impl eframe::App for ViewerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_theme(self.theme_preference);
        egui::TopBottomPanel::top("viewer_top").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Mathwright").size(21.0).strong());
                ui.label(
                    RichText::new(format!("Desktop viewer  v{}", env!("CARGO_PKG_VERSION")))
                        .size(12.5)
                        .weak(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(
                        &mut self.theme_preference,
                        egui::ThemePreference::Dark,
                        "Dark",
                    );
                    ui.selectable_value(
                        &mut self.theme_preference,
                        egui::ThemePreference::Light,
                        "Light",
                    );
                    ui.selectable_value(
                        &mut self.theme_preference,
                        egui::ThemePreference::System,
                        "System",
                    );
                    ui.label(RichText::new("Theme").size(12.0).weak());
                });
            });
            ui.add_space(6.0);
        });
        ctx.set_theme(self.theme_preference);
        let expected_color = preview_color(matches!(ctx.theme(), egui::Theme::Dark));
        if self.rendered_color != Some(expected_color) {
            self.dirty = true;
        }

        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(390.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Examples").strong());
                    ui.horizontal_wrapped(|ui| {
                        for preset in PRESETS {
                            if ui.button(preset.name).on_hover_text(preset.tex).clicked() {
                                self.tex = preset.tex.to_string();
                                self.dirty = true;
                            }
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("TeX source").strong());
                    if ui
                        .add(
                            egui::TextEdit::multiline(&mut self.tex)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(8),
                        )
                        .changed()
                    {
                        self.dirty = true;
                    }
                    ui.horizontal(|ui| {
                        let chars = self.tex.chars().count();
                        let lines = self.tex.lines().count().max(1);
                        ui.label(
                            RichText::new(format!("{chars} chars · {lines} lines"))
                                .size(11.5)
                                .weak(),
                        );
                        if ui.small_button("Reset example").clicked()
                            && let Some(first) = PRESETS.first()
                        {
                            self.tex = first.tex.to_string();
                            self.dirty = true;
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("Layout").strong());
                    if ui
                        .checkbox(&mut self.display, "Display style")
                        .on_hover_text("Use display style at the root")
                        .changed()
                    {
                        self.dirty = true;
                    }
                    if ui
                        .add(
                            egui::Slider::new(&mut self.size, 8.0..=160.0)
                                .text("px per em")
                                .step_by(1.0),
                        )
                        .changed()
                    {
                        self.dirty = true;
                    }
                    let before_font = self.font_index;
                    egui::ComboBox::from_label("Math font")
                        .selected_text(if self.font_index == 0 {
                            "Latin Modern Math"
                        } else {
                            "STIX Two Math"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.font_index, 0, "Latin Modern Math");
                            ui.selectable_value(&mut self.font_index, 1, "STIX Two Math");
                        });
                    if before_font != self.font_index {
                        self.dirty = true;
                    }
                    ui.separator();
                    ui.label(RichText::new("Export").strong());
                    ui.label(RichText::new("Directory").size(12.0).weak());
                    ui.text_edit_singleline(&mut self.export_dir);
                    ui.label(RichText::new("PNG background").size(12.0).weak());
                    ui.horizontal(|ui| {
                        let before_background = self.png_background;
                        ui.selectable_value(
                            &mut self.png_background,
                            PngBackground::Transparent,
                            "Transparent",
                        );
                        ui.selectable_value(
                            &mut self.png_background,
                            PngBackground::White,
                            "White",
                        );
                        ui.selectable_value(&mut self.png_background, PngBackground::Dark, "Dark");
                        if self.png_background != before_background {
                            match self.png_background {
                                PngBackground::White => self.export_ink = ExportInk::Black,
                                PngBackground::Dark => self.export_ink = ExportInk::White,
                                PngBackground::Transparent => {}
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PNG/PDF ink").size(12.0).weak())
                            .on_hover_text("SVG export stays fill=\"currentColor\".");
                        ui.selectable_value(&mut self.export_ink, ExportInk::Black, "Black");
                        ui.selectable_value(&mut self.export_ink, ExportInk::White, "White");
                    });
                    if matches!(
                        (self.png_background, self.export_ink),
                        (PngBackground::White, ExportInk::White)
                            | (PngBackground::Dark, ExportInk::Black)
                    ) {
                        ui.label(
                            RichText::new("Low contrast PNG colors")
                                .size(11.5)
                                .color(ui.visuals().warn_fg_color),
                        );
                    }
                    ui.horizontal(|ui| {
                        if ui.button("SVG").clicked() {
                            self.status = match self.export_svg() {
                                Ok(name) => format!("Wrote {name}"),
                                Err(error) => format!("Export failed: {error}"),
                            };
                        }
                        if ui.button("PNG").clicked() {
                            self.status = match self.export_png() {
                                Ok(name) => format!("Wrote {name}"),
                                Err(error) => format!("Export failed: {error}"),
                            };
                        }
                        if ui.button("PDF").clicked() {
                            self.status = match self.export_pdf() {
                                Ok(name) => format!("Wrote {name}"),
                                Err(error) => format!("Export failed: {error}"),
                            };
                        }
                    });
                    if !self.status.is_empty() {
                        ui.label(RichText::new(&self.status).size(12.5).weak());
                    }
                    if let Some(error) = &self.error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Preview").size(18.0).strong());
                ui.label(
                    RichText::new(format!(
                        "{} · {:.0} px/em",
                        if self.display { "display" } else { "inline" },
                        self.size
                    ))
                    .size(12.5)
                    .weak(),
                );
            });
            ui.add_space(6.0);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            } else if self.output.is_none() {
                ui.label("Type TeX to render a formula.");
            }
            if let Some(output) = &self.output {
                let accent = ui.visuals().hyperlink_color;
                ui.horizontal_wrapped(|ui| {
                    metric_card(ui, "WIDTH", format!("{:.3} em", output.scene.width), accent);
                    metric_card(
                        ui,
                        "ASCENT",
                        format!("{:.3} em", output.scene.ascent),
                        accent,
                    );
                    metric_card(
                        ui,
                        "DESCENT",
                        format!("{:.3} em", output.scene.descent),
                        accent,
                    );
                    metric_card(ui, "ITEMS", output.scene.items.len().to_string(), accent);
                    metric_card(
                        ui,
                        "WARNINGS",
                        output.warnings.len().to_string(),
                        if output.warnings.is_empty() {
                            accent
                        } else {
                            ui.visuals().warn_fg_color
                        },
                    );
                });
                if !output.warnings.is_empty() {
                    ui.add_space(6.0);
                    egui::CollapsingHeader::new(format!("Warnings ({})", output.warnings.len()))
                        .default_open(true)
                        .show(ui, |ui| {
                            for warning in &output.warnings {
                                ui.colored_label(
                                    ui.visuals().warn_fg_color,
                                    format!("warning: {}", warning.message),
                                );
                            }
                        });
                }
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(12)
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_min_height(280.0);
                        ui.set_min_width(ui.available_width());
                        egui::ScrollArea::both()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if let Some(texture) = &self.texture {
                                    let ppp = ctx.pixels_per_point();
                                    let size = texture.size_vec2() / ppp;
                                    let available = ui.available_size();
                                    let h_pad = ((available.x - size.x) * 0.5).max(0.0);
                                    let v_pad = ((available.y - size.y) * 0.5).max(0.0);
                                    ui.add_space(v_pad);
                                    ui.horizontal(|ui| {
                                        ui.add_space(h_pad);
                                        ui.image((texture.id(), size));
                                    });
                                } else {
                                    ui.label("No preview texture yet.");
                                }
                            });
                    });
            }
        });

        if self.dirty {
            self.rebuild(ctx);
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Mathwright Viewer",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::System);
            Ok(Box::new(ViewerApp::new()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_ink_follows_theme() {
        assert_eq!(preview_color(false), PREVIEW_LIGHT_INK);
        assert_eq!(preview_color(true), PREVIEW_DARK_INK);
        assert_eq!(ExportInk::Black.color(), Color::BLACK);
        assert_eq!(ExportInk::White.color(), EXPORT_WHITE_INK);
    }

    #[test]
    fn png_background_flattens_alpha_pixels() {
        let source = RgbaBuf {
            width: 1,
            height: 1,
            data: vec![255, 0, 0, 128],
        };
        assert_eq!(
            flatten_rgba(&source, [255, 255, 255]).data,
            vec![255, 127, 127, 255]
        );
        assert_eq!(flatten_rgba(&source, [0, 0, 0]).data, vec![128, 0, 0, 255]);
        assert_eq!(PngBackground::Transparent.rgb(), None);
        assert_eq!(PngBackground::White.rgb(), Some([255, 255, 255]));
        assert_eq!(PngBackground::Dark.rgb(), Some([15, 23, 42]));
    }

    #[test]
    fn dark_preview_rebuild_uses_light_ink() {
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Dark);
        let mut app = ViewerApp::new();
        app.rebuild(&ctx);
        assert_eq!(app.rendered_color, Some(PREVIEW_DARK_INK));
        assert!(app.output.is_some());
        assert!(app.texture.is_some());
        ctx.set_theme(egui::Theme::Light);
        app.rebuild(&ctx);
        assert_eq!(app.rendered_color, Some(PREVIEW_LIGHT_INK));
    }
}
