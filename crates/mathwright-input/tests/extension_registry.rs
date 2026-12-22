//! Extension registry, pack validation and frontend binding tests.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use mathwright_input::{
    EXTENSION_PACK_SCHEMA_VERSION, ExtensionBinding, ExtensionDependency, ExtensionPack,
    ExtensionRegistry, ExtensionSymbol, ExtensionTarget, ExtensionTemplate, ExtensionTemplateBody,
    InputFormat, InputLimits, ParseOptions, TexExtensions, TexFrontend, builtin_packs,
    builtin_registry, parse_with_format,
};
use mathwright_ir::{
    Alignment, IrNode, MathIrDocument, MathRole, MathVariant, NodeKind, SourceSpan,
};

fn parse_ir(format: InputFormat, input: &str) -> MathIrDocument {
    parse_with_format(
        input.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap()
    .document
}

fn root_node(document: &MathIrDocument) -> &mathwright_ir::IrNode {
    let mut node = &document.expression;
    while let NodeKind::Row { children } = &node.kind
        && children.len() == 1
    {
        node = &children[0];
    }
    node
}

fn identifier_texts(node: &mathwright_ir::IrNode, texts: &mut Vec<String>) {
    match &node.kind {
        NodeKind::Identifier { text, .. } => texts.push(text.clone()),
        NodeKind::Row { children } => {
            for child in children {
                identifier_texts(child, texts);
            }
        }
        _ => {}
    }
}

#[test]
fn builtin_registry_resolves_symbols_laps_arrows_and_shared_templates() {
    let registry = builtin_registry();

    let coloneqq = registry
        .resolve_binding(InputFormat::Tex, "coloneqq")
        .unwrap();
    assert_eq!(coloneqq.pack_id, "mathtools");
    assert_eq!(coloneqq.pack_version, "1");
    let symbol = coloneqq.symbol.unwrap();
    assert_eq!(symbol.id, "mathtools.coloneqq");
    assert_eq!(symbol.glyph, '≔');
    assert_eq!(symbol.role, MathRole::Relation);

    let mathclap = registry
        .resolve_binding(InputFormat::Tex, "mathclap")
        .unwrap();
    assert_eq!(
        mathclap.target,
        &ExtensionTarget::Lap {
            align: Alignment::Center
        }
    );

    let xrightarrow = registry
        .resolve_binding(InputFormat::Tex, "xrightarrow")
        .unwrap();
    assert_eq!(xrightarrow.pack_id, "amsmath");
    assert_eq!(
        xrightarrow.target,
        &ExtensionTarget::StretchyArrow { symbol: '→' }
    );

    let tex_binom = registry.resolve_binding(InputFormat::Tex, "binom").unwrap();
    let typst_binom = registry
        .resolve_binding(InputFormat::TypstMath, "binom")
        .unwrap();
    assert_eq!(
        tex_binom.target,
        &ExtensionTarget::Template {
            id: "binom".to_string()
        }
    );
    assert_eq!(typst_binom.target, tex_binom.target);
    assert_eq!(tex_binom.template.unwrap().id, "binom");
    assert_eq!(typst_binom.template.unwrap().id, "binom");
    assert!(registry.template("binom").is_some());
    assert!(
        registry
            .resolve_binding(InputFormat::Tex, "missing")
            .is_none()
    );

    let packs: Vec<String> = registry.pack_ids().map(str::to_string).collect();
    assert_eq!(
        packs,
        vec![
            "amsmath".to_string(),
            "common-math".to_string(),
            "mathtools".to_string(),
            "tex-declarations".to_string()
        ]
    );
}

#[test]
fn builtin_symbol_bindings_work_across_tex_unicodemath_and_typst() {
    let registry = builtin_registry();
    for (tex_command, glyph) in [("coloneqq", '≔'), ("eqqcolon", '≕'), ("dblcolon", '∷')] {
        let tex_symbol = registry
            .resolve_symbol(InputFormat::Tex, tex_command)
            .unwrap();
        let unicode_name = glyph.to_string();
        let unicode_symbol = registry
            .resolve_symbol(InputFormat::UnicodeMath, &unicode_name)
            .unwrap();
        let typst_symbol = registry
            .resolve_symbol(InputFormat::TypstMath, &unicode_name)
            .unwrap();
        assert_eq!(tex_symbol, unicode_symbol);
        assert_eq!(tex_symbol, typst_symbol);
        assert_eq!(tex_symbol.glyph, glyph);
        assert_eq!(tex_symbol.role, MathRole::Relation);

        for (format, input) in [
            (InputFormat::Tex, format!("\\{tex_command}")),
            (InputFormat::UnicodeMath, unicode_name.clone()),
            (InputFormat::TypstMath, unicode_name),
        ] {
            let document = parse_ir(format, &input);
            let NodeKind::Operator { symbol, role, .. } = &root_node(&document).kind else {
                panic!("expected operator for {format:?} input {input:?}");
            };
            assert_eq!(symbol, &glyph.to_string());
            assert_eq!(*role, MathRole::Relation);
        }
    }
    assert!(
        registry
            .resolve_symbol(InputFormat::Tex, "mathclap")
            .is_none()
    );
}

#[test]
fn typst_bound_symbols_work_in_operand_operator_and_stretch_positions() {
    let alone = parse_ir(InputFormat::TypstMath, "≔");
    let NodeKind::Operator { symbol, role, .. } = &root_node(&alone).kind else {
        panic!("expected operator for standalone bound glyph");
    };
    assert_eq!(symbol, "≔");
    assert_eq!(*role, MathRole::Relation);

    let infix = parse_ir(InputFormat::TypstMath, "a ≔ b");
    let mut found = None;
    infix.expression.visit(&mut |node| {
        if let NodeKind::Operator { symbol, role, .. } = &node.kind
            && symbol == "≔"
        {
            found = Some(*role);
        }
    });
    assert_eq!(found, Some(MathRole::Relation));

    let stretched = parse_ir(InputFormat::TypstMath, "stretch(≔)");
    let NodeKind::Delimiter { glyph, role, .. } = &root_node(&stretched).kind else {
        panic!("expected stretch delimiter for bound glyph");
    };
    assert_eq!(*glyph, '≔');
    assert_eq!(*role, MathRole::Relation);

    let unicode_alone = parse_ir(InputFormat::UnicodeMath, "≔");
    let NodeKind::Operator { symbol, role, .. } = &root_node(&unicode_alone).kind else {
        panic!("expected UnicodeMath operator for standalone bound glyph");
    };
    assert_eq!(symbol, "≔");
    assert_eq!(*role, MathRole::Relation);
}

#[test]
fn builtin_bindings_pin_all_relation_lap_and_arrow_mappings() {
    let registry = builtin_registry();

    for (command, glyph) in [
        ("coloneqq", '≔'),
        ("eqqcolon", '≕'),
        ("dblcolon", '∷'),
        ("vcentcolon", ':'),
    ] {
        let resolved = registry.resolve_binding(InputFormat::Tex, command).unwrap();
        let symbol = resolved.symbol.unwrap();
        assert_eq!(symbol.glyph, glyph, "{command}");
        assert_eq!(symbol.role, MathRole::Relation, "{command}");
        let document = parse_ir(InputFormat::Tex, &format!("\\{command}"));
        let NodeKind::Operator {
            symbol: parsed_glyph,
            role,
            ..
        } = &root_node(&document).kind
        else {
            panic!("expected operator for \\{command}");
        };
        assert_eq!(parsed_glyph, &glyph.to_string(), "{command}");
        assert_eq!(*role, MathRole::Relation, "{command}");
    }

    for (command, align) in [
        ("mathclap", Alignment::Center),
        ("mathllap", Alignment::Right),
        ("mathrlap", Alignment::Left),
    ] {
        let resolved = registry.resolve_binding(InputFormat::Tex, command).unwrap();
        assert_eq!(
            resolved.target,
            &ExtensionTarget::Lap { align },
            "{command}"
        );
        let document = parse_ir(InputFormat::Tex, &format!("\\{command}{{x}}"));
        let NodeKind::Lap {
            align: parsed_align,
            ..
        } = &root_node(&document).kind
        else {
            panic!("expected lap for \\{command}");
        };
        assert_eq!(parsed_align, &align, "{command}");
    }

    for (command, symbol) in [
        ("xrightarrow", '→'),
        ("xleftarrow", '←'),
        ("xleftrightarrow", '↔'),
    ] {
        let resolved = registry.resolve_binding(InputFormat::Tex, command).unwrap();
        assert_eq!(
            resolved.target,
            &ExtensionTarget::StretchyArrow { symbol },
            "{command}"
        );
        let document = parse_ir(InputFormat::Tex, &format!("\\{command}{{x}}"));
        let NodeKind::StretchyArrow {
            symbol: parsed_symbol,
            ..
        } = &root_node(&document).kind
        else {
            panic!("expected stretchy arrow for \\{command}");
        };
        assert_eq!(parsed_symbol, &symbol, "{command}");
    }
}

#[test]
fn strict_profile_keeps_unsupported_code_offset_and_details() {
    for (input, command) in [
        (r"\coloneqq", "coloneqq"),
        (r"\eqqcolon", "eqqcolon"),
        (r"\dblcolon", "dblcolon"),
        (r"\vcentcolon", "vcentcolon"),
        (r"\mathclap{x}", "mathclap"),
        (r"\mathllap{x}", "mathllap"),
        (r"\mathrlap{x}", "mathrlap"),
        (r"\xrightarrow{x}", "xrightarrow"),
        (r"\xleftarrow[a]{b}", "xleftarrow"),
        (r"\xleftrightarrow{c}", "xleftrightarrow"),
    ] {
        let prefixed = format!("x + {input}");
        let error = TexFrontend::parse_text_with_extensions(
            &prefixed,
            &ParseOptions::default(),
            &InputLimits::default(),
            TexExtensions::STRICT,
        )
        .unwrap_err();
        assert_eq!(error.code, "unsupported", "{input}");
        assert_eq!(error.offset(), Some(4), "{input}");
        assert_eq!(error.format, Some(InputFormat::Tex), "{input}");
        assert_eq!(
            error
                .details
                .as_ref()
                .and_then(|value| value.get("command"))
                .and_then(serde_json::Value::as_str),
            Some(command),
            "{input}"
        );
    }
}

#[test]
fn template_errors_keep_per_frontend_codes_and_spans() {
    let tex_error = parse_with_format(
        br"\binom{a}",
        InputFormat::Tex,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err();
    assert_eq!(tex_error.code, "parse");
    assert_eq!(tex_error.format, Some(InputFormat::Tex));
    assert_eq!(
        tex_error.span.map(|span| (span.start, span.end)),
        Some((9, 9))
    );

    let typst_error = parse_with_format(
        b"binom(a)",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err();
    assert_eq!(typst_error.code, "typst_missing_operand");
    assert_eq!(typst_error.format, Some(InputFormat::TypstMath));
    assert_eq!(
        typst_error.span.map(|span| (span.start, span.end)),
        Some((0, 8))
    );
}

#[test]
fn template_body_lowers_to_canonical_fraction_kind() {
    let registry = builtin_registry();
    let template = registry.template("binom").unwrap();
    assert_eq!(
        template.body,
        Some(ExtensionTemplateBody::FencedFraction {
            left: '(',
            right: ')',
            bar: false,
        })
    );
    let numerator = IrNode::new(
        10,
        NodeKind::Identifier {
            text: "a".to_string(),
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
        },
    );
    let denominator = IrNode::new(
        11,
        NodeKind::Identifier {
            text: "b".to_string(),
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
        },
    );
    let lowered = registry
        .lower_template("binom", numerator.clone(), denominator.clone())
        .unwrap();
    let NodeKind::Fraction {
        numerator: lowered_num,
        denominator: lowered_den,
        bar,
        left,
        right,
        ..
    } = lowered
    else {
        panic!("expected lowered fraction");
    };
    assert!(!bar);
    assert_eq!(left, Some('('));
    assert_eq!(right, Some(')'));
    assert_eq!(*lowered_num, numerator);
    assert_eq!(*lowered_den, denominator);
    assert!(
        registry
            .lower_template("missing", numerator, denominator)
            .is_none()
    );
}

#[test]
fn registry_bindings_match_builtin_parser_results() {
    let registry = builtin_registry();
    let coloneqq = registry
        .resolve_binding(InputFormat::Tex, "coloneqq")
        .unwrap();
    let symbol = coloneqq.symbol.unwrap();
    let document = parse_ir(InputFormat::Tex, r"\coloneqq");
    let NodeKind::Operator {
        symbol: parsed_symbol,
        role,
        ..
    } = &root_node(&document).kind
    else {
        panic!("expected operator for \\coloneqq");
    };
    assert_eq!(parsed_symbol, &symbol.glyph.to_string());
    assert_eq!(*role, symbol.role);

    let mathclap = registry
        .resolve_binding(InputFormat::Tex, "mathclap")
        .unwrap();
    let document = parse_ir(InputFormat::Tex, r"\mathclap{x}");
    let NodeKind::Lap { align, .. } = &root_node(&document).kind else {
        panic!("expected lap for \\mathclap");
    };
    assert_eq!(align, &Alignment::Center);
    assert!(matches!(
        mathclap.target,
        ExtensionTarget::Lap {
            align: Alignment::Center
        }
    ));

    let tex_binom = parse_ir(InputFormat::Tex, r"\binom{a}{b}");
    let typst_binom = parse_ir(InputFormat::TypstMath, "binom(a, b)");
    let NodeKind::Fraction {
        numerator: tex_num,
        denominator: tex_den,
        bar: tex_bar,
        left: tex_left,
        right: tex_right,
        ..
    } = &root_node(&tex_binom).kind
    else {
        panic!("expected fraction for TeX binom");
    };
    let NodeKind::Fraction {
        numerator: typst_num,
        denominator: typst_den,
        bar: typst_bar,
        left: typst_left,
        right: typst_right,
        ..
    } = &root_node(&typst_binom).kind
    else {
        panic!("expected fraction for Typst binom");
    };
    assert!(!*tex_bar);
    assert_eq!(tex_bar, typst_bar);
    assert_eq!(tex_left, &Some('('));
    assert_eq!(tex_left, typst_left);
    assert_eq!(tex_right, &Some(')'));
    assert_eq!(tex_right, typst_right);
    let mut tex_texts = Vec::new();
    let mut typst_texts = Vec::new();
    identifier_texts(tex_num, &mut tex_texts);
    identifier_texts(tex_den, &mut tex_texts);
    identifier_texts(typst_num, &mut typst_texts);
    identifier_texts(typst_den, &mut typst_texts);
    assert_eq!(tex_texts, ["a", "b"]);
    assert_eq!(typst_texts, ["a", "b"]);
}

#[test]
fn extension_packs_validate_and_roundtrip_json() {
    let pack = builtin_packs()
        .into_iter()
        .find(|pack| pack.id == "mathtools")
        .unwrap();
    assert_eq!(pack.schema_version, EXTENSION_PACK_SCHEMA_VERSION);
    let json = pack.to_json().unwrap();
    let decoded = ExtensionPack::from_json(&json).unwrap();
    assert_eq!(decoded, pack);

    let mut duplicate_binding = pack.clone();
    duplicate_binding.bindings.push(pack.bindings[0].clone());
    assert!(
        duplicate_binding
            .validate()
            .unwrap_err()
            .message()
            .contains("duplicate binding")
    );

    let mut unknown_symbol = ExtensionPack::new("bad-symbol", "1");
    unknown_symbol.bindings.push(ExtensionBinding {
        format: InputFormat::Tex,
        name: "bad".to_string(),
        target: ExtensionTarget::Symbol {
            id: "missing".to_string(),
        },
    });
    assert!(
        unknown_symbol
            .validate()
            .unwrap_err()
            .message()
            .contains("unknown symbol")
    );

    let mut unknown_template = ExtensionPack::new("bad-template", "1");
    unknown_template.bindings.push(ExtensionBinding {
        format: InputFormat::Tex,
        name: "bad".to_string(),
        target: ExtensionTarget::Template {
            id: "missing".to_string(),
        },
    });
    assert!(
        unknown_template
            .validate()
            .unwrap_err()
            .message()
            .contains("unknown template")
    );

    let first = ExtensionPack {
        schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
        id: "first".to_string(),
        version: "1".to_string(),
        description: String::new(),
        dependencies: Vec::new(),
        symbols: vec![ExtensionSymbol {
            id: "first.symbol".to_string(),
            glyph: '≔',
            role: MathRole::Relation,
        }],
        templates: vec![ExtensionTemplate {
            id: "first.template".to_string(),
            description: String::new(),
            body: None,
        }],
        bindings: Vec::new(),
    };
    let mut second = first.clone();
    second.id = "second".to_string();
    second.bindings.push(ExtensionBinding {
        format: InputFormat::Tex,
        name: "coloneqq".to_string(),
        target: ExtensionTarget::Symbol {
            id: "first.symbol".to_string(),
        },
    });
    assert!(
        ExtensionRegistry::new([first, second])
            .unwrap_err()
            .message()
            .contains("declared by more than one pack")
    );
}

fn ident_node(id: u32, text: &str, span: SourceSpan) -> IrNode {
    let mut node = IrNode::new(
        id,
        NodeKind::Identifier {
            text: text.to_string(),
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
        },
    );
    node.span = Some(span);
    node
}

fn nested_pack() -> ExtensionPack {
    ExtensionPack {
        schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
        id: "nested".to_string(),
        version: "1".to_string(),
        description: String::new(),
        dependencies: Vec::new(),
        symbols: Vec::new(),
        templates: vec![
            ExtensionTemplate {
                id: "inner".to_string(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::FencedFraction {
                    left: '[',
                    right: ']',
                    bar: true,
                }),
            },
            ExtensionTemplate {
                id: "outer".to_string(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::TemplateCall {
                    template: "inner".to_string(),
                    arguments: vec![1, 0],
                }),
            },
        ],
        bindings: Vec::new(),
    }
}

#[test]
fn nested_templates_remap_arguments_preserve_spans_and_respect_budget() {
    let pack = nested_pack();
    let encoded = pack.to_json().unwrap();
    assert!(encoded.contains("\"template_call\""));
    assert_eq!(ExtensionPack::from_json(&encoded).unwrap(), pack);
    let registry = ExtensionRegistry::new([pack]).unwrap();
    let numerator_span = SourceSpan { start: 4, end: 5 };
    let denominator_span = SourceSpan { start: 9, end: 10 };
    let call_span = SourceSpan { start: 0, end: 14 };
    let lowered = registry
        .lower_template_with_span(
            "outer",
            vec![
                ident_node(1, "a", numerator_span),
                ident_node(2, "b", denominator_span),
            ],
            Some(call_span),
            &InputLimits::default(),
        )
        .unwrap()
        .unwrap();
    let NodeKind::Fraction {
        numerator,
        denominator,
        bar,
        left,
        right,
        ..
    } = lowered
    else {
        panic!("expected lowered fraction");
    };
    assert!(bar);
    assert_eq!(left, Some('['));
    assert_eq!(right, Some(']'));
    assert_eq!(numerator.span, Some(denominator_span));
    assert_eq!(denominator.span, Some(numerator_span));

    let depth_limits = InputLimits {
        max_recursion_depth: 1,
        ..InputLimits::default()
    };
    let depth_error = registry
        .lower_template_with_span(
            "outer",
            vec![
                ident_node(3, "a", numerator_span),
                ident_node(4, "b", denominator_span),
            ],
            Some(call_span),
            &depth_limits,
        )
        .unwrap_err();
    assert_eq!(depth_error.code, "resource_limit");
    assert_eq!(depth_error.span, Some(call_span));
    assert_eq!(
        depth_error
            .details
            .as_ref()
            .and_then(|details| details.get("limit_kind"))
            .and_then(serde_json::Value::as_str),
        Some("recursion_depth")
    );

    let node_limits = InputLimits {
        max_nodes: 1,
        ..InputLimits::default()
    };
    let node_error = registry
        .lower_template_with_span(
            "outer",
            vec![
                ident_node(5, "a", numerator_span),
                ident_node(6, "b", denominator_span),
            ],
            Some(call_span),
            &node_limits,
        )
        .unwrap_err();
    assert_eq!(node_error.code, "resource_limit");
    assert_eq!(node_error.span, Some(call_span));
    assert_eq!(
        node_error
            .details
            .as_ref()
            .and_then(|details| details.get("limit_kind"))
            .and_then(serde_json::Value::as_str),
        Some("nodes")
    );

    let missing_argument = registry
        .lower_template_with_span(
            "outer",
            vec![ident_node(7, "a", numerator_span)],
            Some(call_span),
            &InputLimits::default(),
        )
        .unwrap_err();
    assert_eq!(missing_argument.code, "invalid_argument");
    assert_eq!(missing_argument.span, Some(call_span));

    let extra_argument = registry
        .lower_template_with_span(
            "outer",
            vec![
                ident_node(8, "a", numerator_span),
                ident_node(9, "b", denominator_span),
                ident_node(10, "c", numerator_span),
            ],
            Some(call_span),
            &InputLimits::default(),
        )
        .unwrap_err();
    assert_eq!(extra_argument.code, "invalid_argument");
    assert_eq!(extra_argument.span, Some(call_span));
}

#[test]
fn template_graph_validation_rejects_cycles_unknown_targets_and_arity_mismatch() {
    let cycle = ExtensionPack {
        schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
        id: "cycle".to_string(),
        version: "1".to_string(),
        description: String::new(),
        dependencies: Vec::new(),
        symbols: Vec::new(),
        templates: vec![
            ExtensionTemplate {
                id: "a".to_string(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::TemplateCall {
                    template: "b".to_string(),
                    arguments: vec![0, 1],
                }),
            },
            ExtensionTemplate {
                id: "b".to_string(),
                description: String::new(),
                body: Some(ExtensionTemplateBody::TemplateCall {
                    template: "a".to_string(),
                    arguments: vec![0, 1],
                }),
            },
        ],
        bindings: Vec::new(),
    };
    let cycle_error = cycle.validate().unwrap_err().message().to_string();
    assert!(cycle_error.contains("extension template cycle: a -> b -> a"));

    let unknown = ExtensionPack {
        schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
        id: "unknown".to_string(),
        version: "1".to_string(),
        description: String::new(),
        dependencies: Vec::new(),
        symbols: Vec::new(),
        templates: vec![ExtensionTemplate {
            id: "outer".to_string(),
            description: String::new(),
            body: Some(ExtensionTemplateBody::TemplateCall {
                template: "missing".to_string(),
                arguments: vec![0, 1],
            }),
        }],
        bindings: Vec::new(),
    };
    assert!(
        unknown
            .validate()
            .unwrap_err()
            .message()
            .contains("unknown template")
    );

    let mut wrong_arity = nested_pack();
    if let Some(body) = wrong_arity.templates[1].body.as_mut() {
        *body = ExtensionTemplateBody::TemplateCall {
            template: "inner".to_string(),
            arguments: vec![0],
        };
    }
    assert!(
        wrong_arity
            .validate()
            .unwrap_err()
            .message()
            .contains("permutation")
    );

    let mut duplicate_arguments = nested_pack();
    if let Some(body) = duplicate_arguments.templates[1].body.as_mut() {
        *body = ExtensionTemplateBody::TemplateCall {
            template: "inner".to_string(),
            arguments: vec![0, 0],
        };
    }
    assert!(
        duplicate_arguments
            .validate()
            .unwrap_err()
            .message()
            .contains("permutation")
    );

    let mut out_of_range = nested_pack();
    if let Some(body) = out_of_range.templates[1].body.as_mut() {
        *body = ExtensionTemplateBody::TemplateCall {
            template: "inner".to_string(),
            arguments: vec![0, 5],
        };
    }
    assert!(
        out_of_range
            .validate()
            .unwrap_err()
            .message()
            .contains("permutation")
    );

    let mut bodyless = nested_pack();
    bodyless.templates[0].body = None;
    assert!(
        bodyless
            .validate()
            .unwrap_err()
            .message()
            .contains("without a declarative body")
    );
}

#[test]
fn typst_binom_template_preserves_call_and_argument_spans() {
    let document = parse_ir(InputFormat::TypstMath, "binom(a, b)");
    let root = root_node(&document);
    assert_eq!(root.span, Some(SourceSpan { start: 0, end: 11 }));
    let NodeKind::Fraction {
        numerator,
        denominator,
        ..
    } = &root.kind
    else {
        panic!("expected lowered fraction");
    };
    assert_eq!(numerator.span, Some(SourceSpan { start: 6, end: 7 }));
    assert_eq!(denominator.span, Some(SourceSpan { start: 9, end: 10 }));
}

#[test]
fn published_extension_pack_schema_matches_contract() {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../website/assets/schemas/extension-pack-1.json"
    ))
    .unwrap();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(
        schema["properties"]["schema_version"]["const"],
        EXTENSION_PACK_SCHEMA_VERSION
    );
    let bodies = schema["$defs"]["template_body"]["oneOf"]
        .as_array()
        .unwrap();
    assert_eq!(bodies[0]["properties"]["type"]["const"], "fenced_fraction");
    assert_eq!(bodies[1]["properties"]["type"]["const"], "template_call");
    let targets: Vec<&str> = schema["$defs"]["target"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["properties"]["type"]["const"].as_str().unwrap())
        .collect();
    assert_eq!(targets, ["symbol", "template", "lap", "stretchy_arrow"]);
    assert_eq!(
        schema["$defs"]["dependency"]["required"],
        serde_json::json!(["id", "version"])
    );
}

#[test]
fn input_format_json_uses_stable_contract_names() {
    for format in [
        InputFormat::Tex,
        InputFormat::AstJson,
        InputFormat::MathMl,
        InputFormat::UnicodeMath,
        InputFormat::TypstMath,
        InputFormat::Omml,
        InputFormat::Auto,
    ] {
        assert_eq!(
            serde_json::to_value(format).unwrap(),
            serde_json::Value::String(format.as_str().to_string())
        );
        let decoded: InputFormat =
            serde_json::from_value(serde_json::json!(format.as_str())).unwrap();
        assert_eq!(decoded, format);
    }
    let legacy: InputFormat = serde_json::from_str("\"unicode-math\"").unwrap();
    assert_eq!(legacy, InputFormat::UnicodeMath);
}

#[test]
fn published_extension_pack_fixture_matches_builtin_packs() {
    let fixture: Vec<ExtensionPack> = serde_json::from_str(include_str!(
        "../../../website/scripts/fixtures/extension-packs.json"
    ))
    .unwrap();
    assert_eq!(fixture, builtin_packs());
}

#[test]
fn extension_pack_dependencies_validate_exact_pack_versions() {
    let base = ExtensionPack::new("base", "1");
    let mut dependent = ExtensionPack::new("dependent", "1");
    dependent.dependencies.push(ExtensionDependency {
        id: "base".to_string(),
        version: "1".to_string(),
    });
    let registry = ExtensionRegistry::new([base.clone(), dependent.clone()]).unwrap();
    assert_eq!(registry.pack_version("base"), Some("1"));
    assert_eq!(registry.pack_version("dependent"), Some("1"));

    let mut missing = dependent.clone();
    missing.id = "missing".to_string();
    missing.dependencies = vec![ExtensionDependency {
        id: "absent".to_string(),
        version: "1".to_string(),
    }];
    assert!(
        ExtensionRegistry::new([base.clone(), missing])
            .unwrap_err()
            .message()
            .contains("missing pack")
    );

    let mut wrong_version = dependent.clone();
    wrong_version.id = "wrong-version".to_string();
    wrong_version.dependencies = vec![ExtensionDependency {
        id: "base".to_string(),
        version: "2".to_string(),
    }];
    assert!(
        ExtensionRegistry::new([base.clone(), wrong_version])
            .unwrap_err()
            .message()
            .contains("requires pack")
    );

    let mut duplicate = dependent.clone();
    duplicate
        .dependencies
        .push(dependent.dependencies[0].clone());
    assert!(
        duplicate
            .validate()
            .unwrap_err()
            .message()
            .contains("duplicate dependency")
    );

    let mut self_dependent = ExtensionPack::new("self", "1");
    self_dependent.dependencies.push(ExtensionDependency {
        id: "self".to_string(),
        version: "1".to_string(),
    });
    assert!(
        self_dependent
            .validate()
            .unwrap_err()
            .message()
            .contains("depend on itself")
    );

    let mut cycle_a = ExtensionPack::new("cycle-a", "1");
    cycle_a.dependencies.push(ExtensionDependency {
        id: "cycle-b".to_string(),
        version: "1".to_string(),
    });
    let mut cycle_b = ExtensionPack::new("cycle-b", "1");
    cycle_b.dependencies.push(ExtensionDependency {
        id: "cycle-a".to_string(),
        version: "1".to_string(),
    });
    assert!(
        ExtensionRegistry::new([cycle_a, cycle_b])
            .unwrap_err()
            .message()
            .contains("dependency cycle: cycle-a -> cycle-b -> cycle-a")
    );
}
