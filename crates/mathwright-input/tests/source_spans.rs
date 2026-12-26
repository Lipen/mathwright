//! Source span and source map coverage across all seven input frontends.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{
    AST_JSON_SCHEMA_VERSION, InputFormat, InputLimits, ParseOptions, parse_with_format,
};
use mathwright_ir::{IrNode, MathIrDocument};

fn collect_nodes<'a>(node: &'a IrNode, out: &mut Vec<&'a IrNode>) {
    out.push(node);
    node.visit_children(&mut |child| collect_nodes(child, out));
}

fn assert_spans_cover_nodes(document: &MathIrDocument, input: &str) {
    let mut nodes = Vec::new();
    collect_nodes(&document.expression, &mut nodes);
    assert!(!nodes.is_empty());
    for node in &nodes {
        let span = node
            .span
            .unwrap_or_else(|| panic!("node {} ({:?}) is missing a span", node.id, node.kind));
        assert!(span.start <= span.end, "reversed span on node {}", node.id);
        assert!(
            span.end <= input.len(),
            "span {:?} exceeds input length {} on node {}",
            span,
            input.len(),
            node.id
        );
    }
    for node in &nodes {
        let span = node.span.unwrap();
        assert!(
            document
                .source_map
                .iter()
                .any(|entry| entry.node_id == node.id && entry.span == span),
            "source_map misses node {} span {:?}",
            node.id,
            span
        );
    }
}

#[test]
fn all_frontends_cover_node_spans_and_source_map() {
    let cases: Vec<(InputFormat, String)> = vec![
        (InputFormat::Tex, r"\frac{a+b}{c}".to_string()),
        (InputFormat::TypstMath, "frac(a + b, c)".to_string()),
        (InputFormat::UnicodeMath, "x+y".to_string()),
        (InputFormat::AsciiMath, "(a+b)/c".to_string()),
        (
            InputFormat::MathMl,
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>".to_string(),
        ),
        (
            InputFormat::Omml,
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#.to_string(),
        ),
        (
            InputFormat::AstJson,
            format!(
                r#"{{"input_schema":"{AST_JSON_SCHEMA_VERSION}","expression":{{"id":0,"kind":{{"type":"number","text":"1","variant":"normal","role":"ordinary"}},"span":{{"start":0,"end":1}}}}}}"#
            ),
        ),
    ];
    for (format, input) in cases {
        let parsed = parse_with_format(
            input.as_bytes(),
            format,
            &ParseOptions { display: false },
            &InputLimits::default(),
        )
        .unwrap_or_else(|error| panic!("{format:?} parse failed: {error:?}"));
        assert_spans_cover_nodes(&parsed.document, &input);
        assert!(
            !parsed.document.source_map.is_empty(),
            "{format:?} produced no source_map entries"
        );
    }
}

#[test]
fn tex_group_braces_preserve_inner_atom_span() {
    let input = "{x}";
    let parsed = parse_with_format(
        input.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    let mut found = None;
    parsed.document.expression.visit(&mut |node| {
        if matches!(node.kind, mathwright_ir::NodeKind::Identifier { .. }) {
            found = node.span;
        }
    });
    assert_eq!(found, mathwright_ir::SourceSpan::new(1, 2));
}
