//! Core property and metamorphic tests for layout determinism and MathML roundtrips.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, LayoutOptions, Limits, ParseOptions, parse_input_text, to_math_ml_document,
};
use mathwright_font::FontData;
use mathwright_scene::{SceneFormat, serialize};
use proptest::prelude::*;

fn engine_with_lm() -> Engine {
    let path: PathBuf = [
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
fn layout_is_deterministic_finite_and_valid_for_extended_formulas() {
    let engine = engine_with_lm();
    let cases = [
        (InputFormat::Tex, r"\frac{a+b}{c} = \sqrt{x^2 + y^2}"),
        (
            InputFormat::Tex,
            r"\boxed{\colorbox{red}{x}} + \bcancel{y} + \xcancel{z} + \boldsymbol{\Gamma}",
        ),
        (
            InputFormat::TypstMath,
            "mat(augment: #1, gap: #0.5em, 1, 2; 3, 4) + attach(x, t: a, b: c, tl: 1, br: 2)",
        ),
        (
            InputFormat::MathMl,
            "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>",
        ),
    ];
    for (format, input) in cases {
        let first = engine
            .layout_with_format(input, format, LayoutOptions { display: true })
            .unwrap_or_else(|error| panic!("{format} layout failed: {error}"));
        let second = engine
            .layout_with_format(input, format, LayoutOptions { display: true })
            .unwrap_or_else(|error| panic!("{format} second layout failed: {error}"));
        first.scene.validate().unwrap();
        second.scene.validate().unwrap();
        let bytes_first = serialize(&first.scene, SceneFormat::Postcard).unwrap();
        let bytes_second = serialize(&second.scene, SceneFormat::Postcard).unwrap();
        assert_eq!(bytes_first, bytes_second, "{format}");
        assert!(first.scene.width.is_finite() && first.scene.width >= 0.0);
        assert!(first.scene.ascent.is_finite() && first.scene.descent.is_finite());
        assert!(
            !first.scene.items.is_empty(),
            "{format} produced empty scene"
        );
    }
}

#[test]
fn layout_snapshot_is_independent_of_later_engine_limit_changes() {
    let mut engine = engine_with_lm();
    let original = engine.limits().clone();
    let output = engine
        .layout(r"\frac{a+b}{c}", LayoutOptions::default())
        .unwrap();
    let bytes = serialize(&output.scene, SceneFormat::Postcard).unwrap();
    engine.set_limits(Limits {
        max_output_bytes: 1,
        ..original.clone()
    });
    let again = engine
        .layout(r"\frac{a+b}{c}", LayoutOptions::default())
        .unwrap();
    assert_eq!(
        serialize(&again.scene, SceneFormat::Postcard).unwrap(),
        bytes
    );
    engine.set_limits(original);
}

proptest! {
    #[test]
    fn tex_to_mathml_roundtrip_keeps_parsing_and_is_idempotent(
        a in "[a-zA-Z]{1,4}",
        b in "[a-zA-Z]{1,4}",
        n in 0u32..100,
    ) {
        let tex = format!("\\frac{{{a}+{n}}}{{{b}-{n}}}");
        let parsed = parse_input_text(
            &tex,
            InputFormat::Tex,
            ParseOptions::default(),
            &Limits::default(),
        ).unwrap();
        parsed.document.validate().unwrap();
        let mathml = to_math_ml_document(&parsed.document);
        prop_assert!(mathml.starts_with("<math"));
        let reparsed = parse_input_text(
            &mathml,
            InputFormat::MathMl,
            ParseOptions::default(),
            &Limits::default(),
        ).unwrap();
        reparsed.document.validate().unwrap();
        let mathml_again = to_math_ml_document(&reparsed.document);
        prop_assert_eq!(mathml_again, mathml);
    }

    #[test]
    fn core_parse_is_deterministic_for_all_formats(
        bytes in prop::collection::vec(any::<u8>(), 0..128),
    ) {
        for format in InputFormat::all() {
            let first = parse_input_text(
                &String::from_utf8_lossy(&bytes),
                *format,
                ParseOptions::default(),
                &Limits::default(),
            );
            let second = parse_input_text(
                &String::from_utf8_lossy(&bytes),
                *format,
                ParseOptions::default(),
                &Limits::default(),
            );
            prop_assert_eq!(format!("{first:?}"), format!("{second:?}"));
        }
    }
}
