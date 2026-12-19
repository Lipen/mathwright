//! Desktop viewer and exporter for Mathwright.
//!
//! Edit TeX in the left panel, inspect the raster preview on the right, and export the
//! same Scene as SVG, PNG or vector PDF.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use mathwright::{
    Engine, FontData, LayoutOptions, LayoutOutput, PdfOptions, RasterBackend, RasterOptions,
    RenderOptions, SvgBackend, SvgOptions, encode_png, render_pdf, render_scene,
};
use mathwright_scene::Color;

const LATIN_MODERN: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");
const STIX_TWO: &[u8] = include_bytes!("../../../fonts/STIXTwoMath-Regular.otf");

struct ViewerApp {
    engine: Engine,
    font_ids: Vec<u32>,
    font_index: usize,
    tex: String,
    display: bool,
    size: f64,
    export_dir: String,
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
            default_color: Color::BLACK,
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

    fn export_svg(&self) -> Result<String, String> {
        let output = self
            .output
            .as_ref()
            .ok_or_else(|| "nothing rendered yet".to_string())?;
        let opts = RenderOptions {
            px_per_em: self.size,
            default_color: Color::BLACK,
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
            default_color: Color::BLACK,
            viewport: None,
        };
        let image = render_scene(
            &output.scene,
            self.engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &opts,
        )
        .map_err(|error| error.message())?;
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
            default_color: Color::BLACK,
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

impl eframe::App for ViewerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.heading("Mathwright Viewer");
                ui.label("Tex subset playground and exporter");
                ui.separator();
                ui.label("TeX source");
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
                if ui.checkbox(&mut self.display, "Display style").changed() {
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
                ui.label("Export directory");
                ui.text_edit_singleline(&mut self.export_dir);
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
                ui.label(&self.status);
                if let Some(error) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(0xcf, 0x22, 0x2e), error);
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(output) = &self.output {
                ui.label(format!(
                    "width {:.3} em, ascent {:.3} em, descent {:.3} em, {} items, {} warnings",
                    output.scene.width,
                    output.scene.ascent,
                    output.scene.descent,
                    output.scene.items.len(),
                    output.warnings.len()
                ));
                for warning in &output.warnings {
                    ui.label(format!("warning: {}", warning.message));
                }
            }
            ui.separator();
            let available = ui.available_size();
            egui::ScrollArea::both().show(ui, |ui| {
                if let Some(texture) = &self.texture {
                    let ppp = ctx.pixels_per_point();
                    let size = texture.size_vec2() / ppp;
                    let padding = ((available.x - size.x) * 0.5).max(0.0);
                    ui.horizontal(|ui| {
                        ui.add_space(padding);
                        ui.image((texture.id(), size));
                    });
                } else if self.error.is_none() {
                    ui.label("Type TeX to render a formula.");
                }
            });
        });

        if self.dirty {
            self.rebuild(ctx);
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Mathwright Viewer",
        options,
        Box::new(|_cc| Ok(Box::new(ViewerApp::new()))),
    )
}
