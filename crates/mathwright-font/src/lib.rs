//! OpenType MATH font provider for Mathwright.
//!
//! The font layer owns every binary font format detail (read-fonts, skrifa, harfrust) and exposes only glyph ids, `em` metrics and typed [`PathCmd`] outlines to the layout engine.

#![deny(unsafe_code)]
#![allow(clippy::result_large_err)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod error;
mod fontset;
mod mathfont;
mod outline;
mod plane1;
mod text;

use std::sync::Arc;

use mathwright_scene::PathCmd;

pub use error::{
    Diagnostic, ErrorGlyph, ErrorInfo, ErrorKind, ErrorLimit, GlyphRef, LimitKind, MathwrightError,
};
pub use fontset::{FontSet, TextShapeResult, TextShapeWarning};
pub use mathfont::MathFont;
pub use plane1::{MathStyle, ascii_of_styled, styled_code_point};

/// Shared font bytes.
/// The font set owns one reference and fonts are parsed lazily over it.
pub type FontData = Arc<[u8]>;

/// Glyph ink bounds in `em`, relative to the glyph origin, y axis pointing up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InkBox {
    /// Left edge (`x_bearing`).
    pub left: f64,
    /// Right edge (`x_bearing + width`).
    pub right: f64,
    /// Top edge (`y_bearing`).
    pub top: f64,
    /// Bottom edge (`y_bearing - height`).
    pub bottom: f64,
}

impl InkBox {
    /// Ink width in `em`.
    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    /// Ink height in `em`.
    pub fn height(&self) -> f64 {
        self.top - self.bottom
    }
}

/// A resolved glyph with metrics in `em`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedGlyph {
    /// Glyph id inside the font.
    pub glyph: u32,
    /// Horizontal advance in `em`.
    pub advance: f64,
    /// Ink bounds in `em`, when the glyph has ink.
    pub ink: Option<InkBox>,
    /// Math italics correction in `em`.
    pub italic: f64,
    /// Top accent attachment point in `em` from the glyph origin, when present in `MATH`.
    pub top_accent: Option<f64>,
}

impl ResolvedGlyph {
    /// Creates a zero-metric placeholder for a missing glyph.
    pub fn missing() -> Self {
        Self {
            glyph: 0,
            advance: 0.0,
            ink: None,
            italic: 0.0,
            top_accent: None,
        }
    }
}

/// A stretchable glyph choice: either a single glyph or an assembly of parts.
#[derive(Clone, Debug, PartialEq)]
pub enum GlyphChoice {
    /// A single glyph (base glyph or a size variant).
    Glyph(ResolvedGlyph),
    /// A glyph assembly made of bottom-to-top (or left-to-right) parts.
    Assembly(Vec<AssemblyPart>),
}

/// One part of a glyph assembly with lengths in `em` along the stretch direction.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyPart {
    /// Glyph id of the part.
    pub glyph: u32,
    /// Start connector length along the stretch axis in `em`.
    pub start_connector: f64,
    /// End connector length along the stretch axis in `em`.
    pub end_connector: f64,
    /// Full advance along the stretch axis in `em`.
    pub full_advance: f64,
    /// Whether the part can be repeated as an extender.
    pub extender: bool,
}

/// Role of a registered font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// OpenType math font with a `MATH` table.
    Math,
    /// Text font used by `\text{}` shaping.
    Text,
}

impl FontRole {
    /// Stable machine-readable role name.
    pub const fn as_str(self) -> &'static str {
        match self {
            FontRole::Math => "math",
            FontRole::Text => "text",
        }
    }
}

/// One positioned glyph produced by text shaping.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapedGlyph {
    /// Font id selected for this glyph.
    pub font: mathwright_scene::FontId,
    /// Glyph id in the shaped font.
    pub glyph: u32,
    /// Byte offset into the shaped text.
    pub cluster: u32,
    /// Horizontal advance in `em`.
    pub x_advance: f64,
    /// Vertical advance in `em`.
    pub y_advance: f64,
    /// Horizontal offset in `em`.
    pub x_offset: f64,
    /// Vertical offset in `em`.
    pub y_offset: f64,
}

/// Text style requested inside `\text{}`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextStyle {
    /// Bold face requested.
    pub bold: bool,
    /// Italic face requested.
    pub italic: bool,
    /// Monospace face requested.
    pub mono: bool,
}

impl TextStyle {
    /// Normal upright text.
    pub const NORMAL: TextStyle = TextStyle {
        bold: false,
        italic: false,
        mono: false,
    };
}

/// Every OpenType `MATH` constant, in specification order (their numeric values are the discriminant values and match HarfBuzz's `hb_ot_math_constant_t`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum MathConstant {
    ScriptPercentScaleDown = 0,
    ScriptScriptPercentScaleDown = 1,
    DelimitedSubFormulaMinHeight = 2,
    DisplayOperatorMinHeight = 3,
    MathLeading = 4,
    AxisHeight = 5,
    AccentBaseHeight = 6,
    FlattenedAccentBaseHeight = 7,
    SubscriptShiftDown = 8,
    SubscriptTopMax = 9,
    SubscriptBaselineDropMin = 10,
    SuperscriptShiftUp = 11,
    SuperscriptShiftUpCramped = 12,
    SuperscriptBottomMin = 13,
    SuperscriptBaselineDropMax = 14,
    SubSuperscriptGapMin = 15,
    SuperscriptBottomMaxWithSubscript = 16,
    SpaceAfterScript = 17,
    UpperLimitGapMin = 18,
    UpperLimitBaselineRiseMin = 19,
    LowerLimitGapMin = 20,
    LowerLimitBaselineDropMin = 21,
    StackTopShiftUp = 22,
    StackTopDisplayStyleShiftUp = 23,
    StackBottomShiftDown = 24,
    StackBottomDisplayStyleShiftDown = 25,
    StackGapMin = 26,
    StackDisplayStyleGapMin = 27,
    StretchStackTopShiftUp = 28,
    StretchStackBottomShiftDown = 29,
    StretchStackGapAboveMin = 30,
    StretchStackGapBelowMin = 31,
    FractionNumeratorShiftUp = 32,
    FractionNumeratorDisplayStyleShiftUp = 33,
    FractionDenominatorShiftDown = 34,
    FractionDenominatorDisplayStyleShiftDown = 35,
    FractionNumeratorGapMin = 36,
    FractionNumDisplayStyleGapMin = 37,
    FractionRuleThickness = 38,
    FractionDenominatorGapMin = 39,
    FractionDenomDisplayStyleGapMin = 40,
    SkewedFractionHorizontalGap = 41,
    SkewedFractionVerticalGap = 42,
    OverbarVerticalGap = 43,
    OverbarRuleThickness = 44,
    OverbarExtraAscender = 45,
    UnderbarVerticalGap = 46,
    UnderbarRuleThickness = 47,
    UnderbarExtraDescender = 48,
    RadicalVerticalGap = 49,
    RadicalDisplayStyleVerticalGap = 50,
    RadicalRuleThickness = 51,
    RadicalExtraAscender = 52,
    RadicalKernBeforeDegree = 53,
    RadicalKernAfterDegree = 54,
    RadicalDegreeBottomRaisePercent = 55,
}

impl MathConstant {
    /// Number of `MATH` constants.
    pub const COUNT: usize = 56;

    /// All `MATH` constants in specification order.
    pub const ALL: [MathConstant; MathConstant::COUNT] = [
        MathConstant::ScriptPercentScaleDown,
        MathConstant::ScriptScriptPercentScaleDown,
        MathConstant::DelimitedSubFormulaMinHeight,
        MathConstant::DisplayOperatorMinHeight,
        MathConstant::MathLeading,
        MathConstant::AxisHeight,
        MathConstant::AccentBaseHeight,
        MathConstant::FlattenedAccentBaseHeight,
        MathConstant::SubscriptShiftDown,
        MathConstant::SubscriptTopMax,
        MathConstant::SubscriptBaselineDropMin,
        MathConstant::SuperscriptShiftUp,
        MathConstant::SuperscriptShiftUpCramped,
        MathConstant::SuperscriptBottomMin,
        MathConstant::SuperscriptBaselineDropMax,
        MathConstant::SubSuperscriptGapMin,
        MathConstant::SuperscriptBottomMaxWithSubscript,
        MathConstant::SpaceAfterScript,
        MathConstant::UpperLimitGapMin,
        MathConstant::UpperLimitBaselineRiseMin,
        MathConstant::LowerLimitGapMin,
        MathConstant::LowerLimitBaselineDropMin,
        MathConstant::StackTopShiftUp,
        MathConstant::StackTopDisplayStyleShiftUp,
        MathConstant::StackBottomShiftDown,
        MathConstant::StackBottomDisplayStyleShiftDown,
        MathConstant::StackGapMin,
        MathConstant::StackDisplayStyleGapMin,
        MathConstant::StretchStackTopShiftUp,
        MathConstant::StretchStackBottomShiftDown,
        MathConstant::StretchStackGapAboveMin,
        MathConstant::StretchStackGapBelowMin,
        MathConstant::FractionNumeratorShiftUp,
        MathConstant::FractionNumeratorDisplayStyleShiftUp,
        MathConstant::FractionDenominatorShiftDown,
        MathConstant::FractionDenominatorDisplayStyleShiftDown,
        MathConstant::FractionNumeratorGapMin,
        MathConstant::FractionNumDisplayStyleGapMin,
        MathConstant::FractionRuleThickness,
        MathConstant::FractionDenominatorGapMin,
        MathConstant::FractionDenomDisplayStyleGapMin,
        MathConstant::SkewedFractionHorizontalGap,
        MathConstant::SkewedFractionVerticalGap,
        MathConstant::OverbarVerticalGap,
        MathConstant::OverbarRuleThickness,
        MathConstant::OverbarExtraAscender,
        MathConstant::UnderbarVerticalGap,
        MathConstant::UnderbarRuleThickness,
        MathConstant::UnderbarExtraDescender,
        MathConstant::RadicalVerticalGap,
        MathConstant::RadicalDisplayStyleVerticalGap,
        MathConstant::RadicalRuleThickness,
        MathConstant::RadicalExtraAscender,
        MathConstant::RadicalKernBeforeDegree,
        MathConstant::RadicalKernAfterDegree,
        MathConstant::RadicalDegreeBottomRaisePercent,
    ];

    /// Returns the constant for a numeric discriminant.
    pub fn from_u8(value: u8) -> Option<Self> {
        if (value as usize) < Self::COUNT {
            // SAFETY-free: discriminants are contiguous 0..55.
            Some(Self::from_index(value as usize)?)
        } else {
            None
        }
    }

    fn from_index(value: usize) -> Option<Self> {
        const ALL: [MathConstant; MathConstant::COUNT] = [
            MathConstant::ScriptPercentScaleDown,
            MathConstant::ScriptScriptPercentScaleDown,
            MathConstant::DelimitedSubFormulaMinHeight,
            MathConstant::DisplayOperatorMinHeight,
            MathConstant::MathLeading,
            MathConstant::AxisHeight,
            MathConstant::AccentBaseHeight,
            MathConstant::FlattenedAccentBaseHeight,
            MathConstant::SubscriptShiftDown,
            MathConstant::SubscriptTopMax,
            MathConstant::SubscriptBaselineDropMin,
            MathConstant::SuperscriptShiftUp,
            MathConstant::SuperscriptShiftUpCramped,
            MathConstant::SuperscriptBottomMin,
            MathConstant::SuperscriptBaselineDropMax,
            MathConstant::SubSuperscriptGapMin,
            MathConstant::SuperscriptBottomMaxWithSubscript,
            MathConstant::SpaceAfterScript,
            MathConstant::UpperLimitGapMin,
            MathConstant::UpperLimitBaselineRiseMin,
            MathConstant::LowerLimitGapMin,
            MathConstant::LowerLimitBaselineDropMin,
            MathConstant::StackTopShiftUp,
            MathConstant::StackTopDisplayStyleShiftUp,
            MathConstant::StackBottomShiftDown,
            MathConstant::StackBottomDisplayStyleShiftDown,
            MathConstant::StackGapMin,
            MathConstant::StackDisplayStyleGapMin,
            MathConstant::StretchStackTopShiftUp,
            MathConstant::StretchStackBottomShiftDown,
            MathConstant::StretchStackGapAboveMin,
            MathConstant::StretchStackGapBelowMin,
            MathConstant::FractionNumeratorShiftUp,
            MathConstant::FractionNumeratorDisplayStyleShiftUp,
            MathConstant::FractionDenominatorShiftDown,
            MathConstant::FractionDenominatorDisplayStyleShiftDown,
            MathConstant::FractionNumeratorGapMin,
            MathConstant::FractionNumDisplayStyleGapMin,
            MathConstant::FractionRuleThickness,
            MathConstant::FractionDenominatorGapMin,
            MathConstant::FractionDenomDisplayStyleGapMin,
            MathConstant::SkewedFractionHorizontalGap,
            MathConstant::SkewedFractionVerticalGap,
            MathConstant::OverbarVerticalGap,
            MathConstant::OverbarRuleThickness,
            MathConstant::OverbarExtraAscender,
            MathConstant::UnderbarVerticalGap,
            MathConstant::UnderbarRuleThickness,
            MathConstant::UnderbarExtraDescender,
            MathConstant::RadicalVerticalGap,
            MathConstant::RadicalDisplayStyleVerticalGap,
            MathConstant::RadicalRuleThickness,
            MathConstant::RadicalExtraAscender,
            MathConstant::RadicalKernBeforeDegree,
            MathConstant::RadicalKernAfterDegree,
            MathConstant::RadicalDegreeBottomRaisePercent,
        ];
        ALL.get(value).copied()
    }
}

/// The layout engine's single view of a math font.
pub trait MathFontProvider {
    /// Resolves a character in a mathematical style, or `None` when the style has no mapping or the font has no glyph for it.
    fn glyph(&self, ch: char, style: MathStyle) -> Option<ResolvedGlyph>;

    /// Resolves glyph metrics by raw glyph id.
    fn glyph_by_id(&self, glyph: u32) -> Option<ResolvedGlyph>;

    /// Chooses a vertical glyph variant or assembly for `target_height_em`.
    fn delimiter(&self, ch: char, target_height_em: f64, style: MathStyle) -> GlyphChoice;

    /// Chooses a horizontal glyph variant or assembly for `target_width_em`.
    fn horizontal(&self, ch: char, target_width_em: f64, style: MathStyle) -> GlyphChoice;

    /// Returns a `MATH` constant in `em`.
    fn constant(&self, constant: MathConstant) -> f64;

    /// Returns the math italics correction of a glyph in `em`.
    fn italics_correction(&self, glyph: u32) -> f64;

    /// Returns the top accent attachment point of a glyph in `em` (half the advance by default).
    fn top_accent_attachment(&self, glyph: u32) -> f64;

    /// Returns the script scale for a script level (`0` = base, `1` = script, `2` = scriptscript).
    fn script_scale(&self, level: u8) -> f64;

    /// Shapes text for `\text{}` into positioned glyphs in `em`.
    fn shape_text(&self, text: &str, style: &TextStyle) -> Vec<ShapedGlyph>;

    /// Returns the outline of a glyph in `em`, cached inside the provider.
    fn outline(&self, glyph: u32) -> Option<Arc<[PathCmd]>>;

    /// Returns the number of glyphs in the font.
    fn num_glyphs(&self) -> u32;

    /// Returns the minimum connector overlap for glyph assemblies in `em`.
    fn min_connector_overlap(&self) -> f64;
}
