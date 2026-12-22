//! Runtime extension pack tests for `Engine`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Alignment, EXTENSION_PACK_SCHEMA_VERSION, Engine, ExtensionBinding, ExtensionPack,
    ExtensionSymbol, ExtensionTarget, ExtensionTemplate, ExtensionTemplateBody, InputFormat,
    LayoutOptions, MathRole, MathwrightError, NodeKind, ParseOptions, to_math_ml_document,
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

fn runtime_pack(
    id: &str,
    prefix: &str,
    unicode_name: &str,
    version: &str,
    glyph: char,
) -> ExtensionPack {
    let symbol_id = format!("{id}.rel");
    let fraction_id = format!("{id}.frac");
    let swap_id = format!("{id}.swap");
    ExtensionPack {
        schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
        id: id.to_string(),
        version: version.to_string(),
        description: String::new(),
        dependencies: Vec::new(),
        symbols: vec![ExtensionSymbol {
            id: symbol_id.clone(),
            glyph,
            role: MathRole::Relation,
        }],
        templates: vec![
            ExtensionTemplate {
                id: fraction_id.clone(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::FencedFraction {
                    left: '[',
                    right: ']',
                    bar: true,
                }),
            },
            ExtensionTemplate {
                id: swap_id.clone(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::TemplateCall {
                    template: fraction_id.clone(),
                    arguments: vec![1, 0],
                }),
            },
        ],
        bindings: vec![
            ExtensionBinding {
                format: InputFormat::Tex,
                name: format!("{prefix}rel"),
                target: ExtensionTarget::Symbol {
                    id: symbol_id.clone(),
                },
            },
            ExtensionBinding {
                format: InputFormat::Tex,
                name: format!("{prefix}frac"),
                target: ExtensionTarget::Template { id: swap_id },
            },
            ExtensionBinding {
                format: InputFormat::Tex,
                name: format!("{prefix}lap"),
                target: ExtensionTarget::Lap {
                    align: Alignment::Center,
                },
            },
            ExtensionBinding {
                format: InputFormat::TypstMath,
                name: format!("{prefix}binom"),
                target: ExtensionTarget::Template { id: fraction_id },
            },
            ExtensionBinding {
                format: InputFormat::UnicodeMath,
                name: unicode_name.to_string(),
                target: ExtensionTarget::Symbol { id: symbol_id },
            },
        ],
    }
}

fn assert_frontend_code(error: MathwrightError, expected: &str) {
    match error {
        MathwrightError::Frontend { code, .. } => assert_eq!(code, expected),
        other => panic!("expected frontend error {expected:?}, got {other:?}"),
    }
}

fn has_identifier(node: &mathwright_core::IrNode, expected: &str) -> bool {
    let mut found = false;
    node.visit(&mut |candidate| {
        if matches!(&candidate.kind, NodeKind::Identifier { text, .. } if text == expected) {
            found = true;
        }
    });
    found
}

#[test]
fn runtime_pack_symbols_templates_and_laps_work_across_frontends() {
    let mut engine = engine_with_lm();
    engine
        .register_extension_pack(runtime_pack("runtime-a", "rt", "⋇", "1", '≔'))
        .unwrap();

    let document = engine.parse(r"\rtrel", LayoutOptions::default()).unwrap();
    let mut saw_relation = false;
    document.expression.visit(&mut |node| {
        if let NodeKind::Operator { symbol, role, .. } = &node.kind {
            assert_eq!(symbol, "≔");
            assert_eq!(*role, MathRole::Relation);
            saw_relation = true;
        }
    });
    assert!(saw_relation);
    assert!(engine.validate_input(b"\\rtrel", InputFormat::Tex).valid);

    let document = engine
        .parse(r"\rtfrac{a}{b}", LayoutOptions::default())
        .unwrap();
    let mut saw_fraction = false;
    document.expression.visit(&mut |node| {
        if let NodeKind::Fraction {
            numerator,
            denominator,
            bar,
            left,
            right,
            ..
        } = &node.kind
        {
            assert!(*bar);
            assert_eq!(*left, Some('['));
            assert_eq!(*right, Some(']'));
            assert!(has_identifier(numerator, "b"));
            assert!(has_identifier(denominator, "a"));
            saw_fraction = true;
        }
    });
    assert!(saw_fraction);

    let document = engine
        .parse(r"\rtlap{x}", LayoutOptions::default())
        .unwrap();
    let mut saw_lap = false;
    document.expression.visit(&mut |node| {
        if matches!(&node.kind, NodeKind::Lap { .. }) {
            saw_lap = true;
        }
    });
    assert!(saw_lap);

    let typst = engine
        .parse_input_text(
            "rtbinom(a, b)",
            InputFormat::TypstMath,
            ParseOptions::default(),
        )
        .unwrap();
    let mut saw_typst_fraction = false;
    typst.document.expression.visit(&mut |node| {
        if let NodeKind::Fraction {
            numerator,
            denominator,
            left,
            right,
            ..
        } = &node.kind
        {
            assert_eq!(*left, Some('['));
            assert_eq!(*right, Some(']'));
            assert!(has_identifier(numerator, "a"));
            assert!(has_identifier(denominator, "b"));
            saw_typst_fraction = true;
        }
    });
    assert!(saw_typst_fraction);

    let unicodemath = engine
        .parse_input_text("⋇", InputFormat::UnicodeMath, ParseOptions::default())
        .unwrap();
    let mut saw_unicode_relation = false;
    unicodemath.document.expression.visit(&mut |node| {
        if let NodeKind::Operator { symbol, role, .. } = &node.kind {
            assert_eq!(symbol, "≔");
            assert_eq!(*role, MathRole::Relation);
            saw_unicode_relation = true;
        }
    });
    assert!(saw_unicode_relation);
}

#[test]
fn runtime_pack_cache_key_tracks_registry_and_order_is_deterministic() {
    let mut engine = engine_with_lm();
    engine
        .register_extension_pack(runtime_pack("runtime-a", "rt", "⋇", "1", '≔'))
        .unwrap();
    let first = engine
        .layout(r"x \rtrel y", LayoutOptions::default())
        .unwrap();
    let first_bytes = serialize(&first.scene, SceneFormat::Postcard).unwrap();
    let first_mathml = to_math_ml_document(
        &engine
            .parse(r"x \rtrel y", LayoutOptions::default())
            .unwrap(),
    );
    assert!(first_mathml.contains('≔'));

    engine
        .set_extension_packs([runtime_pack("runtime-a", "rt", "⋇", "2", '≕')])
        .unwrap();
    let second = engine
        .layout(r"x \rtrel y", LayoutOptions::default())
        .unwrap();
    let second_bytes = serialize(&second.scene, SceneFormat::Postcard).unwrap();
    assert_ne!(first_bytes, second_bytes);
    let second_mathml = to_math_ml_document(
        &engine
            .parse(r"x \rtrel y", LayoutOptions::default())
            .unwrap(),
    );
    assert!(second_mathml.contains('≕'));
    assert_ne!(first_mathml, second_mathml);

    let pack_a = runtime_pack("pack-a", "ra", "⋇", "1", '≔');
    let pack_b = runtime_pack("pack-b", "rb", "⋈", "1", '≕');
    let mut left = engine_with_lm();
    left.set_extension_packs([pack_b.clone(), pack_a.clone()])
        .unwrap();
    let mut right = engine_with_lm();
    right.set_extension_packs([pack_a, pack_b]).unwrap();
    assert_eq!(
        left.extension_registry().fingerprint(),
        right.extension_registry().fingerprint()
    );
    let left_body = left
        .layout(r"x \rarel y", LayoutOptions::default())
        .unwrap();
    let right_body = right
        .layout(r"x \rarel y", LayoutOptions::default())
        .unwrap();
    assert_eq!(
        serialize(&left_body.scene, SceneFormat::Postcard).unwrap(),
        serialize(&right_body.scene, SceneFormat::Postcard).unwrap()
    );

    let conflict = engine
        .register_extension_pack(runtime_pack("runtime-a", "rt", "⋇", "3", '≔'))
        .unwrap_err();
    assert_frontend_code(conflict, "extension_invalid");
    let builtin_conflict = engine
        .register_extension_pack(runtime_pack("mathtools", "rt", "⋇", "9", '≔'))
        .unwrap_err();
    assert_frontend_code(builtin_conflict, "extension_invalid");
}
