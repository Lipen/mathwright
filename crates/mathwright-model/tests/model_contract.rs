//! Contract tests for virtual model and font metrics report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_ir::{MathVariant, SourceSpan};
use mathwright_model::{
    BlockRole, CoverageEntry, CoverageRequest, FONT_METRICS_SCHEMA_VERSION, FontMetricsEntry,
    FontMetricsReport, Geometry, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds, ModelSourceSpan,
    VirtualModel,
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
        baseline: 0.0,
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
                baseline: 0.0,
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
                baseline: 0.0,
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
fn font_metrics_report_validates_and_serializes() {
    let report = FontMetricsReport {
        schema_version: FONT_METRICS_SCHEMA_VERSION.to_string(),
        default_math_font: Some("lm-math".to_string()),
        default_text_font: None,
        fonts: vec![FontMetricsEntry {
            name: "lm-math".to_string(),
            fingerprint: "2a".to_string(),
            units_per_em: 1000.0,
            glyph_count: 100,
            code_point_count: 90,
            variant_count: 5,
            assembly_count: 2,
            math_constants: [("AxisHeight".to_string(), 0.25)].into_iter().collect(),
            coverage: vec![CoverageEntry {
                ch: 'a',
                variant: MathVariant::Italic,
                covered: true,
                glyph: Some(11),
            }],
        }],
    };
    report.validate().unwrap();
    let json = report.to_json_pretty().unwrap();
    assert!(json.contains("\"schema_version\": \"font-metrics/1\""));
    assert!(json.contains("AxisHeight"));
    assert_eq!(report.font("lm-math").unwrap().units_per_em, 1000.0);
    let request = CoverageRequest {
        ch: 'a',
        variant: MathVariant::Italic,
    };
    assert_eq!(request.ch, 'a');
}
