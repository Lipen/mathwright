//! Engine preamble tests: macro parsing, layout, cache invalidation and validation.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, LayoutOptions, MathVariant, MathwrightError, NodeKind, ParseOptions,
    to_math_ml_document,
};
use mathwright_font::FontData;
use mathwright_scene::{SceneFormat, serialize};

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
fn engine_preamble_parses_macros_operators_and_validation() {
    let mut engine = engine_with_lm();
    let preamble = engine
        .compile_preamble(
            r"\newcommand{\R}{\mathbb{R}}\DeclareMathOperator{\Var}{Var}\def\double#1{#1#1}",
        )
        .unwrap();
    assert!(!preamble.is_empty());
    assert!(engine.preamble().is_empty());

    let document = engine
        .parse_with_preamble(
            r"\Var(X) \subset \R + \double{x}",
            LayoutOptions::default(),
            &preamble,
        )
        .unwrap();
    let mathml = to_math_ml_document(&document);
    assert!(mathml.contains("Var"));
    assert!(mathml.contains("R"));
    let mut saw_operator = false;
    let mut saw_style = false;
    let mut identifiers = 0usize;
    document.expression.visit(&mut |node| match &node.kind {
        NodeKind::OperatorName { name, .. } if name == "Var" => saw_operator = true,
        NodeKind::Style {
            variant: MathVariant::DoubleStruck,
            ..
        } => saw_style = true,
        NodeKind::Identifier { text, .. } if text == "x" => identifiers += 1,
        _ => {}
    });
    assert!(saw_operator);
    assert!(saw_style);
    assert_eq!(identifiers, 2);

    engine.set_preamble(preamble);
    assert!(engine.validate_input(br"\R", InputFormat::Tex).valid);
    assert!(engine.validate_input(br"\Var(X)", InputFormat::Tex).valid);
    let inspection = engine.inspect(r"\R", LayoutOptions::default()).unwrap();
    let mut inspected_style = false;
    inspection.document.expression.visit(&mut |node| {
        if matches!(
            node.kind,
            NodeKind::Style {
                variant: MathVariant::DoubleStruck,
                ..
            }
        ) {
            inspected_style = true;
        }
    });
    assert!(inspected_style);
    let measured = engine.measure(r"\R", LayoutOptions::default()).unwrap();
    assert!(measured.width > 0.0);
}

#[test]
fn preamble_changes_invalidate_cache_and_explicit_context_does_not_mutate_engine() {
    let mut engine = engine_with_lm();
    let preamble_a = engine.compile_preamble(r"\newcommand{\sym}{a}").unwrap();
    let preamble_b = engine.compile_preamble(r"\newcommand{\sym}{b}").unwrap();
    let first = engine
        .layout_with_preamble(r"\sym", LayoutOptions::default(), &preamble_a)
        .unwrap();
    let second = engine
        .layout_with_preamble(r"\sym", LayoutOptions::default(), &preamble_b)
        .unwrap();
    assert_ne!(
        serialize(&first.scene, SceneFormat::Postcard).unwrap(),
        serialize(&second.scene, SceneFormat::Postcard).unwrap()
    );
    assert!(engine.preamble().is_empty());
    assert!(
        engine
            .parse_input(br"\sym", InputFormat::Tex, ParseOptions::default(),)
            .is_err()
    );

    engine.set_preamble(preamble_a.clone());
    let cached = engine.layout(r"\sym", LayoutOptions::default()).unwrap();
    assert_eq!(
        serialize(&cached.scene, SceneFormat::Postcard).unwrap(),
        serialize(&first.scene, SceneFormat::Postcard).unwrap()
    );
    engine.set_preamble(engine.compile_preamble("").unwrap());
    assert!(engine.layout(r"\sym", LayoutOptions::default()).is_err());
}

#[test]
fn invalid_preamble_returns_structured_frontend_error() {
    let engine = engine_with_lm();
    let error = engine
        .compile_preamble(r"\newcommand{\a}{x}\newcommand{\a}{y}")
        .unwrap_err();
    match error {
        MathwrightError::Frontend { code, format, .. } => {
            assert_eq!(code, "invalid_argument");
            assert_eq!(format.as_deref(), Some("tex"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn equal_preamble_reinstall_is_noop_and_non_tex_formats_are_unchanged() {
    let mut engine = engine_with_lm();
    let preamble = engine
        .compile_preamble(r"\newcommand{\R}{\mathbb{R}}")
        .unwrap();
    engine.set_preamble(preamble.clone());
    let first = engine
        .layout(r"\R", LayoutOptions::default())
        .map(|output| serialize(&output.scene, SceneFormat::Postcard).unwrap())
        .unwrap();
    engine.set_preamble(preamble);
    let second = engine
        .layout(r"\R", LayoutOptions::default())
        .map(|output| serialize(&output.scene, SceneFormat::Postcard).unwrap())
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(
        engine.preamble().fingerprint(),
        engine
            .compile_preamble(r"\newcommand{\R}{\mathbb{R}}")
            .unwrap()
            .fingerprint()
    );

    let mathml = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
    let baseline_engine = engine_with_lm();
    let baseline = baseline_engine
        .layout_with_format(mathml, InputFormat::MathMl, LayoutOptions::default())
        .map(|output| serialize(&output.scene, SceneFormat::Postcard).unwrap())
        .unwrap();
    let with_preamble = engine
        .layout_with_format(mathml, InputFormat::MathMl, LayoutOptions::default())
        .map(|output| serialize(&output.scene, SceneFormat::Postcard).unwrap())
        .unwrap();
    assert_eq!(baseline, with_preamble);
}
