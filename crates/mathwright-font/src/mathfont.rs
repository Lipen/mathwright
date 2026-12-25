//! Runtime OpenType `MATH` font wrapper.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use mathwright_scene::PathCmd;
use read_fonts::TableProvider;
use read_fonts::model::Font;
use read_fonts::tables::math::{Math, StretchAxis};
use read_fonts::types::GlyphId;

use crate::outline::draw_outline;
use crate::plane1::{MathStyle, styled_code_point};
use crate::text::shape;
use crate::{
    AssemblyPart, FontData, GlyphChoice, InkBox, MathConstant, MathFontProvider, MathwrightError,
    ResolvedGlyph, ShapedGlyph, TextStyle,
};

/// A validated math font with precomputed char-map and `MATH` constants.
///
/// Fonts live inside a [`crate::FontSet`] behind shared references.
#[derive(Clone)]
pub(crate) struct Face {
    pub(crate) name: String,
    pub(crate) font: Font,
    pub(crate) units_per_em: f64,
    pub(crate) num_glyphs: u32,
    pub(crate) outlines: Arc<RwLock<BTreeMap<u32, Arc<[PathCmd]>>>>,
}

impl Face {
    pub(crate) fn new(name: &str, data: FontData) -> Result<Self, MathwrightError> {
        if name.is_empty() {
            return Err(MathwrightError::font("font name must not be empty"));
        }
        let source: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(data.clone());
        let font = Font::new(source, 0)
            .ok_or_else(|| MathwrightError::font(format!("{name}: not a supported font")))?;
        let units_per_em = f64::from(font.units_per_em());
        if !(units_per_em.is_finite() && units_per_em > 0.0) {
            return Err(MathwrightError::font(format!("{name}: invalid unitsPerEm")));
        }
        let num_glyphs = font.num_glyphs();
        Ok(Self {
            name: name.to_string(),
            font,
            units_per_em,
            num_glyphs,
            outlines: Arc::new(RwLock::new(BTreeMap::new())),
        })
    }

    pub(crate) fn advance_em(&self, glyph: u32) -> f64 {
        if glyph >= self.num_glyphs {
            return 0.0;
        }
        let value = self.font.glyph_metrics().h_advance(GlyphId::new(glyph));
        f64::from(value) / self.units_per_em
    }

    pub(crate) fn unicode_for_glyph(&self, glyph: u32) -> Option<char> {
        if glyph >= self.num_glyphs {
            return None;
        }
        let mut best: Option<u32> = None;
        for (codepoint, mapped) in self.font.charmap().unicodes() {
            if mapped.to_u32() == glyph {
                best = Some(best.map_or(codepoint, |current| current.min(codepoint)));
            }
        }
        if let Some(codepoint) = best
            && let Some(ch) = char::from_u32(codepoint)
        {
            return Some(ch);
        }
        let name = self.font.glyph_name(GlyphId::new(glyph))?;
        let base = name.as_str().split('.').next().unwrap_or("");
        if base.is_empty() {
            return None;
        }
        let known = match base {
            "parenleft" => Some('('),
            "parenright" => Some(')'),
            "bracketleft" => Some('['),
            "bracketright" => Some(']'),
            "braceleft" => Some('{'),
            "braceright" => Some('}'),
            "summation" => Some('\u{2211}'),
            "integral" => Some('\u{222B}'),
            "product" => Some('\u{220F}'),
            "radical" => Some('\u{221A}'),
            "element" => Some('\u{2208}'),
            "infinity" => Some('\u{221E}'),
            "minus" => Some('\u{2212}'),
            "plus" => Some('+'),
            "equal" => Some('='),
            "period" => Some('.'),
            "comma" => Some(','),
            "colon" => Some(':'),
            "semicolon" => Some(';'),
            "space" => Some(' '),
            "slash" => Some('/'),
            "bar" => Some('|'),
            "less" => Some('<'),
            "greater" => Some('>'),
            "exclam" => Some('!'),
            "question" => Some('?'),
            "asterisk" => Some('*'),
            _ => None,
        };
        if known.is_some() {
            return known;
        }
        if let Some(hex) = base.strip_prefix("uni")
            && hex.len() == 4
            && let Ok(value) = u32::from_str_radix(hex, 16)
            && let Some(ch) = char::from_u32(value)
        {
            return Some(ch);
        }
        let mut chars = base.chars();
        let ch = chars.next()?;
        if chars.next().is_none() && ch.is_ascii() {
            Some(ch)
        } else {
            None
        }
    }

    pub(crate) fn ink_em(&self, glyph: u32) -> Option<InkBox> {
        if glyph >= self.num_glyphs {
            return None;
        }
        let extents = self.font.glyph_metrics().extents(GlyphId::new(glyph))?;
        if !(extents.width > 0.0 || extents.height > 0.0) {
            return None;
        }
        let upem = self.units_per_em;
        let left = f64::from(extents.x_bearing) / upem;
        let right = f64::from(extents.x_bearing + extents.width) / upem;
        let top = f64::from(extents.y_bearing) / upem;
        let bottom = f64::from(extents.y_bearing - extents.height) / upem;
        Some(InkBox {
            left,
            right,
            top,
            bottom,
        })
    }

    pub(crate) fn outline_arc(&self, glyph: u32) -> Option<Arc<[PathCmd]>> {
        if glyph >= self.num_glyphs {
            return None;
        }
        {
            let cache = self.outlines.read().ok()?;
            if let Some(found) = cache.get(&glyph) {
                return Some(found.clone());
            }
        }
        let mut cmds = Vec::new();
        if !draw_outline(&self.font, glyph, self.units_per_em, &mut cmds) {
            return None;
        }
        let arc: Arc<[PathCmd]> = Arc::from(cmds);
        if let Ok(mut cache) = self.outlines.write() {
            cache.insert(glyph, arc.clone());
            if cache.len() > 1024 {
                // Deterministic eviction: drop the highest glyph id (cache is a BTreeMap).
                if let Some(last) = cache.keys().next_back().copied()
                    && last != glyph
                {
                    cache.remove(&last);
                }
            }
        }
        Some(arc)
    }

    pub(crate) fn shape_text(&self, text: &str, style: &TextStyle) -> Vec<ShapedGlyph> {
        shape(&self.font, self.units_per_em, text, style)
    }

    pub(crate) fn math(&self) -> Option<Math<'_>> {
        self.font.tables().math().ok()
    }

    pub(crate) fn has_math_table(&self) -> bool {
        self.font.tables().math().is_ok()
    }

    pub(crate) fn code_point_count(&self) -> usize {
        self.font.charmap().unicodes().count()
    }

    fn map_unicode(&self, cp: u32) -> Option<u32> {
        self.font
            .charmap()
            .map_unicode(cp)
            .map(|id| id.to_u32())
            .filter(|id| *id < self.num_glyphs)
    }

    fn math_italic_em(&self, glyph: u32) -> Option<f64> {
        let math = self.math()?;
        let info = math.math_glyph_info().ok()?;
        let italics = info.math_italics_correction_info()?.ok()?;
        let value = italics.correction(GlyphId::new(glyph))?;
        Some(f64::from(value) / self.units_per_em)
    }

    fn math_top_accent_em(&self, glyph: u32) -> Option<f64> {
        let math = self.math()?;
        let info = math.math_glyph_info().ok()?;
        let attachment = info.math_top_accent_attachment()?.ok()?;
        let value = attachment.attachment(GlyphId::new(glyph))?;
        Some(f64::from(value) / self.units_per_em)
    }

    fn resolved(&self, glyph: u32) -> ResolvedGlyph {
        let advance = self.advance_em(glyph);
        let ink = self.ink_em(glyph);
        let italic = self.math_italic_em(glyph).unwrap_or(0.0);
        let top_accent = self.math_top_accent_em(glyph);
        ResolvedGlyph {
            glyph,
            advance,
            ink,
            italic,
            top_accent,
        }
    }

    fn choose_stretch(
        &self,
        ch: char,
        target_em: f64,
        style: MathStyle,
        axis: StretchAxis,
    ) -> GlyphChoice {
        let Some(base_glyph) = styled_code_point(ch, style).and_then(|cp| self.map_unicode(cp))
        else {
            return GlyphChoice::Glyph(ResolvedGlyph::missing());
        };
        let base = self.resolved(base_glyph);
        let measure = |glyph: &ResolvedGlyph| -> f64 {
            match (axis, glyph.ink) {
                (StretchAxis::Vertical, Some(ink)) => ink.height(),
                (StretchAxis::Horizontal, Some(ink)) => ink.width(),
                (StretchAxis::Vertical, None) => 0.0,
                (StretchAxis::Horizontal, None) => glyph.advance,
            }
        };
        if measure(&base) >= target_em {
            return GlyphChoice::Glyph(base);
        }
        let Some(construction) = self
            .math()
            .and_then(|math| math.math_variants().ok())
            .and_then(|variants| variants.glyph_construction(GlyphId::new(base_glyph), axis))
        else {
            return GlyphChoice::Glyph(base);
        };
        for record in construction.math_glyph_variant_records() {
            let variant_glyph = record.variant_glyph().to_u32();
            if variant_glyph >= self.num_glyphs {
                continue;
            }
            let candidate = self.resolved(variant_glyph);
            if measure(&candidate) >= target_em {
                return GlyphChoice::Glyph(candidate);
            }
        }
        if let Some(Ok(assembly)) = construction.glyph_assembly() {
            let records = assembly.part_records();
            if !records.is_empty() {
                let upem = self.units_per_em;
                let parts = records
                    .iter()
                    .map(|record| AssemblyPart {
                        glyph: record.glyph_id().to_u32(),
                        start_connector: f64::from(record.start_connector_length().to_u16()) / upem,
                        end_connector: f64::from(record.end_connector_length().to_u16()) / upem,
                        full_advance: f64::from(record.full_advance().to_u16()) / upem,
                        extender: record.part_flags().bits() & 1 != 0,
                    })
                    .collect();
                return GlyphChoice::Assembly(parts);
            }
        }
        GlyphChoice::Glyph(base)
    }
}

/// A registered OpenType math font (must contain `MATH` and `cmap` tables).
#[derive(Clone)]
pub struct MathFont {
    pub(crate) face: Face,
    pub(crate) cmap: Arc<BTreeMap<u32, u32>>,
    pub(crate) constants: [f64; MathConstant::COUNT],
}

impl std::fmt::Debug for MathFont {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MathFont")
            .field("name", &self.face.name)
            .field("glyphs", &self.face.num_glyphs)
            .field("code_points", &self.cmap.len())
            .finish()
    }
}

impl MathFont {
    /// Parses and validates a math font. The `MATH` table and a Unicode `cmap` are required.
    pub fn new(name: &str, data: FontData) -> Result<Self, MathwrightError> {
        let face = Face::new(name, data)?;
        let math = face
            .math()
            .ok_or_else(|| MathwrightError::font(format!("{name}: missing MATH table")))?;
        let constants_table = math.math_constants().map_err(|error| {
            MathwrightError::font(format!("{name}: invalid MATH constants: {error}"))
        })?;
        let mut constants = [0.0f64; MathConstant::COUNT];
        for (index, constant) in read_fonts::tables::math::MathConstant::ALL
            .iter()
            .enumerate()
        {
            if index < constants.len() {
                let raw = f64::from(constants_table.constant(*constant));
                let is_percent = matches!(
                    constant,
                    read_fonts::tables::math::MathConstant::ScriptPercentScaleDown
                        | read_fonts::tables::math::MathConstant::ScriptScriptPercentScaleDown
                        | read_fonts::tables::math::MathConstant::RadicalDegreeBottomRaisePercent
                );
                constants[index] = if is_percent {
                    raw
                } else {
                    raw / face.units_per_em
                };
            }
        }
        let mut cmap = BTreeMap::new();
        for (codepoint, glyph) in face.font.charmap().unicodes() {
            if glyph.to_u32() < face.num_glyphs {
                cmap.insert(codepoint, glyph.to_u32());
            }
        }
        if cmap.is_empty() {
            return Err(MathwrightError::font(format!(
                "{name}: missing Unicode cmap"
            )));
        }
        Ok(Self {
            face,
            cmap: Arc::new(cmap),
            constants,
        })
    }

    /// Font name given at registration.
    pub fn name(&self) -> &str {
        &self.face.name
    }

    /// Number of Unicode code points mapped by the font.
    pub fn charmap_len(&self) -> usize {
        self.cmap.len()
    }

    /// Units per em of the font.
    pub fn units_per_em(&self) -> f64 {
        self.face.units_per_em
    }

    /// Number of glyphs in the font.
    pub fn glyph_count(&self) -> u32 {
        self.face.num_glyphs
    }

    /// Returns one `MATH` constant in `em` or percent units.
    pub fn math_constant(&self, constant: MathConstant) -> f64 {
        self.constants
            .get(constant as usize)
            .copied()
            .unwrap_or(0.0)
    }

    /// Returns the number of `MATH` glyph size variants.
    pub fn variant_count(&self) -> u64 {
        self.variant_counts().0
    }

    /// Returns the number of `MATH` glyph assemblies.
    pub fn assembly_count(&self) -> u64 {
        self.variant_counts().1
    }

    fn variant_counts(&self) -> (u64, u64) {
        let Some(math) = self.face.math() else {
            return (0, 0);
        };
        let Ok(variants) = math.math_variants() else {
            return (0, 0);
        };
        let mut variant_count = 0u64;
        let mut assembly_count = 0u64;
        for construction in variants
            .vert_glyph_constructions()
            .iter()
            .chain(variants.horiz_glyph_constructions().iter())
            .flatten()
        {
            variant_count += construction.math_glyph_variant_records().len() as u64;
            if matches!(construction.glyph_assembly(), Some(Ok(_))) {
                assembly_count += 1;
            }
        }
        (variant_count, assembly_count)
    }

    /// Whether the font maps a code point to a glyph.
    pub fn has_code_point(&self, cp: u32) -> bool {
        self.cmap.contains_key(&cp)
    }

    /// Resolves a Unicode code point directly (bypassing style mapping).
    pub fn glyph_for_code_point(&self, cp: u32) -> Option<ResolvedGlyph> {
        let glyph = *self.cmap.get(&cp)?;
        Some(self.face.resolved(glyph))
    }

    /// Returns the glyph outline in `em`, cached inside the font.
    pub fn outline_arc(&self, glyph: u32) -> Option<Arc<[PathCmd]>> {
        self.face.outline_arc(glyph)
    }

    pub(crate) fn face(&self) -> &Face {
        &self.face
    }
}

impl MathFontProvider for MathFont {
    fn glyph(&self, ch: char, style: MathStyle) -> Option<ResolvedGlyph> {
        let cp = styled_code_point(ch, style)?;
        let glyph = *self.cmap.get(&cp)?;
        Some(self.face.resolved(glyph))
    }

    fn glyph_by_id(&self, glyph: u32) -> Option<ResolvedGlyph> {
        if glyph >= self.face.num_glyphs {
            return None;
        }
        Some(self.face.resolved(glyph))
    }

    fn delimiter(&self, ch: char, target_height_em: f64, style: MathStyle) -> GlyphChoice {
        self.face
            .choose_stretch(ch, target_height_em, style, StretchAxis::Vertical)
    }

    fn horizontal(&self, ch: char, target_width_em: f64, style: MathStyle) -> GlyphChoice {
        self.face
            .choose_stretch(ch, target_width_em, style, StretchAxis::Horizontal)
    }

    fn constant(&self, constant: MathConstant) -> f64 {
        self.constants
            .get(constant as usize)
            .copied()
            .unwrap_or(0.0)
    }

    fn italics_correction(&self, glyph: u32) -> f64 {
        self.face.math_italic_em(glyph).unwrap_or(0.0)
    }

    fn top_accent_attachment(&self, glyph: u32) -> f64 {
        if let Some(value) = self.face.math_top_accent_em(glyph) {
            return value;
        }
        self.face.advance_em(glyph) / 2.0
    }

    fn script_scale(&self, level: u8) -> f64 {
        match level {
            0 => 1.0,
            1 => {
                let value = self.constant(MathConstant::ScriptPercentScaleDown) / 100.0;
                if value > 0.0 { value } else { 0.8 }
            }
            _ => {
                let value = self.constant(MathConstant::ScriptScriptPercentScaleDown) / 100.0;
                if value > 0.0 { value } else { 0.6 }
            }
        }
    }

    fn shape_text(&self, text: &str, style: &TextStyle) -> Vec<ShapedGlyph> {
        self.face.shape_text(text, style)
    }

    fn outline(&self, glyph: u32) -> Option<Arc<[PathCmd]>> {
        self.face.outline_arc(glyph)
    }

    fn num_glyphs(&self) -> u32 {
        self.face.num_glyphs
    }

    fn min_connector_overlap(&self) -> f64 {
        self.face
            .math()
            .and_then(|math| math.math_variants().ok())
            .map(|variants| {
                f64::from(variants.min_connector_overlap().to_u16()) / self.face.units_per_em
            })
            .unwrap_or(0.0)
    }
}
