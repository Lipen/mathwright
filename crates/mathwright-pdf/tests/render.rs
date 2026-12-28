//! Integration checks for the PDF backend using a real MATH font and layout.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use mathwright_core::{Engine, LayoutOptions};
use mathwright_pdf::{PdfOptions, PdfTextMode, render_pdf};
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

#[test]
fn text_mode_emits_type3_and_tounicode_without_root_actualtext() {
    let engine = engine();
    let output = engine
        .layout(
            r"\left(\frac{\mathbb{R}+a}{b}\right)",
            LayoutOptions::default(),
        )
        .unwrap();
    let mut path_options = PdfOptions::default();
    let path_only = render_pdf(&output.scene, engine.fonts(), &path_options).unwrap();
    let path_text = String::from_utf8_lossy(&path_only);
    assert!(!path_text.contains("/Type /Font"));

    path_options.text = PdfTextMode::Text;
    let text_pdf = render_pdf(&output.scene, engine.fonts(), &path_options).unwrap();
    let text = String::from_utf8_lossy(&text_pdf);
    assert!(text.contains("/Subtype /Type3"));
    assert!(text.contains("/ToUnicode"));
    assert!(text.contains("/FontMatrix [0.001 0 0 0.001 0 0]"));
    assert!(!text.contains("/ActualText"));
    assert_eq!(text.matches("/Span").count(), 0);

    if Command::new("qpdf").arg("--version").output().is_ok() {
        let path =
            std::env::temp_dir().join(format!("mathwright-pdf-text-{}.pdf", std::process::id()));
        std::fs::write(&path, &text_pdf).unwrap();
        let check = Command::new("qpdf")
            .arg("--check")
            .arg(&path)
            .output()
            .unwrap();
        let extracted = Command::new("pdftotext").arg(&path).arg("-").output().ok();
        let _ = std::fs::remove_file(&path);
        assert!(
            check.status.success(),
            "qpdf rejected text PDF: {}",
            String::from_utf8_lossy(&check.stderr)
        );
        if let Some(extracted) = extracted {
            let extracted = String::from_utf8_lossy(&extracted.stdout);
            assert!(
                extracted.contains('R') && extracted.contains('a') && extracted.contains('b'),
                "pdftotext returned {extracted:?}"
            );
        }
    }
}

#[test]
fn text_mode_uses_scene_text_runs_and_font_fallback() {
    let engine = engine();
    let output = engine
        .layout(r"\mathbb{R}+x", LayoutOptions::default())
        .unwrap();
    let options = PdfOptions {
        text: PdfTextMode::Text,
        ..PdfOptions::default()
    };
    let pdf = render_pdf(&output.scene, engine.fonts(), &options).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("<0052>"), "R text run must reach ToUnicode");
    assert!(text.contains("<0078>"), "x text run must reach ToUnicode");
    assert_eq!(text.matches("/Span").count(), 0);

    let mut no_runs = output.scene.clone();
    no_runs.text_runs.clear();
    let fallback = render_pdf(&no_runs, engine.fonts(), &options).unwrap();
    let fallback_text = String::from_utf8_lossy(&fallback);
    assert!(fallback_text.contains("/ToUnicode"));
    assert!(fallback_text.contains("/Subtype /Type3"));
}
