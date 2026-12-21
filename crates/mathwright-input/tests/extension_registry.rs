//! Extension registry, pack validation and frontend binding tests.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use mathwright_input::{
    EXTENSION_PACK_SCHEMA_VERSION, ExtensionBinding, ExtensionPack, ExtensionRegistry,
    ExtensionSymbol, ExtensionTarget, ExtensionTemplate, InputFormat, InputLimits, ParseOptions,
    builtin_packs, builtin_registry, parse_with_format,
};
use mathwright_ir::{Alignment, MathIrDocument, MathRole, NodeKind};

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
    assert_eq!(tex_bar, &false);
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
        symbols: vec![ExtensionSymbol {
            id: "first.symbol".to_string(),
            glyph: '≔',
            role: MathRole::Relation,
        }],
        templates: vec![ExtensionTemplate {
            id: "first.template".to_string(),
            description: String::new(),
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
