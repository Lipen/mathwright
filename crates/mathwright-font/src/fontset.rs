//! Font registry: math fonts, text fonts, default selections and cache fingerprint.

use std::sync::Arc;

use mathwright_scene::{FontId, PathCmd};
use sha2::{Digest, Sha256};

use crate::mathfont::Face;
use crate::plane1::MathStyle;
use crate::{
    FontData, FontRole, GlyphChoice, MathConstant, MathFont, MathFontProvider, MathwrightError,
    ResolvedGlyph, ShapedGlyph, TextStyle,
};

/// Warning emitted when no font in the text chain covers a shaped cluster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextShapeWarning {
    /// Uncovered cluster text.
    pub cluster: String,
    /// First Unicode code point of the cluster.
    pub code_point: Option<u32>,
    /// Font ids tried for this cluster in chain order.
    pub tried_font_ids: Vec<FontId>,
}

/// Result of shaped text with per-cluster font fallback.
#[derive(Clone, Debug, PartialEq)]
pub struct TextShapeResult {
    /// Positioned glyphs with their selected font ids.
    pub glyphs: Vec<ShapedGlyph>,
    /// Clusters that no chain font covered.
    pub warnings: Vec<TextShapeWarning>,
}

#[derive(Clone)]
pub(crate) struct TextFont {
    pub(crate) face: Face,
    pub(crate) data_digest: [u8; 32],
}

impl TextFont {
    fn new(name: &str, data: FontData) -> Result<Self, MathwrightError> {
        let face = Face::new(name, data.clone())?;
        let digest: [u8; 32] = Sha256::digest(&data).into();
        Ok(Self {
            face,
            data_digest: digest,
        })
    }
}

#[derive(Clone)]
pub(crate) enum FontEntry {
    Math {
        font: Box<MathFont>,
        data_digest: [u8; 32],
    },
    Text(TextFont),
}

impl FontEntry {
    fn face(&self) -> &Face {
        match self {
            FontEntry::Math { font, .. } => font.face(),
            FontEntry::Text(text) => &text.face,
        }
    }

    fn data_digest(&self) -> [u8; 32] {
        match self {
            FontEntry::Math { data_digest, .. } => *data_digest,
            FontEntry::Text(text) => text.data_digest,
        }
    }
}

/// Registry of fonts used by layout and rendering.
///
/// Font ids are indices in registration order. The fingerprint covers registered font bytes, names and default selections, so any change invalidates layout caches automatically.
#[derive(Clone)]
pub struct FontSet {
    entries: Vec<FontEntry>,
    default_math: Option<FontId>,
    default_text: Option<FontId>,
    text_fallbacks: Vec<FontId>,
    fingerprint: u64,
    version: u32,
}

impl Default for FontSet {
    fn default() -> Self {
        Self::new()
    }
}

impl FontSet {
    /// Creates an empty font set.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            default_math: None,
            default_text: None,
            text_fallbacks: Vec::new(),
            fingerprint: 0,
            version: 0,
        }
    }

    /// Registers an OpenType math font. Fails when the font lacks a valid `MATH` table or a Unicode `cmap`.
    pub fn register_math_font(
        &mut self,
        name: &str,
        data: FontData,
    ) -> Result<FontId, MathwrightError> {
        let digest: [u8; 32] = Sha256::digest(&data).into();
        let font = MathFont::new(name, data)?;
        let id = u32::try_from(self.entries.len())
            .map_err(|_| MathwrightError::font("too many registered fonts"))?;
        self.entries.push(FontEntry::Math {
            font: Box::new(font),
            data_digest: digest,
        });
        self.refresh();
        Ok(id)
    }

    /// Registers a font used for `\text{}` shaping. The font does not need a `MATH` table.
    pub fn register_text_font(
        &mut self,
        name: &str,
        data: FontData,
    ) -> Result<FontId, MathwrightError> {
        let text = TextFont::new(name, data)?;
        let id = u32::try_from(self.entries.len())
            .map_err(|_| MathwrightError::font("too many registered fonts"))?;
        self.entries.push(FontEntry::Text(text));
        self.refresh();
        Ok(id)
    }

    /// Selects the default math font.
    pub fn set_default_math_font(&mut self, id: FontId) -> Result<(), MathwrightError> {
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { .. }) => {
                self.default_math = Some(id);
                self.refresh();
                Ok(())
            }
            Some(FontEntry::Text(_)) => Err(MathwrightError::font(format!(
                "font #{id} is not a math font"
            ))),
            None => Err(MathwrightError::font(format!("unknown font id {id}"))),
        }
    }

    /// Selects the primary text font used for `\text{}`.
    pub fn set_default_text_font(&mut self, id: FontId) -> Result<(), MathwrightError> {
        self.require_text_font(id)?;
        self.default_text = Some(id);
        self.text_fallbacks.retain(|fallback| *fallback != id);
        self.refresh();
        Ok(())
    }

    /// Adds a text font at the end of the fallback chain when it is not already present.
    pub fn add_text_font_fallback(&mut self, id: FontId) -> Result<(), MathwrightError> {
        self.require_text_font(id)?;
        if self.default_text == Some(id) || self.text_fallbacks.contains(&id) {
            return Ok(());
        }
        self.text_fallbacks.push(id);
        self.refresh();
        Ok(())
    }

    /// Replaces the text fallback chain in explicit order.
    pub fn set_text_font_fallbacks(&mut self, ids: &[FontId]) -> Result<(), MathwrightError> {
        let mut seen = std::collections::BTreeSet::new();
        for &id in ids {
            self.require_text_font(id)?;
            if self.default_text == Some(id) {
                return Err(MathwrightError::invalid_argument(format!(
                    "default text font #{id} cannot also appear in the fallback chain"
                )));
            }
            if !seen.insert(id) {
                return Err(MathwrightError::invalid_argument(format!(
                    "duplicate text fallback font #{id}"
                )));
            }
        }
        self.text_fallbacks = ids.to_vec();
        self.refresh();
        Ok(())
    }

    /// Clears the explicit text fallback chain.
    pub fn clear_text_font_fallbacks(&mut self) {
        if self.text_fallbacks.is_empty() {
            return;
        }
        self.text_fallbacks.clear();
        self.refresh();
    }

    /// Clears the primary text font so text shaping falls back to the default math font.
    pub fn clear_default_text_font(&mut self) {
        if self.default_text.is_none() {
            return;
        }
        self.default_text = None;
        self.refresh();
    }

    fn require_text_font(&self, id: FontId) -> Result<(), MathwrightError> {
        match self.entries.get(id as usize) {
            Some(FontEntry::Text(_)) => Ok(()),
            Some(FontEntry::Math { .. }) => Err(MathwrightError::invalid_argument(format!(
                "font #{id} is not a text font"
            ))),
            None => Err(MathwrightError::invalid_argument(format!(
                "unknown font id {id}"
            ))),
        }
    }

    /// Returns the role of a registered font.
    pub fn font_role(&self, id: FontId) -> Option<FontRole> {
        match self.entries.get(id as usize)? {
            FontEntry::Math { .. } => Some(FontRole::Math),
            FontEntry::Text(_) => Some(FontRole::Text),
        }
    }

    /// Returns whether a registered font contains an OpenType `MATH` table.
    pub fn has_math_table(&self, id: FontId) -> Option<bool> {
        Some(self.entries.get(id as usize)?.face().has_math_table())
    }

    /// Returns the explicit text fallback chain in order.
    pub fn text_font_fallbacks(&self) -> &[FontId] {
        &self.text_fallbacks
    }

    /// Returns the effective shaping chain, including the primary text font or implicit math fallback.
    pub fn text_font_chain(&self) -> Vec<FontId> {
        let mut chain = Vec::new();
        if let Some(id) = self.default_text {
            chain.push(id);
        }
        for &id in &self.text_fallbacks {
            if !chain.contains(&id) {
                chain.push(id);
            }
        }
        if chain.is_empty()
            && let Some(id) = self.default_math
        {
            chain.push(id);
        }
        chain
    }

    /// Returns the id of the default math font, if any.
    pub fn default_math_id(&self) -> Option<FontId> {
        self.default_math
    }

    /// Returns the default math font, if set.
    pub fn default_math(&self) -> Option<&MathFont> {
        let id = self.default_math?;
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { font, .. }) => Some(font.as_ref()),
            _ => None,
        }
    }

    /// Returns a math font by id.
    pub fn math_font(&self, id: FontId) -> Option<&MathFont> {
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { font, .. }) => Some(font.as_ref()),
            _ => None,
        }
    }

    /// Returns the font id used for `\text{}` glyphs (text font if registered, otherwise the default math font).
    pub fn text_font_id(&self) -> Option<FontId> {
        self.default_text.or(self.default_math)
    }

    /// Returns the number of registered fonts.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no fonts are registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns a hash of registered font names, bytes and default selections. Changes on every registration or default switch.
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// Monotonic registration and selection version.
    /// Starts at 0 and bumps on any change.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Returns the outline of a glyph in any registered font, cached inside the font entry.
    pub fn outline(&self, font: FontId, glyph: u32) -> Option<Arc<[PathCmd]>> {
        self.entries.get(font as usize)?.face().outline_arc(glyph)
    }

    /// Returns the number of glyphs in a registered font.
    pub fn num_glyphs_of(&self, font: FontId) -> Option<u32> {
        Some(self.entries.get(font as usize)?.face().num_glyphs)
    }

    /// Returns `true` when `glyph` is a valid glyph id in `font`.
    pub fn has_glyph(&self, font: FontId, glyph: u32) -> bool {
        self.entries
            .get(font as usize)
            .is_some_and(|entry| glyph < entry.face().num_glyphs)
    }

    /// Returns the glyph advance in `em` for any registered font (used for text glyphs).
    pub fn advance(&self, font: FontId, glyph: u32) -> Option<f64> {
        Some(self.entries.get(font as usize)?.face().advance_em(glyph))
    }

    /// Returns a deterministic Unicode fallback for a glyph without a Scene text run.
    pub fn unicode_for_glyph(&self, font: FontId, glyph: u32) -> Option<char> {
        self.entries
            .get(font as usize)?
            .face()
            .unicode_for_glyph(glyph)
    }

    /// Returns glyph metrics in `em` for any registered font (used for text glyphs).
    pub fn metrics(&self, font: FontId, glyph: u32) -> Option<ResolvedGlyph> {
        let face = self.entries.get(font as usize)?.face();
        if glyph >= face.num_glyphs {
            return None;
        }
        Some(ResolvedGlyph {
            glyph,
            advance: face.advance_em(glyph),
            ink: face.ink_em(glyph),
            italic: 0.0,
            top_accent: None,
        })
    }

    /// Returns font name by id.
    pub fn name(&self, id: FontId) -> Option<&str> {
        Some(self.entries.get(id as usize)?.face().name.as_str())
    }

    /// Returns a deterministic fingerprint for one registered font.
    pub fn font_fingerprint(&self, id: FontId) -> Option<u64> {
        let digest = self.entries.get(id as usize)?.data_digest();
        Some(u64::from_le_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]))
    }

    /// Returns the default text font id, if set.
    pub fn default_text_font_id(&self) -> Option<FontId> {
        self.default_text
    }

    /// Returns the units per em of a registered font.
    pub fn units_per_em(&self, id: FontId) -> Option<f64> {
        Some(self.entries.get(id as usize)?.face().units_per_em)
    }

    /// Returns the glyph count of a registered font.
    pub fn glyph_count(&self, id: FontId) -> Option<u32> {
        Some(self.entries.get(id as usize)?.face().num_glyphs)
    }

    /// Returns the number of Unicode code points mapped by a registered font.
    pub fn code_point_count(&self, id: FontId) -> usize {
        self.entries
            .get(id as usize)
            .map(|entry| entry.face().code_point_count())
            .unwrap_or(0)
    }

    /// Returns variant and assembly counts for a registered math font.
    pub fn variant_counts(&self, id: FontId) -> (u64, u64) {
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { font, .. }) => (font.variant_count(), font.assembly_count()),
            _ => (0, 0),
        }
    }

    /// Returns all `MATH` constants for a registered math font.
    pub fn math_constants(&self, id: FontId) -> Option<Vec<(MathConstant, f64)>> {
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { font, .. }) => Some(
                MathConstant::ALL
                    .iter()
                    .map(|constant| (*constant, font.math_constant(*constant)))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Resolves a character in a math font for coverage queries.
    pub fn glyph_in_font(&self, id: FontId, ch: char, style: MathStyle) -> Option<ResolvedGlyph> {
        match self.entries.get(id as usize) {
            Some(FontEntry::Math { font, .. }) => font.glyph(ch, style),
            _ => None,
        }
    }

    fn shape_in_font(
        &self,
        id: FontId,
        text: &str,
        style: &TextStyle,
        offset: usize,
    ) -> Vec<ShapedGlyph> {
        let Some(entry) = self.entries.get(id as usize) else {
            return Vec::new();
        };
        entry
            .face()
            .shape_text(text, style)
            .into_iter()
            .map(|mut glyph| {
                glyph.font = id;
                glyph.cluster = glyph
                    .cluster
                    .saturating_add(u32::try_from(offset).unwrap_or(u32::MAX));
                glyph
            })
            .collect()
    }

    /// Shapes text with per-cluster fallback across the configured text font chain.
    pub fn shape_text_with_fallback(&self, text: &str, style: &TextStyle) -> TextShapeResult {
        let chain = self.text_font_chain();
        if text.is_empty() || chain.is_empty() {
            return TextShapeResult {
                glyphs: Vec::new(),
                warnings: Vec::new(),
            };
        }
        let primary = self.shape_in_font(chain[0], text, style, 0);
        if primary.is_empty() {
            return TextShapeResult {
                glyphs: Vec::new(),
                warnings: Vec::new(),
            };
        }
        let mut glyphs = Vec::with_capacity(primary.len());
        let mut warnings = Vec::new();
        let mut index = 0;
        while index < primary.len() {
            let start = primary[index].cluster as usize;
            let mut end_index = index + 1;
            while end_index < primary.len() && primary[end_index].cluster as usize == start {
                end_index += 1;
            }
            let end = primary
                .get(end_index)
                .map(|glyph| glyph.cluster as usize)
                .unwrap_or(text.len())
                .min(text.len());
            let cluster_slice = primary[index..end_index].to_vec();
            let primary_covered = cluster_slice.iter().all(|glyph| glyph.glyph != 0);
            if primary_covered {
                glyphs.extend(cluster_slice);
                index = end_index;
                continue;
            }
            let valid_range = start < end
                && start <= text.len()
                && end <= text.len()
                && text.is_char_boundary(start)
                && text.is_char_boundary(end);
            if !valid_range {
                glyphs.extend(cluster_slice);
                index = end_index;
                continue;
            }
            let cluster = &text[start..end];
            let mut chosen = None;
            for &fallback in &chain[1..] {
                let shaped = self.shape_in_font(fallback, cluster, style, start);
                if !shaped.is_empty() && shaped.iter().all(|glyph| glyph.glyph != 0) {
                    chosen = Some(shaped);
                    break;
                }
            }
            if let Some(shaped) = chosen {
                glyphs.extend(shaped);
            } else {
                glyphs.extend(cluster_slice);
                warnings.push(TextShapeWarning {
                    cluster: cluster.to_string(),
                    code_point: cluster.chars().next().map(u32::from),
                    tried_font_ids: chain.clone(),
                });
            }
            index = end_index;
        }
        TextShapeResult { glyphs, warnings }
    }

    fn refresh(&mut self) {
        self.version = self.version.wrapping_add(1);
        let mut hasher = Sha256::new();
        hasher.update(self.default_math.unwrap_or(u32::MAX).to_le_bytes());
        hasher.update(self.default_text.unwrap_or(u32::MAX).to_le_bytes());
        hasher.update((self.text_fallbacks.len() as u64).to_le_bytes());
        for fallback in &self.text_fallbacks {
            hasher.update(fallback.to_le_bytes());
        }
        for entry in &self.entries {
            let face = entry.face();
            hasher.update((face.name.len() as u64).to_le_bytes());
            hasher.update(face.name.as_bytes());
            hasher.update(entry.data_digest());
        }
        let digest: [u8; 32] = hasher.finalize().into();
        self.fingerprint = u64::from_le_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]);
    }
}

impl MathFontProvider for FontSet {
    fn glyph(&self, ch: char, style: MathStyle) -> Option<ResolvedGlyph> {
        self.default_math()?.glyph(ch, style)
    }

    fn glyph_by_id(&self, glyph: u32) -> Option<ResolvedGlyph> {
        self.default_math()?.glyph_by_id(glyph)
    }

    fn delimiter(&self, ch: char, target_height_em: f64, style: MathStyle) -> GlyphChoice {
        match self.default_math() {
            Some(font) => font.delimiter(ch, target_height_em, style),
            None => GlyphChoice::Glyph(ResolvedGlyph::missing()),
        }
    }

    fn horizontal(&self, ch: char, target_width_em: f64, style: MathStyle) -> GlyphChoice {
        match self.default_math() {
            Some(font) => font.horizontal(ch, target_width_em, style),
            None => GlyphChoice::Glyph(ResolvedGlyph::missing()),
        }
    }

    fn constant(&self, constant: MathConstant) -> f64 {
        self.default_math()
            .map(|font| font.constant(constant))
            .unwrap_or(0.0)
    }

    fn italics_correction(&self, glyph: u32) -> f64 {
        self.default_math()
            .map(|font| font.italics_correction(glyph))
            .unwrap_or(0.0)
    }

    fn top_accent_attachment(&self, glyph: u32) -> f64 {
        self.default_math()
            .map(|font| font.top_accent_attachment(glyph))
            .unwrap_or(0.0)
    }

    fn script_scale(&self, level: u8) -> f64 {
        self.default_math()
            .map(|font| font.script_scale(level))
            .unwrap_or(match level {
                0 => 1.0,
                1 => 0.8,
                _ => 0.6,
            })
    }

    fn shape_text(&self, text: &str, style: &TextStyle) -> Vec<ShapedGlyph> {
        self.shape_text_with_fallback(text, style).glyphs
    }

    fn outline(&self, glyph: u32) -> Option<Arc<[PathCmd]>> {
        self.default_math()?.outline(glyph)
    }

    fn num_glyphs(&self) -> u32 {
        self.default_math()
            .map(|font| font.num_glyphs())
            .unwrap_or(0)
    }

    fn min_connector_overlap(&self) -> f64 {
        self.default_math()
            .map(|font| font.min_connector_overlap())
            .unwrap_or(0.0)
    }
}
