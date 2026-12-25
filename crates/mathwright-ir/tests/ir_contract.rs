//! Contract tests for canonical Math IR schema, validation and JSON roundtrip.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_ir::{
    AccentSpec, Diagnostic, DiagnosticSeverity, DiagnosticStage, IrNode, LimitsPlacement,
    MATH_IR_SCHEMA_VERSION, MathIrDocument, MathRole, MathVariant, NodeKind, Presentation,
    SourceMapEntry, SourceSpan,
};

fn sample_document() -> MathIrDocument {
    let mut expression = IrNode::new(
        0,
        NodeKind::Fraction {
            numerator: Box::new(IrNode::new(
                1,
                NodeKind::Identifier {
                    text: "a".to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
            )),
            denominator: Box::new(IrNode::new(
                2,
                NodeKind::Row {
                    children: vec![
                        IrNode::new(
                            3,
                            NodeKind::Number {
                                text: "2".to_string(),
                                variant: MathVariant::Normal,
                                role: MathRole::Ordinary,
                            },
                        ),
                        IrNode::new(
                            4,
                            NodeKind::Operator {
                                symbol: "+".to_string(),
                                variant: MathVariant::Normal,
                                role: MathRole::Binary,
                            },
                        ),
                    ],
                },
            )),
        },
    );
    expression.presentation.bar = Some(true);
    expression.presentation.thickness = Some(0.06);
    expression.presentation.display = Some(true);
    let mut document = MathIrDocument::new(expression)
        .with_input_format("tex")
        .with_display(true)
        .with_source_map_entry(SourceMapEntry {
            node_id: 0,
            span: SourceSpan::new(0, 11).unwrap(),
            input_format: Some("tex".to_string()),
        });
    document.diagnostics.push(
        Diagnostic::warning("style_fallback", DiagnosticStage::Input, "test warning")
            .with_span(SourceSpan::new(1, 2).unwrap())
            .with_input_format("tex"),
    );
    document
}

#[test]
fn document_roundtrips_json_and_validates() {
    let document = sample_document();
    document.validate().unwrap();
    let json = document.to_json_pretty().unwrap();
    assert!(json.contains("\"schema_version\": \"math-ir/1\""));
    let decoded = MathIrDocument::from_json(&json).unwrap();
    assert_eq!(decoded, document);
    assert_eq!(decoded.expression.id, 0);
    assert_eq!(decoded.source_map.len(), 1);
    assert_eq!(decoded.diagnostics[0].severity, DiagnosticSeverity::Warning);
    assert_eq!(
        decoded.diagnostics[0].span,
        Some(SourceSpan::new(1, 2).unwrap())
    );
    assert_eq!(decoded.diagnostics[0].offset(), Some(1));
}

#[test]
fn document_rejects_bad_schema_and_duplicate_ids() {
    let mut document = sample_document();
    document.schema_version = "math-ir/999".to_string();
    assert!(document.validate().is_err());

    let mut document = sample_document();
    document.expression.kind = NodeKind::Row {
        children: vec![IrNode::new(0, NodeKind::Space { em: 1.0 })],
    };
    assert!(document.validate().is_err());
}

#[test]
fn document_rejects_invalid_spans_and_numeric_values() {
    let mut document = sample_document();
    document.expression.span = Some(SourceSpan { start: 4, end: 2 });
    assert!(document.validate().is_err());

    let mut document = sample_document();
    document.expression.kind = NodeKind::Delimiter {
        glyph: '(',
        role: MathRole::Fence,
    };
    document.expression.presentation.size = Some(-1.0);
    assert!(document.validate().is_err());
    document.expression.presentation.size = Some(1.0);
    document.expression.presentation.horizontal = Some(true);
    document.validate().unwrap();
    document.expression.presentation.size = Some(9.0);
    assert!(document.validate().is_err());

    let mut document = sample_document();
    document.expression.kind = NodeKind::Space { em: f64::NAN };
    assert!(document.validate().is_err());
}

#[test]
fn node_helpers_expose_role_and_limits() {
    let mut node = IrNode::new(
        0,
        NodeKind::LargeOperator {
            symbol: '∑',
            limits_default: true,
        },
    );
    node.presentation = Presentation {
        display: Some(true),
        script_level: Some(0),
        ..Presentation::default()
    };
    assert_eq!(node.role(), MathRole::Operator);
    assert!(node.default_limits());
    assert!(!node.is_space());
    assert_eq!(node.presentation.display, Some(true));

    let accent = IrNode::new(
        1,
        NodeKind::Accent {
            base: Box::new(IrNode::new(2, NodeKind::Space { em: 0.25 })),
            accent: AccentSpec::Dots { count: 3 },
        },
    );
    assert_eq!(accent.role(), MathRole::Ordinary);
    assert!(!accent.default_limits());
    assert!(!accent.is_space());

    let scripts = IrNode::new(
        3,
        NodeKind::Scripts {
            base: Box::new(IrNode::new(4, NodeKind::Space { em: 1.0 })),
            superscript: None,
            subscript: None,
            limits: LimitsPlacement::Forced,
        },
    );
    assert!(!scripts.is_space());
    let space = IrNode::new(5, NodeKind::Space { em: 1.0 });
    assert!(space.is_space());
}

#[test]
fn legacy_ir_json_without_new_fields_uses_defaults() {
    let frame: IrNode = serde_json::from_str(
        r#"{"id":0,"kind":{"type":"frame","body":{"id":1,"kind":{"type":"space","em":1.0}}}}"#,
    )
    .unwrap();
    assert!(matches!(
        frame.kind,
        NodeKind::Frame {
            background: None,
            padding: None,
            border: true,
            ..
        }
    ));
    let strike: IrNode = serde_json::from_str(
        r#"{"id":0,"kind":{"type":"strike","body":{"id":1,"kind":{"type":"space","em":1.0}}}}"#,
    )
    .unwrap();
    assert!(matches!(
        strike.kind,
        NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Single,
            ..
        }
    ));
    let fenced: IrNode = serde_json::from_str(
        r#"{"id":0,"kind":{"type":"fenced","left":{"glyph":"("},"body":{"id":1,"kind":{"type":"space","em":1.0}},"right":{"glyph":")"}}}"#,
    )
    .unwrap();
    assert!(matches!(
        &fenced.kind,
        NodeKind::Fenced { middle, .. } if middle.is_empty()
    ));

    let mut document = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Frame {
            body: Box::new(IrNode::new(1, NodeKind::Space { em: 1.0 })),
            background: Some(mathwright_ir::IrColor::BLACK),
            padding: Some(-0.1),
            border: false,
        },
    ));
    assert!(document.validate().is_err());
    if let NodeKind::Frame { padding, .. } = &mut document.expression.kind {
        *padding = Some(0.12);
    }
    document.validate().unwrap();
}

#[test]
fn validates_fenced_sizes_strike_conflicts_and_grid_augment() {
    let mut fenced = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Fenced {
            left: mathwright_ir::DelimiterSpec::new(Some('(')),
            body: Box::new(IrNode::new(1, NodeKind::Space { em: 1.0 })),
            right: mathwright_ir::DelimiterSpec::new(Some(')')),
            middle: Vec::new(),
        },
    ));
    fenced.expression.presentation.delimiter_size = Some(mathwright_ir::DelimiterSize::Fixed(0.0));
    assert!(fenced.validate().is_err());
    fenced.expression.presentation.delimiter_size =
        Some(mathwright_ir::DelimiterSize::Relative(1.5));
    fenced.validate().unwrap();

    let mut strike = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Strike {
            body: Box::new(IrNode::new(1, NodeKind::Space { em: 1.0 })),
            kind: mathwright_ir::StrikeKind::Cross,
        },
    ));
    strike.expression.presentation.cross = Some(true);
    assert!(strike.validate().is_err());
    strike.expression.presentation.cross = None;
    strike.validate().unwrap();

    let mut grid = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Grid {
            kind: mathwright_ir::GridKind::Matrix {
                left: None,
                right: None,
            },
            columns: Vec::new(),
            rows: vec![vec![
                IrNode::new(1, NodeKind::Space { em: 1.0 }),
                IrNode::new(2, NodeKind::Space { em: 1.0 }),
            ]],
            augment: Some(3),
        },
    ));
    assert!(grid.validate().is_err());
    if let NodeKind::Grid { augment, .. } = &mut grid.expression.kind {
        *augment = Some(2);
    }
    grid.expression.presentation.reverse = Some(true);
    assert!(grid.validate().is_err());
    grid.expression.presentation.reverse = None;
    grid.expression.presentation.row_gap = Some(65.0);
    assert!(grid.validate().is_err());
    grid.expression.presentation.row_gap = None;
    grid.validate().unwrap();
}

#[test]
fn source_map_must_cover_every_spanned_node() {
    let mut node = IrNode::new(0, NodeKind::Space { em: 1.0 });
    node.span = Some(SourceSpan::new(0, 1).unwrap());
    let mut document = MathIrDocument::new(node);
    let error = document.validate().unwrap_err();
    assert!(error.message().contains("missing an entry for node 0"));

    document.source_map.push(SourceMapEntry {
        node_id: 0,
        span: SourceSpan::new(0, 1).unwrap(),
        input_format: Some("tex".to_string()),
    });
    document.validate().unwrap();

    document.source_map[0].span = SourceSpan::new(0, 2).unwrap();
    let error = document.validate().unwrap_err();
    assert!(error.message().contains("does not match node span"));
}

#[test]
fn diagnostic_stage_severity_and_error_formatting_are_exact() {
    for (stage, expected) in [
        (DiagnosticStage::Input, "input"),
        (DiagnosticStage::Ir, "ir"),
        (DiagnosticStage::Font, "font"),
        (DiagnosticStage::Layout, "layout"),
        (DiagnosticStage::Scene, "scene"),
        (DiagnosticStage::Render, "render"),
        (DiagnosticStage::Host, "host"),
    ] {
        assert_eq!(stage.as_str(), expected);
    }
    for (severity, expected) in [
        (DiagnosticSeverity::Warning, "warning"),
        (DiagnosticSeverity::Info, "info"),
        (DiagnosticSeverity::Error, "error"),
    ] {
        assert_eq!(severity.as_str(), expected);
    }

    let warning = Diagnostic::warning("code_w", DiagnosticStage::Layout, "warn body")
        .with_span(SourceSpan::new(7, 9).unwrap())
        .with_input_format("tex")
        .with_details(serde_json::json!({ "k": 1 }));
    assert_eq!(warning.code, "code_w");
    assert_eq!(warning.stage, DiagnosticStage::Layout);
    assert_eq!(warning.severity, DiagnosticSeverity::Warning);
    assert_eq!(warning.message, "warn body");
    assert_eq!(warning.offset(), Some(7));
    assert_eq!(warning.input_format.as_deref(), Some("tex"));
    assert_eq!(warning.details, Some(serde_json::json!({ "k": 1 })));

    let error = Diagnostic::error("code_e", DiagnosticStage::Render, "error body");
    assert_eq!(error.severity, DiagnosticSeverity::Error);
    assert_eq!(error.offset(), None);

    let ir_error = mathwright_ir::IrError::new("broken IR");
    assert_eq!(ir_error.message(), "broken IR");
    assert_eq!(format!("{ir_error}"), "broken IR");
}

#[test]
fn schema_exposes_versioned_envelope() {
    let schema = MathIrDocument::json_schema();
    assert_eq!(
        schema["properties"]["schema_version"]["const"],
        MATH_IR_SCHEMA_VERSION
    );
    assert_eq!(schema["type"], "object");
    assert!(
        schema["required"]
            .as_array()
            .is_some_and(|values| values.len() >= 2)
    );
    let presentation = &schema["$defs"]["presentation"]["properties"];
    for field in [
        "thickness",
        "delimiter_size",
        "text_style",
        "row_gap",
        "column_gap",
        "reverse",
        "stroke_width",
        "stroke_color",
    ] {
        assert!(presentation.get(field).is_some(), "missing {field}");
    }
}
