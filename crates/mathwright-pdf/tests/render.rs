//! Integration checks for the PDF backend using a real MATH font and layout.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use mathwright_core::{Engine, LayoutOptions};
use mathwright_pdf::{PdfOptions, render_pdf};
use mathwright_scene::Color;

fn engine() -> Engine {
    let font_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fonts/latinmodern-math.otf");
    let bytes: Arc<[u8]> = Arc::from(std::fs::read(&font_path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", bytes).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn renders_labelled_formula_and_passes_qpdf_when_available() {
    let engine = engine();
    let output = engine
        .layout(
            r"\frac{a+b}{c} = \sqrt{x^2 + y^2}",
            LayoutOptions { display: true },
        )
        .unwrap();
    let options = PdfOptions {
        pt_per_em: 24.0,
        padding_pt: 10.0,
        default_color: Color::BLACK,
        background: Some(Color::rgb(255, 255, 255)),
        title: Some("quadratic".to_string()),
        ..PdfOptions::default()
    };
    let pdf = render_pdf(&output.scene, engine.fonts(), &options).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.starts_with("%PDF-1.7\n"));
    assert!(text.contains("/Title (quadratic)"));
    assert!(text.contains("/MediaBox [0 0 "));
    assert!(text.contains(" c\n"));
    assert!(text.ends_with("%%EOF\n"));
    if Command::new("qpdf").arg("--version").output().is_ok() {
        let path =
            std::env::temp_dir().join(format!("mathwright-pdf-check-{}.pdf", std::process::id()));
        std::fs::write(&path, &pdf).unwrap();
        let status = Command::new("qpdf")
            .arg("--check")
            .arg(&path)
            .status()
            .unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(status.success(), "qpdf rejected generated PDF");
    }
}

#[test]
fn renders_new_tex_constructs_with_fills_and_strokes() {
    let engine = engine();
    let output = engine
        .layout(
            r"\colorbox{#ff000080}{\xcancel{x}} \quad \left( a \middle| \frac{b}{c} \right) \quad \cfrac[l]{a}{b}",
            LayoutOptions { display: true },
        )
        .unwrap();
    let options = PdfOptions {
        pt_per_em: 20.0,
        padding_pt: 6.0,
        default_color: Color::BLACK,
        background: None,
        title: Some("subset".to_string()),
        ..PdfOptions::default()
    };
    let pdf = render_pdf(&output.scene, engine.fonts(), &options).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.starts_with("%PDF-1.7\n"));
    assert!(text.contains("/ExtGState"));
    assert!(text.contains(" re\n"));
    assert!(text.contains("S\nQ\n"));
    assert!(text.ends_with("%%EOF\n"));
    if Command::new("qpdf").arg("--version").output().is_ok() {
        let path =
            std::env::temp_dir().join(format!("mathwright-pdf-subset-{}.pdf", std::process::id()));
        std::fs::write(&path, &pdf).unwrap();
        let status = Command::new("qpdf")
            .arg("--check")
            .arg(&path)
            .status()
            .unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(status.success(), "qpdf rejected generated PDF");
    }
}

#[test]
fn fixed_page_size_and_zero_scene_render() {
    let engine = engine();
    let output = engine.layout("", LayoutOptions { display: true }).unwrap();
    let options = PdfOptions {
        page_size: Some([200.0, 120.0]),
        ..PdfOptions::default()
    };
    let pdf = render_pdf(&output.scene, engine.fonts(), &options).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/MediaBox [0 0 200 120]"));
    assert!(text.contains("/Resources << >>"));
    assert!(text.contains("/Length "));
}
