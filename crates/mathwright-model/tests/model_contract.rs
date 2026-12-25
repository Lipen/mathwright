//! Contract tests for virtual model and font metrics report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_ir::{MathVariant, SourceSpan};
use mathwright_model::{
    BlockRole, CoverageEntry, CoverageRequest, FONTS_SCHEMA_VERSION, FontDescription,
    FontReportRole, FontsReport, Geometry, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds,
    ModelSourceSpan, VirtualModel,
};

fn sample_model() -> VirtualModel {
    VirtualModel {
        schema_version: MODEL_SCHEMA_VERSION.to_string(),
        root: 0,
        bounds: ModelBounds {
            width: 2.0,
            ascent: 1.0,
            descent: 0.5,
            height: 1.5,
        },
        blocks: vec![
            ModelBlock {
                id: 0,
                ir_node: Some(0),
                role: BlockRole::Fraction,
                geometry: Geometry {
                    width: 2.0,
                    ascent: 1.0,
                    descent: 0.5,
                    height: 1.5,
                    ink_bounds: None,
                },
                children: vec![1],
                source_span: Some(SourceSpan::new(0, 6).unwrap()),
            },
            ModelBlock {
                id: 1,
                ir_node: Some(1),
                role: BlockRole::Atom,
                geometry: Geometry {
                    width: 1.0,
                    ascent: 0.4,
                    descent: 0.1,
                    height: 0.5,
                    ink_bounds: None,
                },
                children: Vec::new(),
                source_span: None,
            },
        ],
        source_spans: vec![ModelSourceSpan {
            block_id: 0,
            ir_node: Some(0),
            span: SourceSpan::new(0, 6).unwrap(),
        }],
        diagnostics: Vec::new(),
        layout_fingerprint: "layout/1/fonts/0".to_string(),
        scene_bindings: Vec::new(),
        scene_group_bindings: Vec::new(),
    }
}

#[test]
fn virtual_model_roundtrips_and_validates() {
    let model = sample_model();
    model.validate().unwrap();
    let json = model.to_json_pretty().unwrap();
    let decoded = VirtualModel::from_json(&json).unwrap();
    assert_eq!(decoded, model);
    assert_eq!(decoded.root_block().unwrap().role, BlockRole::Fraction);
    assert_eq!(decoded.blocks[0].children, vec![1]);
    assert!(!json.contains("\"baseline\""));
}

#[test]
fn virtual_model_rejects_missing_children_and_bad_bounds() {
    let mut model = sample_model();
    model.blocks[0].children.push(99);
    assert!(model.validate().is_err());

    let mut model = sample_model();
    model.bounds.width = f64::NAN;
    assert!(model.validate().is_err());

    let mut model = sample_model();
    model.blocks[0].geometry.width = -1.0;
    assert!(model.validate().is_err());

    let mut model = sample_model();
    model.blocks[1].children.push(0);
    assert!(model.validate().is_err());
}

#[test]
fn fonts_report_validates_and_serializes() {
    let report = FontsReport {
        schema_version: FONTS_SCHEMA_VERSION.to_string(),
        default_math_font_id: Some(0),
        default_text_font_id: None,
        text_font_fallbacks: Vec::new(),
        fonts: vec![FontDescription {
            id: 0,
            name: "lm-math".to_string(),
            role: FontReportRole::Math,
            has_math_table: true,
            fingerprint: "2a".to_string(),
            units_per_em: 1000,
            glyph_count: 100,
            code_point_count: 90,
            variant_count: Some(5),
            assembly_count: Some(2),
            math_constants: Some([("AxisHeight".to_string(), 0.25)].into_iter().collect()),
            coverage: vec![CoverageEntry {
                ch: 'a',
                variant: MathVariant::Italic,
                covered: true,
                glyph: Some(11),
            }],
            in_text_fallback_chain: false,
            fallback_position: None,
        }],
    };
    report.validate().unwrap();
    let json = report.to_json_pretty().unwrap();
    assert!(json.contains("\"schema_version\": \"fonts/1\""));
    assert!(json.contains("AxisHeight"));
    assert_eq!(report.font_by_name("lm-math").unwrap().units_per_em, 1000);
    let request = CoverageRequest {
        ch: 'a',
        variant: MathVariant::Italic,
    };
    assert_eq!(request.ch, 'a');
}

#[test]
fn scene_bindings_validate_and_legacy_json_still_loads() {
    let mut model = sample_model();
    model.scene_bindings = vec![
        mathwright_model::ModelSceneBinding {
            block_id: 0,
            item_range: 0..2,
            origin: mathwright_model::BindingOrigin::Generated,
        },
        mathwright_model::ModelSceneBinding {
            block_id: 1,
            item_range: 2..3,
            origin: mathwright_model::BindingOrigin::Direct,
        },
    ];
    model.scene_group_bindings = vec![mathwright_model::ModelSceneGroupBinding {
        block_id: 0,
        group_index: 0,
    }];
    model.validate().unwrap();
    let json = model.to_json_pretty().unwrap();
    assert!(json.contains("\"scene_bindings\""));
    assert!(json.contains("\"scene_group_bindings\""));
    let decoded = VirtualModel::from_json(&json).unwrap();
    assert_eq!(decoded, model);

    let legacy_json = json
        .replace("\"scene_bindings\"", "\"legacy_scene_bindings\"")
        .replace(
            "\"scene_group_bindings\"",
            "\"legacy_scene_group_bindings\"",
        );
    // Legacy documents simply omit both optional fields.
    let legacy: serde_json::Value = serde_json::from_str(&legacy_json).unwrap();
    let mut legacy = legacy.as_object().unwrap().clone();
    legacy.remove("legacy_scene_bindings");
    legacy.remove("legacy_scene_group_bindings");
    let legacy = VirtualModel::from_json(&serde_json::Value::Object(legacy).to_string()).unwrap();
    assert!(legacy.scene_bindings.is_empty());
    assert!(legacy.scene_group_bindings.is_empty());

    let mut bad = model.clone();
    bad.scene_bindings[0].item_range = 1..2;
    assert!(bad.validate().is_err());

    let mut bad = model.clone();
    bad.scene_bindings[1].block_id = 99;
    assert!(bad.validate().is_err());

    let mut bad = model;
    bad.scene_group_bindings
        .push(mathwright_model::ModelSceneGroupBinding {
            block_id: 1,
            group_index: 0,
        });
    assert!(bad.validate().is_err());
}
