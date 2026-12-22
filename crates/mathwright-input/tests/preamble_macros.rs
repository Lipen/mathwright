//! Bounded TeX preamble macro tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{
    InputFormat, InputLimitKind, InputLimits, ParseOptions, Preamble, TexExtensions, TexFrontend,
    parse_with_preamble,
};
use mathwright_ir::NodeKind;
use mathwright_ir::{IrNode, MathVariant};

fn parse_tex(tex: &str, preamble_source: &str) -> (mathwright_input::ParsedInput, String) {
    let limits = InputLimits::default();
    let preamble = Preamble::parse(preamble_source, &limits).unwrap();
    let parsed = parse_with_preamble(
        tex.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &limits,
        &preamble,
    )
    .unwrap();
    let json = parsed.document.to_json().unwrap();
    (parsed, json)
}

fn visit_nodes<'a>(node: &'a IrNode, nodes: &mut Vec<&'a IrNode>) {
    nodes.push(node);
    node.visit_children(&mut |child| visit_nodes(child, nodes));
}

fn contains_identifier(node: &IrNode, expected: &str) -> bool {
    let mut found = false;
    node.visit(&mut |child| {
        if let NodeKind::Identifier { text, .. } = &child.kind
            && text == expected
        {
            found = true;
        }
    });
    found
}

#[test]
fn newcommand_def_and_nested_expansion_work_with_spans() {
    let preamble = r"
        \newcommand{\R}{\mathbb{R}}
        \newcommand{\pair}[2]{(#1, #2)}
        \def\double#1{#1#1}
    ";
    let tex = r"\R + \pair{a}{b} + \double{x}";
    let (parsed, json) = parse_tex(tex, preamble);
    assert!(json.contains("double_struck"));
    let mut nodes = Vec::new();
    visit_nodes(&parsed.document.expression, &mut nodes);
    assert!(nodes.iter().any(|node| matches!(
        &node.kind,
        NodeKind::Style { body, variant: MathVariant::DoubleStruck }
            if contains_identifier(body, "R")
    )));
    assert_eq!(
        nodes
            .iter()
            .filter(|node| matches!(&node.kind, NodeKind::Identifier { text, .. } if text == "x"))
            .count(),
        2
    );
    assert!(
        parsed
            .document
            .source_map
            .iter()
            .all(|entry| { entry.span.start <= tex.len() && entry.span.end <= tex.len() })
    );
    assert!(
        parsed
            .document
            .source_map
            .iter()
            .all(|entry| entry.span.start <= entry.span.end)
    );
}

#[test]
fn macro_errors_map_to_invocation_spans() {
    let limits = InputLimits::default();
    let preamble = Preamble::parse(r"\newcommand{\bad}{\unknowncommand}", &limits).unwrap();
    let tex = r"x + \bad";
    let error = parse_with_preamble(
        tex.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &limits,
        &preamble,
    )
    .unwrap_err();
    assert_eq!(error.code, "unsupported");
    let invocation = tex.find(r"\bad").unwrap();
    assert_eq!(error.span.unwrap().start, invocation);
}

#[test]
fn invalid_definitions_are_rejected_deterministically() {
    let limits = InputLimits::default();
    let duplicate = Preamble::parse(r"\newcommand{\a}{x}\newcommand{\a}{y}", &limits).unwrap_err();
    assert_eq!(duplicate.code, "invalid_argument");
    let bad_arity = Preamble::parse(r"\newcommand{\a}[2]{#3}", &limits).unwrap_err();
    assert_eq!(bad_arity.code, "parse");
    let optional = Preamble::parse(r"\newcommand{\a}[1][x]{#1}", &limits).unwrap_err();
    assert_eq!(optional.code, "unsupported");
    let delimited = Preamble::parse(r"\def\a#1,#2{#1}", &limits).unwrap_err();
    assert_eq!(delimited.code, "unsupported");
    let unknown = Preamble::parse(r"\usepackage{amsmath}", &limits).unwrap_err();
    assert_eq!(unknown.code, "unsupported");
}

#[test]
fn recursive_macros_and_expansion_size_respect_limits() {
    let limits = InputLimits {
        max_recursion_depth: 4,
        ..InputLimits::default()
    };
    let recursive = Preamble::parse(r"\def\a{\a}", &limits).unwrap();
    let error = parse_with_preamble(
        b"\\a",
        InputFormat::Tex,
        &ParseOptions::default(),
        &limits,
        &recursive,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    assert_eq!(
        error
            .details
            .as_ref()
            .and_then(|details| details.get("limit_kind"))
            .and_then(serde_json::Value::as_str),
        Some(InputLimitKind::RecursionDepth.as_str())
    );
    let small = InputLimits {
        max_input_bytes: 40,
        ..InputLimits::default()
    };
    let preamble = Preamble::parse(r"\newcommand{\w}{\frac{a}{b}}", &small).unwrap();
    let error = parse_with_preamble(
        b"\\w\\w\\w\\w",
        InputFormat::Tex,
        &ParseOptions::default(),
        &small,
        &preamble,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn declare_math_operator_and_star_preserve_limits_flag() {
    let preamble = r"
        % comments are ignored and offsets stay stable
        \DeclareMathOperator{\Var}{Var}
        \DeclareMathOperator*{\argmax}{argmax}
    ";
    let (parsed, _) = parse_tex(r"\Var(X) + \argmax_{x} f(x)", preamble);
    let mut nodes = Vec::new();
    visit_nodes(&parsed.document.expression, &mut nodes);
    let var = nodes.iter().find_map(|node| match &node.kind {
        NodeKind::OperatorName {
            name,
            limits_default,
            ..
        } if name == "Var" => Some(*limits_default),
        _ => None,
    });
    let argmax = nodes.iter().find_map(|node| match &node.kind {
        NodeKind::OperatorName {
            name,
            limits_default,
            ..
        } if name == "argmax" => Some(*limits_default),
        _ => None,
    });
    assert_eq!(var, Some(false));
    assert_eq!(argmax, Some(true));
}

#[test]
fn renewcommand_and_providecommand_follow_tex_rules() {
    let limits = InputLimits::default();
    let preamble = Preamble::parse(
        r"\newcommand{\R}{a}% replaced
\renewcommand{\R}{\mathbb{R}}\providecommand{\R}{nope}",
        &limits,
    )
    .unwrap();
    let parsed = TexFrontend::parse_text_with_extensions_and_preamble(
        r"\R",
        &ParseOptions::default(),
        &limits,
        TexExtensions::DEFAULT,
        &preamble,
    )
    .unwrap();
    let json = parsed.document.to_json().unwrap();
    assert!(json.contains("double_struck"));
    let missing = Preamble::parse(r"\renewcommand{\missing}{x}", &limits).unwrap_err();
    assert_eq!(missing.code, "invalid_argument");
}
