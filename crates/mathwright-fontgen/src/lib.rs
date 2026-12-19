//! Independent JSON oracle generator for OpenType math fonts.
//!
//! The generator reads an OTF file directly through read-fonts and skrifa and emits raw
//! constants, glyph metrics, variants, assemblies and sample outlines in `em`.
//! It intentionally does not depend on `mathwright-font` so it stays an independent check.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::path::Path;
use std::sync::Arc;

use read_fonts::model::Font;
use read_fonts::tables::math::{MathConstant as ReadConstant, StretchAxis};
use read_fonts::types::GlyphId;
use read_fonts::{TableProvider, types::Tag};
use serde::{Deserialize, Serialize};

/// Names of the `MATH` constants in specification order.
pub const CONSTANT_NAMES: [&str; 56] = [
    "ScriptPercentScaleDown",
    "ScriptScriptPercentScaleDown",
    "DelimitedSubFormulaMinHeight",
    "DisplayOperatorMinHeight",
    "MathLeading",
    "AxisHeight",
    "AccentBaseHeight",
    "FlattenedAccentBaseHeight",
    "SubscriptShiftDown",
    "SubscriptTopMax",
    "SubscriptBaselineDropMin",
    "SuperscriptShiftUp",
    "SuperscriptShiftUpCramped",
    "SuperscriptBottomMin",
    "SuperscriptBaselineDropMax",
    "SubSuperscriptGapMin",
    "SuperscriptBottomMaxWithSubscript",
    "SpaceAfterScript",
    "UpperLimitGapMin",
    "UpperLimitBaselineRiseMin",
    "LowerLimitGapMin",
    "LowerLimitBaselineDropMin",
    "StackTopShiftUp",
    "StackTopDisplayStyleShiftUp",
    "StackBottomShiftDown",
    "StackBottomDisplayStyleShiftDown",
    "StackGapMin",
    "StackDisplayStyleGapMin",
    "StretchStackTopShiftUp",
    "StretchStackBottomShiftDown",
    "StretchStackGapAboveMin",
    "StretchStackGapBelowMin",
    "FractionNumeratorShiftUp",
    "FractionNumeratorDisplayStyleShiftUp",
    "FractionDenominatorShiftDown",
    "FractionDenominatorDisplayStyleShiftDown",
    "FractionNumeratorGapMin",
    "FractionNumDisplayStyleGapMin",
    "FractionRuleThickness",
    "FractionDenominatorGapMin",
    "FractionDenomDisplayStyleGapMin",
    "SkewedFractionHorizontalGap",
    "SkewedFractionVerticalGap",
    "OverbarVerticalGap",
    "OverbarRuleThickness",
    "OverbarExtraAscender",
    "UnderbarVerticalGap",
    "UnderbarRuleThickness",
    "UnderbarExtraDescender",
    "RadicalVerticalGap",
    "RadicalDisplayStyleVerticalGap",
    "RadicalRuleThickness",
    "RadicalExtraAscender",
    "RadicalKernBeforeDegree",
    "RadicalKernAfterDegree",
    "RadicalDegreeBottomRaisePercent",
];

/// Oracle data for one font.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Oracle {
    /// Font file name.
    pub font: String,
    /// Units per em.
    pub units_per_em: u16,
    /// Number of glyphs.
    pub num_glyphs: u32,
    /// All `MATH` constants in specification order.
    pub constants: Vec<f64>,
    /// Glyph metrics for the selected code points.
    pub glyphs: Vec<GlyphOracle>,
    /// Vertical constructions for the selected characters.
    pub vertical: Vec<ConstructionOracle>,
    /// Horizontal constructions for the selected characters.
    pub horizontal: Vec<ConstructionOracle>,
    /// Sample outlines.
    pub outlines: Vec<OutlineOracle>,
}

/// Glyph metrics in `em`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GlyphOracle {
    /// Unicode code point.
    pub cp: u32,
    /// Glyph id.
    pub glyph: u32,
    /// Horizontal advance in `em`.
    pub advance: f64,
    /// Math italics correction in `em`.
    pub italic: f64,
    /// Top accent attachment in `em`.
    pub top_accent: Option<f64>,
    /// Ink box in `em`.
    pub ink: Option<InkOracle>,
}

/// Ink bounds in `em` with y pointing up.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct InkOracle {
    /// Left edge.
    pub left: f64,
    /// Right edge.
    pub right: f64,
    /// Top edge.
    pub top: f64,
    /// Bottom edge.
    pub bottom: f64,
}

/// Stretch construction for one character.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConstructionOracle {
    /// Unicode code point.
    pub cp: u32,
    /// Base glyph id.
    pub base_glyph: u32,
    /// Size variants in table order.
    pub variants: Vec<VariantOracle>,
    /// Glyph assembly, when present.
    pub assembly: Option<AssemblyOracle>,
}

/// One size variant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VariantOracle {
    /// Variant glyph id.
    pub glyph: u32,
    /// Advance measurement along the stretch axis in `em`.
    pub advance: f64,
    /// Measured ink extent along the stretch axis in `em`.
    pub extent: f64,
}

/// Glyph assembly.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssemblyOracle {
    /// Assembly italics correction in `em`.
    pub italics_correction: f64,
    /// Parts in table order.
    pub parts: Vec<PartOracle>,
}

/// One glyph assembly part.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PartOracle {
    /// Part glyph id.
    pub glyph: u32,
    /// Start connector length in `em`.
    pub start_connector: f64,
    /// End connector length in `em`.
    pub end_connector: f64,
    /// Full advance in `em`.
    pub full_advance: f64,
    /// Whether the part is repeatable.
    pub extender: bool,
}

/// Outline sample for one code point.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OutlineOracle {
    /// Unicode code point.
    pub cp: u32,
    /// Glyph id.
    pub glyph: u32,
    /// Commands as `[tag, coordinates...]`.
    pub cmds: Vec<Vec<serde_json::Value>>,
}

/// Error returned while generating an oracle.
pub type OracleError = String;

/// Code points covered by the oracle.
pub fn selected_code_points() -> Vec<u32> {
    let mut cps: Vec<u32> = Vec::new();
    cps.extend(0x20u32..=0x7E);
    cps.extend(0x391u32..=0x3A9);
    cps.extend(0x3B1u32..=0x3C9);
    let symbols: &[char] = &[
        '±', '∓', '×', '÷', '·', '∗', '⋆', '∘', '•', '∪', '∩', '∧', '∨', '∖', '⊕', '⊗', '⊙', '≤',
        '≥', '≠', '≈', '≅', '≡', '∼', '≃', '≪', '≫', '≺', '≻', '∈', '∉', '⊂', '⊆', '⊃', '⊇', '⊥',
        '∥', '→', '←', '⇒', '⇐', '↔', '⇔', '↦', '∞', '∂', '∇', '∀', '∃', '∅', 'ℓ', 'ℏ', '′', '…',
        '⋯', '⋮', '⋱', '∑', '∏', '∐', '∫', '∬', '∭', '∮', '⋃', '⋂', '⨁', '⨂', '⟨', '⟩', '⌊', '⌋',
        '⌈', '⌉', '‖', '√', '⏞', '⏟', '∠', '∵', '∴', '¬', '∝', '≺', '≻', '⌣', '⌢', '↕', '⇑', '⇓',
        '⇕', '↑', '↓', '⏟', '\u{0302}', '\u{0303}', '\u{20D7}', '¯', '^', '~', '⏞',
    ];
    cps.extend(symbols.iter().map(|ch| *ch as u32));
    let plane1: &[u32] = &[
        0x210E, 0x210A, 0x2102, 0x210D, 0x2115, 0x2119, 0x211A, 0x211D, 0x2124, 0x212C, 0x2130,
        0x2131, 0x210B, 0x2110, 0x2112, 0x2133, 0x211B, 0x212F, 0x2134, 0x212D, 0x210C, 0x2111,
        0x211C, 0x2128, 0x1D400, 0x1D41A, 0x1D7CE, 0x1D434, 0x1D44E, 0x1D538, 0x1D552, 0x1D7D8,
        0x1D49C, 0x1D4B6, 0x1D504, 0x1D51E, 0x1D5A0, 0x1D5BA, 0x1D7E2, 0x1D670, 0x1D68A, 0x1D7F6,
    ];
    cps.extend_from_slice(plane1);
    cps.sort_unstable();
    cps.dedup();
    cps
}

fn vertical_chars() -> Vec<char> {
    vec![
        '(', ')', '[', ']', '{', '}', '|', '‖', '⟨', '⟩', '√', '∑', '∏', '∫', '∮', '⌊', '⌋', '⌈',
        '⌉', '↑', '↓', '⇑', '⇓', '↕', '⇕', '/', '\\', '⌣', '⌢',
    ]
}

fn horizontal_chars() -> Vec<char> {
    vec![
        '⏞', '⏟', '→', '←', '↔', '\u{0302}', '\u{0303}', '\u{20D7}', '¯', '^', '~', '⌣', '⌢',
    ]
}

fn outline_sample_chars() -> Vec<char> {
    vec!['A', 'x', '(', '√', '∑', '∫', '1']
}

struct OutlineSink {
    cmds: Vec<Vec<serde_json::Value>>,
    upem: f64,
}

impl skrifa::PathSink for OutlineSink {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cmds.push(vec![
            serde_json::json!("M"),
            serde_json::json!(f64::from(x) / self.upem),
            serde_json::json!(f64::from(y) / self.upem),
        ]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.cmds.push(vec![
            serde_json::json!("L"),
            serde_json::json!(f64::from(x) / self.upem),
            serde_json::json!(f64::from(y) / self.upem),
        ]);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.cmds.push(vec![
            serde_json::json!("Q"),
            serde_json::json!(f64::from(cx0) / self.upem),
            serde_json::json!(f64::from(cy0) / self.upem),
            serde_json::json!(f64::from(x) / self.upem),
            serde_json::json!(f64::from(y) / self.upem),
        ]);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.cmds.push(vec![
            serde_json::json!("C"),
            serde_json::json!(f64::from(cx0) / self.upem),
            serde_json::json!(f64::from(cy0) / self.upem),
            serde_json::json!(f64::from(cx1) / self.upem),
            serde_json::json!(f64::from(cy1) / self.upem),
            serde_json::json!(f64::from(x) / self.upem),
            serde_json::json!(f64::from(y) / self.upem),
        ]);
    }

    fn close(&mut self) {
        self.cmds.push(vec![serde_json::json!("Z")]);
    }
}

/// Generates oracle data from a font file.
pub fn generate_file(path: &Path) -> Result<Oracle, OracleError> {
    let data = std::fs::read(path).map_err(|error| format!("read font: {error}"))?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("font.otf")
        .to_string();
    generate(&name, Arc::from(data))
}

/// Generates oracle data from font bytes.
pub fn generate(name: &str, data: Arc<[u8]>) -> Result<Oracle, OracleError> {
    let source: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(data);
    let font = Font::new(source, 0).ok_or_else(|| "not a supported font".to_string())?;
    let upem = font.units_per_em();
    let upem_f = f64::from(upem);
    let num_glyphs = font.num_glyphs();
    let math = font
        .tables()
        .math()
        .map_err(|error| format!("missing MATH table: {error}"))?;
    let constants_table = math
        .math_constants()
        .map_err(|error| format!("bad MATH constants: {error}"))?;
    let mut constants = Vec::with_capacity(CONSTANT_NAMES.len());
    for (index, constant) in ReadConstant::ALL.iter().enumerate() {
        let raw = f64::from(constants_table.constant(*constant));
        let is_percent = index == 0 || index == 1 || index == 55;
        constants.push(if is_percent { raw } else { raw / upem_f });
    }

    let charmap = font.charmap();
    let glyph_metrics = font.glyph_metrics();
    let math_info = math.math_glyph_info().ok();
    let italics_table = math_info.as_ref().and_then(|info| {
        info.math_italics_correction_info()
            .and_then(|value| value.ok())
    });
    let accent_table = math_info.as_ref().and_then(|info| {
        info.math_top_accent_attachment()
            .and_then(|value| value.ok())
    });
    let variants = math
        .math_variants()
        .map_err(|error| format!("bad MATH variants: {error}"))?;

    let measure_ink = |glyph: u32| -> Option<InkOracle> {
        let extents = glyph_metrics.extents(GlyphId::new(glyph))?;
        if !(extents.width > 0.0 || extents.height > 0.0) {
            return None;
        }
        Some(InkOracle {
            left: f64::from(extents.x_bearing) / upem_f,
            right: f64::from(extents.x_bearing + extents.width) / upem_f,
            top: f64::from(extents.y_bearing) / upem_f,
            bottom: f64::from(extents.y_bearing - extents.height) / upem_f,
        })
    };

    let mut glyphs = Vec::new();
    for cp in selected_code_points() {
        let Some(glyph_id) = charmap.map_unicode(cp) else {
            continue;
        };
        let glyph = glyph_id.to_u32();
        let advance = f64::from(glyph_metrics.h_advance(glyph_id)) / upem_f;
        let italic = italics_table
            .as_ref()
            .and_then(|table| table.correction(glyph_id))
            .map(|value| f64::from(value) / upem_f)
            .unwrap_or(0.0);
        let top_accent = accent_table
            .as_ref()
            .and_then(|table| table.attachment(glyph_id))
            .map(|value| f64::from(value) / upem_f);
        glyphs.push(GlyphOracle {
            cp,
            glyph,
            advance,
            italic,
            top_accent,
            ink: measure_ink(glyph),
        });
    }

    let build_construction = |ch: char, axis: StretchAxis| -> Option<ConstructionOracle> {
        let cp = ch as u32;
        let glyph_id = charmap.map_unicode(cp)?;
        let base_glyph = glyph_id.to_u32();
        let construction = variants.glyph_construction(glyph_id, axis)?;
        let extent_of = |glyph: u32| -> f64 {
            match (axis, measure_ink(glyph)) {
                (StretchAxis::Vertical, Some(ink)) => ink.top - ink.bottom,
                (StretchAxis::Horizontal, Some(ink)) => ink.right - ink.left,
                (StretchAxis::Vertical, None) => 0.0,
                (StretchAxis::Horizontal, None) => {
                    f64::from(glyph_metrics.h_advance(GlyphId::new(glyph))) / upem_f
                }
            }
        };
        let variant_list = construction
            .math_glyph_variant_records()
            .iter()
            .map(|record| {
                let glyph = record.variant_glyph().to_u32();
                VariantOracle {
                    glyph,
                    advance: f64::from(record.advance_measurement().to_u16()) / upem_f,
                    extent: extent_of(glyph),
                }
            })
            .collect();
        let assembly = match construction.glyph_assembly() {
            Some(Ok(assembly)) => {
                let parts: Vec<PartOracle> = assembly
                    .part_records()
                    .iter()
                    .map(|record| PartOracle {
                        glyph: record.glyph_id().to_u32(),
                        start_connector: f64::from(record.start_connector_length().to_u16())
                            / upem_f,
                        end_connector: f64::from(record.end_connector_length().to_u16()) / upem_f,
                        full_advance: f64::from(record.full_advance().to_u16()) / upem_f,
                        extender: record.part_flags().bits() & 1 != 0,
                    })
                    .collect();
                if parts.is_empty() {
                    None
                } else {
                    Some(AssemblyOracle {
                        italics_correction: f64::from(
                            assembly.italics_correction().value().to_i16(),
                        ) / upem_f,
                        parts,
                    })
                }
            }
            _ => None,
        };
        Some(ConstructionOracle {
            cp,
            base_glyph,
            variants: variant_list,
            assembly,
        })
    };

    let vertical = vertical_chars()
        .into_iter()
        .filter_map(|ch| build_construction(ch, StretchAxis::Vertical))
        .collect();
    let horizontal = horizontal_chars()
        .into_iter()
        .filter_map(|ch| build_construction(ch, StretchAxis::Horizontal))
        .collect();

    let mut outlines = Vec::new();
    let scaler = skrifa::ScalerFont::unhinted(font.clone(), None);
    for ch in outline_sample_chars() {
        let cp = ch as u32;
        let Some(glyph_id) = charmap.map_unicode(cp) else {
            continue;
        };
        let Some(outline) = scaler.outline(glyph_id) else {
            continue;
        };
        let mut sink = OutlineSink {
            cmds: Vec::new(),
            upem: upem_f,
        };
        if outline.draw(skrifa::DrawMemory::Scratch, &mut sink).is_ok() {
            outlines.push(OutlineOracle {
                cp,
                glyph: glyph_id.to_u32(),
                cmds: sink.cmds,
            });
        }
    }

    Ok(Oracle {
        font: name.to_string(),
        units_per_em: upem,
        num_glyphs,
        constants,
        glyphs,
        vertical,
        horizontal,
        outlines,
    })
}

/// Serializes an oracle as pretty JSON with a trailing newline.
pub fn to_json(oracle: &Oracle) -> Result<String, OracleError> {
    let mut text = serde_json::to_string_pretty(oracle).map_err(|error| error.to_string())?;
    text.push('\n');
    Ok(text)
}

/// Helper to check that a tag exists in the font tables (used by CLI diagnostics).
pub fn has_table(font: &Font, tag: &[u8; 4]) -> bool {
    font.tables().data_for_tag(Tag::new(tag)).is_some()
}
