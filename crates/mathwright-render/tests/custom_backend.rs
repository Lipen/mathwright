//! Static RenderBackend plugin contract test.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{Engine, LayoutOptions};
use mathwright_font::FontData;
use mathwright_render::{RenderBackend, RenderOptions, render_scene};
use mathwright_scene::{GlyphItem, PathCmd, PathItem, RuleItem, Scene};

struct RecordingBackend {
    scene_width: Option<f64>,
    px_per_em: f64,
    glyphs: usize,
    rules: usize,
    paths: usize,
    first_point: Option<(f64, f64)>,
}

#[derive(Debug, PartialEq)]
struct Summary {
    scene_width: Option<f64>,
    px_per_em: f64,
    glyphs: usize,
    rules: usize,
    paths: usize,
    first_point: Option<(f64, f64)>,
}

impl RenderBackend for RecordingBackend {
    type Output = Summary;

    fn begin(&mut self, scene: &Scene, opts: &RenderOptions) {
        self.scene_width = Some(scene.width);
        self.px_per_em = opts.px_per_em;
    }

    fn glyph(&mut self, _item: &GlyphItem, outline: &[PathCmd]) {
        self.glyphs += 1;
        if self.first_point.is_none()
            && let Some(PathCmd::M(x, y)) = outline.first()
        {
            self.first_point = Some((*x, *y));
        }
    }

    fn rule(&mut self, _item: &RuleItem) {
        self.rules += 1;
    }

    fn path(&mut self, _item: &PathItem) {
        self.paths += 1;
    }

    fn finish(self) -> Result<Self::Output, mathwright_font::MathwrightError> {
        Ok(Summary {
            scene_width: self.scene_width,
            px_per_em: self.px_per_em,
            glyphs: self.glyphs,
            rules: self.rules,
            paths: self.paths,
            first_point: self.first_point,
        })
    }
}

fn engine() -> Engine {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn render_scene_dispatches_glyphs_rules_and_paths_to_custom_backend() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b} + \cancel{x}", LayoutOptions::default())
        .unwrap();
    let options = RenderOptions {
        px_per_em: 24.0,
        ..RenderOptions::default()
    };
    let backend = RecordingBackend {
        scene_width: None,
        px_per_em: 0.0,
        glyphs: 0,
        rules: 0,
        paths: 0,
        first_point: None,
    };
    let summary = render_scene(&output.scene, engine.fonts(), backend, &options).unwrap();
    assert_eq!(summary.scene_width, Some(output.scene.width));
    assert_eq!(summary.px_per_em, 24.0);
    assert!(summary.glyphs > 0);
    assert!(summary.rules > 0);
    assert!(summary.paths > 0);
    assert!(summary.first_point.is_some());

    let second = RecordingBackend {
        scene_width: None,
        px_per_em: 0.0,
        glyphs: 0,
        rules: 0,
        paths: 0,
        first_point: None,
    };
    let second_summary = render_scene(&output.scene, engine.fonts(), second, &options).unwrap();
    assert_eq!(summary, second_summary);
}
