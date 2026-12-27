//! Integration tests for `mathwright-speech`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use mathwright_contract::PUBLIC_SCHEMAS;
use mathwright_core::{InputFormat, Limits, ParseOptions, parse_input_text, parse_tex_ir};
use mathwright_speech::{
    SPEECH_SCHEMA_VERSION, SpeechCancellationKind, SpeechDocument, SpeechGridKind, SpeechKind,
    SpeechRole, to_english_text, to_speech_document,
};
use proptest::prelude::*;

const CORPUS: &[(&str, &str)] = &[
    ("energy-mass", "e = mc^2"),
    ("fraction", "\\frac{a+b}{c}"),
    ("nested-fraction", "\\frac{1}{1+\\frac{1}{x}}"),
    ("square-root", "\\sqrt{x}"),
    ("cube-root", "\\sqrt[3]{x^2+1}"),
    ("scripts", "x_i^j"),
    ("subscript-group", "x_{i+1}"),
    ("sum", "\\sum_{i=1}^{n} i"),
    ("integral", "\\int_0^1 x^2 dx"),
    ("product", "\\prod_{k=1}^n a_k"),
    ("limit", "\\lim_{x \\to 0} \\frac{\\sin x}{x}"),
    ("trig-identity", "\\sin^2 x + \\cos^2 x = 1"),
    (
        "cases",
        "f(x) = \\begin{cases} x^2 & x \\ge 0 \\\\ -x & x < 0 \\end{cases}",
    ),
    ("matrix", "\\begin{matrix} a & b \\\\ c & d \\end{matrix}"),
    (
        "pmatrix",
        "\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}",
    ),
    ("fenced-fraction", "\\left( \\frac{a}{b} \\right)"),
    ("middle-delimiter", "\\left\\{ x \\middle| x > 0 \\right\\}"),
    ("accents", "\\hat{x} + \\overline{y} + \\vec{z}"),
    ("overbrace", "\\overbrace{a+b}^{n}"),
    ("underbrace", "\\underbrace{x_1 + \\cdots + x_n}_{n}"),
    ("text", "\\text{if } x > 0"),
    ("color", "\\color{red}{x + y}"),
    ("phantom", "\\phantom{x} + y"),
    ("boxed", "\\boxed{x^2 + y^2}"),
    ("stretchy-arrow", "\\xrightarrow{f} y"),
    ("operator-name", "\\operatorname{rank}(A)"),
    ("binomial", "\\binom{n}{k}"),
    (
        "aligned",
        "\\begin{aligned} a &= b \\\\ c &= d \\end{aligned}",
    ),
    ("absolute-value", "\\left| x \\right|"),
];

fn parse(tex: &str) -> mathwright_ir::MathIrDocument {
    parse_tex_ir(tex, &Limits::default(), true).unwrap()
}

fn speech(tex: &str) -> SpeechDocument {
    to_speech_document(&parse(tex))
}

fn speech_from_input(input: &str, format: InputFormat) -> SpeechDocument {
    let parsed = parse_input_text(
        input,
        format,
        ParseOptions { display: true },
        &Limits::default(),
    )
    .unwrap();
    to_speech_document(&parsed.document)
}

fn english(tex: &str) -> String {
    to_english_text(&speech(tex))
}

fn find_kind(
    node: &mathwright_speech::SpeechNode,
    predicate: &impl Fn(&SpeechKind) -> bool,
) -> bool {
    predicate(&node.kind)
        || node
            .children
            .iter()
            .any(|child| find_kind(child, predicate))
}

#[test]
fn all_corpus_documents_validate_and_round_trip() {
    for (name, tex) in CORPUS {
        let document = speech(tex);
        assert_eq!(document.schema_version, SPEECH_SCHEMA_VERSION, "{name}");
        document.validate().unwrap_or_else(|error| {
            panic!("speech document for {name} failed validation: {error}")
        });
        let json = document
            .to_json()
            .unwrap_or_else(|error| panic!("speech JSON for {name} failed: {error}"));
        let decoded = SpeechDocument::from_json(&json)
            .unwrap_or_else(|error| panic!("speech JSON for {name} failed to decode: {error}"));
        assert_eq!(decoded, document, "{name}");
        assert!(
            !find_kind(&document.root, &|kind| matches!(
                kind,
                SpeechKind::Fallback { .. }
            )),
            "{name} produced a fallback node"
        );
    }
}

#[test]
fn semantic_normalization_matches_ir_patterns() {
    let binomial = speech("\\binom{n}{k}");
    assert!(find_kind(&binomial.root, &|kind| matches!(
        kind,
        SpeechKind::Binomial
    )));

    let set_builder = speech("\\left\\{ x \\middle| x > 0 \\right\\}");
    assert!(find_kind(&set_builder.root, &|kind| matches!(
        kind,
        SpeechKind::SetBuilder
    )));

    let absolute = speech("\\left| x \\right|");
    assert!(find_kind(&absolute.root, &|kind| matches!(
        kind,
        SpeechKind::AbsoluteValue
    )));

    let overbrace = speech("\\overbrace{a+b}^{n}");
    assert!(find_kind(&overbrace.root, &|kind| matches!(
        kind,
        SpeechKind::Brace {
            over: true,
            has_annotation: true
        }
    )));

    let underbrace = speech("\\underbrace{a+b}_{n}");
    assert!(find_kind(&underbrace.root, &|kind| matches!(
        kind,
        SpeechKind::Brace {
            over: false,
            has_annotation: true
        }
    )));

    let boxed = speech("\\boxed{x^2}");
    assert!(find_kind(&boxed.root, &|kind| matches!(
        kind,
        SpeechKind::Boxed
    )));

    let cancelled = speech("\\cancel{x+1}");
    assert!(find_kind(&cancelled.root, &|kind| matches!(
        kind,
        SpeechKind::Cancelled { .. }
    )));

    let matrix = speech("\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}");
    assert!(find_kind(&matrix.root, &|kind| matches!(
        kind,
        SpeechKind::Grid {
            kind: SpeechGridKind::Matrix {
                left: Some(_),
                right: Some(_)
            },
            rows: 2,
            columns: 2
        }
    )));

    let phantom = speech("\\phantom{x}");
    assert!(find_kind(&phantom.root, &|kind| matches!(
        kind,
        SpeechKind::Elided
    )));
}

#[test]
fn annotations_middle_delimiters_and_attachments_are_preserved() {
    let over = speech("\\overset{a}{b}");
    assert!(find_kind(&over.root, &|kind| matches!(
        kind,
        SpeechKind::Over { .. }
    )));
    assert_eq!(english("\\overset{a}{b}"), "b with a above");

    let under = speech("\\underset{a}{b}");
    assert!(find_kind(&under.root, &|kind| matches!(
        kind,
        SpeechKind::Under { .. }
    )));
    assert_eq!(english("\\underset{a}{b}"), "b with a below");

    let fenced = speech("\\left( a \\middle| b \\right)");
    assert!(find_kind(&fenced.root, &|kind| matches!(
        kind,
        SpeechKind::Fenced { .. }
    )));
    assert_eq!(
        english("\\left( a \\middle| b \\right)"),
        "open parenthesis a vertical bar b close parenthesis"
    );

    let attach = speech_from_input("attach(x, t: a, b: b)", InputFormat::TypstMath);
    assert!(find_kind(&attach.root, &|kind| matches!(
        kind,
        SpeechKind::Attach { slots } if slots == &["top".to_string(), "bottom".to_string()]
    )));
    assert_eq!(to_english_text(&attach), "x with top a, bottom b");
}

#[test]
fn english_renderer_covers_corpus_without_empty_output() {
    for (name, tex) in CORPUS {
        let text = english(tex);
        assert!(!text.trim().is_empty(), "{name} rendered empty speech");
        assert!(!text.contains("unsupported"), "{name}: {text}");
    }
    assert_eq!(english("\\binom{n}{k}"), "n choose k");
    assert_eq!(
        english("\\left\\{ x \\middle| x > 0 \\right\\}"),
        "the set of all x such that x is greater than 0"
    );
    assert_eq!(english("\\left| x \\right|"), "the absolute value of x");
    assert_eq!(
        english("\\lim_{x \\to 0} \\frac{\\sin x}{x}"),
        "the limit as x approaches 0 of the fraction with numerator sine of x and denominator x"
    );
    assert_eq!(
        english("\\sum_{i=1}^{n} i"),
        "the sum from i equals 1 to n of i"
    );
    assert_eq!(
        english("\\int_0^1 x^2 dx"),
        "the integral from 0 to 1 of x squared d x"
    );
    assert_eq!(
        english("\\sin^2 x + \\cos^2 x = 1"),
        "sine squared of x plus cosine squared of x equals 1"
    );
    assert_eq!(english("\\operatorname{rank}(A)"), "rank of A");
    assert_eq!(
        english("\\boxed{x^2 + y^2}"),
        "boxed x squared plus y squared"
    );
    assert_eq!(english("\\cancel{x+1}"), "cancelled x plus 1");
    assert_eq!(
        english("\\overbrace{a+b}^{n}"),
        "a plus b with overbrace labeled n"
    );
    assert_eq!(
        english("\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}"),
        "the 2 by 2 matrix. row 1: 1, 2. row 2: 3, 4"
    );
    assert_eq!(
        english("\\begin{cases} a & b \\\\ c & d \\end{cases}"),
        "the 2 cases. case 1: a if b. case 2: c if d"
    );
    assert_eq!(
        english("\\begin{aligned} a &= b \\\\ c &= d \\end{aligned}"),
        "the aligned equations. row 1: a equals b. row 2: c equals d"
    );
    assert_eq!(
        english("\\xrightarrow{f} y"),
        "the right arrow with f above y"
    );
    assert_eq!(english("\\sin x"), "sine of x");
    assert_eq!(english("\\sin^2 x"), "sine squared of x");
    assert_eq!(
        english("\\sqrt[3]{x^2+1}"),
        "the cube root of x squared plus 1"
    );
    assert_eq!(
        english("\\frac{a+b}{c}"),
        "the fraction with numerator a plus b and denominator c"
    );
    assert_eq!(english("\\text{if } x > 0"), "if x is greater than 0");
    assert_eq!(english("\\color{red}{x + y}"), "x plus y");
    assert_eq!(english("\\phantom{x} + y"), "plus y");
}

#[test]
fn speech_nodes_reference_ir_nodes_and_valid_spans() {
    for (name, tex) in CORPUS {
        let ir = parse(tex);
        let mut ir_ids = std::collections::BTreeSet::new();
        ir.expression.visit(&mut |node| {
            ir_ids.insert(node.id);
        });
        let document = to_speech_document(&ir);
        document.root.visit(&mut |node| {
            if let Some(id) = node.node {
                assert!(ir_ids.contains(&id), "{name}: speech id {id} not in IR");
            }
            if let Some(span) = node.span {
                assert!(span.start <= span.end, "{name}: reversed span");
                assert!(
                    span.end <= tex.len(),
                    "{name}: span {}..{} exceeds source length {}",
                    span.start,
                    span.end,
                    tex.len()
                );
            }
        });
    }
}

#[test]
fn schema_registers_every_speech_kind_and_contract_entry() {
    let schema_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../website/assets/schemas/speech-1.json");
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(schema_path).unwrap()).unwrap();
    assert_eq!(
        schema["properties"]["schema_version"]["const"],
        SPEECH_SCHEMA_VERSION
    );
    assert_eq!(schema["properties"]["root"]["$ref"], "#/$defs/node");
    assert!(
        PUBLIC_SCHEMAS
            .iter()
            .any(|(wire, file)| { *wire == SPEECH_SCHEMA_VERSION && *file == "speech-1.json" })
    );

    let sample_kinds = vec![
        SpeechKind::Sequence,
        SpeechKind::Token {
            role: SpeechRole::Identifier,
            text: "x".to_string(),
        },
        SpeechKind::Fraction,
        SpeechKind::Binomial,
        SpeechKind::Radical { has_degree: false },
        SpeechKind::Scripts {
            has_subscript: false,
            has_superscript: false,
        },
        SpeechKind::Fenced {
            left: None,
            right: None,
        },
        SpeechKind::Middle { glyph: None },
        SpeechKind::AbsoluteValue,
        SpeechKind::SetBuilder,
        SpeechKind::Grid {
            kind: SpeechGridKind::Array,
            rows: 0,
            columns: 0,
        },
        SpeechKind::GridRow,
        SpeechKind::GridCell,
        SpeechKind::Accent {
            name: "hat".to_string(),
        },
        SpeechKind::Brace {
            over: true,
            has_annotation: false,
        },
        SpeechKind::Over {
            role: "ordinary".to_string(),
        },
        SpeechKind::Under {
            role: "ordinary".to_string(),
        },
        SpeechKind::Attach { slots: Vec::new() },
        SpeechKind::StretchyArrow {
            symbol: "→".to_string(),
            has_below: false,
        },
        SpeechKind::Boxed,
        SpeechKind::Cancelled {
            kind: SpeechCancellationKind::Single,
        },
        SpeechKind::Transparent,
        SpeechKind::Elided,
        SpeechKind::Fallback {
            kind: "future".to_string(),
        },
    ];
    let rust_kinds: BTreeSet<String> = sample_kinds
        .iter()
        .map(|kind| {
            serde_json::to_value(kind).unwrap()["type"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    let schema_kinds: BTreeSet<String> = schema["$defs"]["kind"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            entry["properties"]["type"]["const"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(rust_kinds, schema_kinds);
}

#[test]
fn speech_document_from_json_rejects_invalid_shape() {
    let invalid_version = r#"{"schema_version":"speech/2","root":{"node":null,"span":null,"kind":{"type":"sequence"},"children":[]}}"#;
    assert!(SpeechDocument::from_json(invalid_version).is_err());

    let duplicate_id = r#"{
      "schema_version":"speech/1",
      "root":{"node":1,"span":null,"kind":{"type":"sequence"},"children":[
        {"node":1,"span":null,"kind":{"type":"token","role":"identifier","text":"x"},"children":[]}
      ]}
    }"#;
    assert!(SpeechDocument::from_json(duplicate_id).is_err());

    let bad_fraction = r#"{
      "schema_version":"speech/1",
      "root":{"node":1,"span":null,"kind":{"type":"fraction"},"children":[]}
    }"#;
    assert!(SpeechDocument::from_json(bad_fraction).is_err());
}

#[test]
fn english_renders_fallback() {
    let document = SpeechDocument::new(mathwright_speech::SpeechNode {
        node: None,
        span: None,
        kind: SpeechKind::Fallback {
            kind: "future_node".to_string(),
        },
        children: Vec::new(),
    });
    assert_eq!(to_english_text(&document), "unsupported future_node");
}

proptest! {
    #[test]
    fn parsed_tex_never_panics_or_produces_invalid_speech(input in "[a-zA-Z0-9(){}\\[\\]+\\-_^/*=.,: ]{0,48}") {
        if let Ok(document) = parse_tex_ir(&input, &Limits::default(), true) {
            let speech = to_speech_document(&document);
            prop_assert!(speech.validate().is_ok());
            let _ = to_english_text(&speech);
            prop_assert!(speech.to_json().is_ok());
        }
    }
}
