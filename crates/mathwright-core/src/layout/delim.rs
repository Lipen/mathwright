//! Stretchy delimiter layout: variant selection, glyph assemblies and fallback scaling.

use mathwright_font::{
    AssemblyPart, GlyphChoice, GlyphRef, MathConstant, MathFontProvider, MathStyle,
    MathwrightError, ResolvedGlyph,
};
use mathwright_model::BindingOrigin;
use mathwright_scene::{FontId, GlyphItem, SceneItem};

use super::{BuildCtx, ItemBinding, Layout, set_box_text, shifted};
use crate::ir::{DelimMiddle, DelimSize, DelimSpec, Expr};
use mathwright_font::LimitKind;

#[derive(Clone)]
struct AssemblyMetrics {
    glyphs: Vec<ResolvedGlyph>,
    baselines: Vec<f64>,
    bottom: f64,
    height: f64,
}

impl Layout<'_> {
    pub(crate) fn build_delimited(
        &mut self,
        left: &DelimSpec,
        body: &Expr,
        right: &DelimSpec,
        middle: &[DelimMiddle],
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        if middle.is_empty() {
            return self.wrap_delimiters_specs(&content, left, right, ctx);
        }
        let mut segments = Vec::with_capacity(middle.len() + 1);
        segments.push(content);
        for part in middle {
            segments.push(self.build(&part.body, ctx)?);
        }
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        for segment in &segments {
            ascent = ascent.max(segment.ascent);
            descent = descent.max(segment.descent);
        }
        let metrics = super::Box::plain(0.0, ascent, descent, Vec::new());
        let size = ctx.scale;
        let natural = (ascent + descent + 0.16 * size).max(size * 1.08);
        let target = |spec: &DelimSpec| -> Option<f64> {
            match spec.size {
                DelimSize::Auto => None,
                DelimSize::Fixed(scale) => Some(scale * size),
                DelimSize::Relative(factor) => Some(natural * factor),
            }
        };
        let mut boxes = Vec::with_capacity(segments.len() * 2 + 1);
        if let Some(glyph) = left.glyph {
            boxes.push(self.delimiter_box(Some(glyph), &metrics, ctx, target(left), None)?);
        }
        let mut segment_iter = segments.into_iter();
        if let Some(first) = segment_iter.next() {
            boxes.push(first);
        }
        for (part, segment) in middle.iter().zip(segment_iter) {
            if let Some(glyph) = part.delim.glyph {
                boxes.push(self.delimiter_box(
                    Some(glyph),
                    &metrics,
                    ctx,
                    target(&part.delim),
                    None,
                )?);
            }
            boxes.push(segment);
        }
        if let Some(glyph) = right.glyph {
            boxes.push(self.delimiter_box(Some(glyph), &metrics, ctx, target(right), None)?);
        }
        Ok(super::row_box(&boxes, 0.05 * size))
    }

    pub(crate) fn build_fixed_delim(
        &mut self,
        glyph: char,
        scale: f64,
        horizontal: bool,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        if horizontal {
            let target = scale * size;
            if let Some(boxed) = self.horizontal_glyph_box(glyph, target, ctx) {
                return Ok(boxed);
            }
            return Err(MathwrightError::MissingGlyph {
                font: self.math_font,
                what: GlyphRef::Char(glyph),
                context: "horizontal stretch glyph".to_string(),
            });
        }
        let target = Some(scale * size);
        let axis = self.constant(MathConstant::AxisHeight, size, 0.25);
        self.delimiter_box(Some(glyph), &super::Box::empty(), ctx, target, Some(axis))
    }

    pub(crate) fn wrap_delimiters(
        &mut self,
        content: &super::Box,
        left: Option<char>,
        right: Option<char>,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let left = DelimSpec::auto(left);
        let right = DelimSpec::auto(right);
        self.wrap_delimiters_specs(content, &left, &right, ctx)
    }

    fn wrap_delimiters_specs(
        &mut self,
        content: &super::Box,
        left: &DelimSpec,
        right: &DelimSpec,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        let mut boxes = Vec::new();
        let natural = (content.ascent + content.descent + 0.16 * size).max(size * 1.08);
        let target = |spec: &DelimSpec| -> Option<f64> {
            match spec.size {
                DelimSize::Auto => None,
                DelimSize::Fixed(scale) => Some(scale * size),
                DelimSize::Relative(factor) => Some(natural * factor),
            }
        };
        if let Some(glyph) = left.glyph {
            boxes.push(self.delimiter_box(Some(glyph), content, ctx, target(left), None)?);
        }
        boxes.push(content.clone());
        if let Some(glyph) = right.glyph {
            boxes.push(self.delimiter_box(Some(glyph), content, ctx, target(right), None)?);
        }
        Ok(super::row_box(&boxes, 0.05 * size))
    }

    pub(crate) fn delimiter_box(
        &mut self,
        delimiter: Option<char>,
        content: &super::Box,
        ctx: &BuildCtx,
        target_height: Option<f64>,
        center_override: Option<f64>,
    ) -> Result<super::Box, MathwrightError> {
        let Some(delimiter) = delimiter else {
            return Ok(super::Box::empty());
        };
        let size = ctx.scale;
        let delimiter_text = delimiter.to_string();
        let base_glyph = self
            .provider
            .glyph(delimiter, MathStyle::Roman)
            .ok_or_else(|| MathwrightError::MissingGlyph {
                font: self.math_font,
                what: GlyphRef::Char(delimiter),
                context: "delimiter".to_string(),
            })?;
        let total = content.ascent + content.descent;
        let pad = 0.08 * size;
        let height = target_height.unwrap_or_else(|| (total + 2.0 * pad).max(size * 1.08));
        let center_y = center_override.unwrap_or((content.ascent - content.descent) / 2.0);
        let target_font = height / size;
        match self
            .provider
            .delimiter(delimiter, target_font, MathStyle::Roman)
        {
            GlyphChoice::Assembly(parts) => {
                let mut boxed =
                    self.delimiter_assembly_box(&parts, target_font, content, ctx, center_y)?;
                set_box_text(&mut boxed, &delimiter_text);
                Ok(boxed)
            }
            GlyphChoice::Glyph(glyph) if glyph.glyph != 0 => {
                let measured = glyph.ink.map(|ink| ink.height()).unwrap_or(0.0);
                if measured + 1e-9 < target_font && base_glyph.glyph != 0 {
                    if measured > 0.0 {
                        let factor = target_font / measured;
                        if factor.is_finite() && factor > 0.0 && ctx.scale * factor <= 8.0 {
                            self.warn(format!(
                                "no stretchy variant for delimiter '{delimiter}', scaling base glyph"
                            ));
                            let mut scaled = *ctx;
                            scaled.scale = ctx.scale * factor;
                            let mut boxed = self.glyph_box(
                                &base_glyph,
                                self.math_font,
                                &scaled,
                                Some(&delimiter_text),
                            );
                            for binding in boxed.item_bindings.iter_mut().flatten() {
                                binding.origin = BindingOrigin::Fallback;
                            }
                            let baseline = center_y - (boxed.ascent - boxed.descent) / 2.0;
                            boxed = shifted_box(&boxed, 0.0, baseline);
                            boxed.ascent = content.ascent.max((baseline + boxed.ascent).max(0.0));
                            boxed.descent =
                                content.descent.max((-(baseline - boxed.descent)).max(0.0));
                            return Ok(boxed);
                        }
                    }
                    self.warn(format!(
                        "no stretchy variant for delimiter '{delimiter}', using base glyph"
                    ));
                }
                let mut boxed = delimiter_glyph_box(&glyph, content, ctx, center_y, self.math_font);
                set_box_text(&mut boxed, &delimiter_text);
                Ok(boxed)
            }
            _ => {
                let mut boxed =
                    delimiter_glyph_box(&base_glyph, content, ctx, center_y, self.math_font);
                set_box_text(&mut boxed, &delimiter_text);
                Ok(boxed)
            }
        }
    }

    fn delimiter_assembly_box(
        &mut self,
        parts: &[AssemblyPart],
        target_font: f64,
        content: &super::Box,
        ctx: &BuildCtx,
        center_y: f64,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        let min_overlap = self.provider.min_connector_overlap().max(0.0);
        let base_parts: Vec<AssemblyPart> = parts.to_vec();
        let mut sequence = base_parts.clone();
        let mut metrics = self.assembly_metrics(&sequence, None, min_overlap)?;
        if metrics.height < target_font && base_parts.iter().any(|part| part.extender) {
            let mut copies = 1usize;
            while metrics.height < target_font && copies < 256 {
                copies += 1;
                if copies as u64 > self.limits.max_assembly_extenders {
                    return Err(MathwrightError::ResourceLimit {
                        kind: LimitKind::AssemblyExtenders,
                        limit: self.limits.max_assembly_extenders,
                        actual: copies as u64,
                    });
                }
                sequence = repeat_extenders(&base_parts, copies);
                metrics = self.assembly_metrics(&sequence, None, min_overlap)?;
            }
        }
        if metrics.height > target_font
            && let Some(overlaps) =
                compressed_overlaps(&sequence, min_overlap, metrics.height - target_font)
        {
            metrics = self.assembly_metrics(&sequence, Some(&overlaps), min_overlap)?;
        }
        if metrics.height <= 0.0 || sequence.is_empty() {
            return Ok(super::Box::empty());
        }
        let height = metrics.height * size;
        let bottom_y = center_y - height / 2.0;
        let font_em = |part: &ResolvedGlyph| -> (f64, f64) {
            match part.ink {
                Some(ink) => (ink.top.max(0.0), (-ink.bottom).max(0.0)),
                None => (0.0, 0.0),
            }
        };
        let mut width_font = 0.0_f64;
        for glyph in &metrics.glyphs {
            let (ascent, descent) = font_em(glyph);
            let _ = (ascent, descent);
            let layout_width = glyph
                .ink
                .map(|ink| {
                    let left_shift = (-ink.left).max(0.0);
                    (glyph.advance + left_shift).max(ink.right + left_shift)
                })
                .unwrap_or(glyph.advance);
            width_font = width_font.max(layout_width);
        }
        let mut items = Vec::with_capacity(sequence.len());
        let mut script_reach = 0.0_f64;
        for (index, glyph) in metrics.glyphs.iter().enumerate() {
            let ink = glyph.ink;
            let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
            let layout_width = ink
                .map(|value| (glyph.advance + left_shift).max(value.right + left_shift))
                .unwrap_or(glyph.advance);
            let ink_right = ink
                .map(|value| (value.right + left_shift) * size)
                .unwrap_or(left_shift * size);
            let x = (width_font - layout_width) / 2.0;
            script_reach = script_reach.max(x * size + ink_right);
            let baseline_font =
                metrics.baselines.get(index).copied().unwrap_or(0.0) - metrics.bottom;
            let y = bottom_y + baseline_font * size;
            items.push(SceneItem::Glyph(GlyphItem {
                font: self.math_font,
                glyph: glyph.glyph,
                x: (x + left_shift) * size,
                y,
                size,
                color: ctx.color,
            }));
        }
        let width = width_font * size;
        let top_edge = center_y + height / 2.0;
        let bottom_edge = center_y - height / 2.0;
        let ascent = content.ascent.max(top_edge.max(0.0));
        let descent = content.descent.max((-bottom_edge).max(0.0));
        Ok(super::Box {
            width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: None,
            ink_right: None,
            script_reach: Some(script_reach),
            italic_correction: Some(0.0),
            items: items.clone(),
            text_runs: Vec::new(),
            item_bindings: vec![
                ctx.block_id.map(|block_id| ItemBinding {
                    block_id,
                    origin: BindingOrigin::Generated,
                });
                items.len()
            ],
            placements: Vec::new(),
        })
    }

    fn assembly_metrics(
        &self,
        parts: &[AssemblyPart],
        overlaps: Option<&[f64]>,
        min_overlap: f64,
    ) -> Result<AssemblyMetrics, MathwrightError> {
        let mut glyphs = Vec::with_capacity(parts.len());
        for part in parts {
            let glyph = self.provider.glyph_by_id(part.glyph).ok_or_else(|| {
                MathwrightError::MissingGlyph {
                    font: self.math_font,
                    what: GlyphRef::Glyph(part.glyph),
                    context: "glyph assembly part".to_string(),
                }
            })?;
            glyphs.push(glyph);
        }
        let mut baselines = Vec::with_capacity(parts.len());
        let mut baseline = 0.0;
        let mut bottom = f64::INFINITY;
        let mut top = f64::NEG_INFINITY;
        for index in 0..parts.len() {
            let part = &parts[index];
            if index > 0 {
                let previous = &parts[index - 1];
                let overlap = overlaps
                    .and_then(|values| values.get(index).copied())
                    .unwrap_or_else(|| {
                        min_overlap
                            .min(previous.end_connector)
                            .min(part.start_connector)
                    });
                baseline += previous.full_advance - overlap;
            }
            baselines.push(baseline);
            let glyph = &glyphs[index];
            let (ascent, descent) = match glyph.ink {
                Some(ink) => (ink.top.max(0.0), (-ink.bottom).max(0.0)),
                None => (0.0, 0.0),
            };
            bottom = bottom.min(baseline - descent);
            top = top.max(baseline + ascent);
        }
        if !bottom.is_finite() || !top.is_finite() {
            return Ok(AssemblyMetrics {
                glyphs,
                baselines: Vec::new(),
                bottom: 0.0,
                height: 0.0,
            });
        }
        Ok(AssemblyMetrics {
            glyphs,
            baselines,
            bottom,
            height: top - bottom,
        })
    }

    pub(crate) fn horizontal_glyph_box(
        &mut self,
        character: char,
        target_width: f64,
        ctx: &BuildCtx,
    ) -> Option<super::Box> {
        let size = ctx.scale;
        let target_font = (target_width / size).max(0.0);
        let found = self
            .provider
            .horizontal(character, target_font, MathStyle::Roman);
        let mut boxed = match found {
            GlyphChoice::Assembly(assembly) => {
                let boxed = self.horizontal_assembly_box(&assembly, target_font, ctx)?;
                if boxed.width > 0.0 || !boxed.items.is_empty() {
                    boxed
                } else {
                    return None;
                }
            }
            GlyphChoice::Glyph(glyph) if glyph.glyph != 0 => {
                horizontal_outline_box(&glyph, ctx, self.math_font)
            }
            _ => return None,
        };
        set_box_text(&mut boxed, &character.to_string());
        Some(boxed)
    }

    fn horizontal_assembly_box(
        &mut self,
        parts: &[AssemblyPart],
        target_width: f64,
        ctx: &BuildCtx,
    ) -> Option<super::Box> {
        let size = ctx.scale;
        let min_overlap = self.provider.min_connector_overlap().max(0.0);
        let base_sequence: Vec<AssemblyPart> = parts.to_vec();
        let mut sequence = base_sequence.clone();
        let (mut positions, mut width_font) = self.horizontal_measure(&sequence, None, min_overlap);
        if width_font < target_width && base_sequence.iter().any(|part| part.extender) {
            let mut copies = 1usize;
            while width_font < target_width && copies < 256 {
                copies += 1;
                if copies as u64 > self.limits.max_assembly_extenders {
                    self.warn("horizontal assembly extender limit reached");
                    break;
                }
                sequence = repeat_extenders(&base_sequence, copies);
                let measured = self.horizontal_measure(&sequence, None, min_overlap);
                positions = measured.0;
                width_font = measured.1;
            }
        }
        if width_font > target_width
            && sequence.len() > 1
            && let Some(overlaps) =
                compressed_overlaps(&sequence, min_overlap, width_font - target_width)
        {
            let measured = self.horizontal_measure(&sequence, Some(&overlaps), min_overlap);
            positions = measured.0;
            width_font = measured.1;
        }
        if sequence.is_empty() {
            return None;
        }
        let mut items = Vec::with_capacity(sequence.len());
        let mut ink_top = f64::INFINITY;
        let mut ink_bottom = f64::NEG_INFINITY;
        let mut ink_left = f64::INFINITY;
        let mut ink_right = f64::NEG_INFINITY;
        let mut width = width_font * size;
        for (index, part) in sequence.iter().enumerate() {
            let glyph = self.provider.glyph_by_id(part.glyph)?;
            let ink = glyph.ink;
            let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
            let layout_width = ink
                .map(|value| (glyph.advance + left_shift).max(value.right + left_shift))
                .unwrap_or(glyph.advance);
            let x_font = positions.get(index).copied().unwrap_or(0.0);
            let x = x_font * size;
            width = width.max(x + layout_width * size);
            if let Some(ink) = ink {
                ink_top = ink_top.min(ink.top * size);
                ink_bottom = ink_bottom.max(ink.bottom * size);
                ink_left = ink_left.min(x + (ink.left + left_shift) * size);
                ink_right = ink_right.max(x + (ink.right + left_shift) * size);
            }
            items.push(SceneItem::Glyph(GlyphItem {
                font: self.math_font,
                glyph: glyph.glyph,
                x: x + left_shift * size,
                y: 0.0,
                size,
                color: ctx.color,
            }));
        }
        let has_ink = ink_top.is_finite() && ink_bottom.is_finite();
        Some(super::Box {
            width,
            advance: Some(width),
            ascent: if has_ink { 0.0_f64.max(ink_top) } else { 0.0 },
            descent: if has_ink {
                0.0_f64.max(-ink_bottom)
            } else {
                0.0
            },
            ink_top: if has_ink { Some(ink_top) } else { None },
            ink_bottom: if has_ink { Some(ink_bottom) } else { None },
            ink_left: if has_ink { Some(ink_left) } else { None },
            ink_right: if has_ink { Some(ink_right) } else { None },
            script_reach: None,
            italic_correction: Some(0.0),
            items: items.clone(),
            text_runs: Vec::new(),
            item_bindings: vec![
                ctx.block_id.map(|block_id| ItemBinding {
                    block_id,
                    origin: BindingOrigin::Generated,
                });
                items.len()
            ],
            placements: Vec::new(),
        })
    }

    fn horizontal_measure(
        &self,
        parts: &[AssemblyPart],
        overlaps: Option<&[f64]>,
        min_overlap: f64,
    ) -> (Vec<f64>, f64) {
        let mut positions = Vec::with_capacity(parts.len());
        let mut x = 0.0;
        let mut width = 0.0_f64;
        for (index, part) in parts.iter().enumerate() {
            if index > 0 {
                let previous = &parts[index - 1];
                let overlap = overlaps
                    .and_then(|values| values.get(index).copied())
                    .unwrap_or_else(|| {
                        min_overlap
                            .min(previous.end_connector)
                            .min(part.start_connector)
                    });
                x += previous.full_advance - overlap;
            }
            positions.push(x);
            let advance = self
                .provider
                .glyph_by_id(part.glyph)
                .map(|glyph| {
                    let ink = glyph.ink;
                    let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
                    ink.map(|value| (glyph.advance + left_shift).max(value.right + left_shift))
                        .unwrap_or(glyph.advance)
                })
                .unwrap_or(part.full_advance);
            width = width.max(x + advance);
        }
        (positions, width)
    }
}

fn shifted_box(boxed: &super::Box, dx: f64, dy: f64) -> super::Box {
    let mut copy = boxed.clone();
    copy.items = shifted(boxed, dx, dy);
    copy.placements = boxed
        .placements
        .iter()
        .map(|placement| super::BlockPlacement {
            x: placement.x + dx,
            baseline: placement.baseline + dy,
            ..*placement
        })
        .collect();
    copy
}

fn delimiter_glyph_box(
    glyph: &ResolvedGlyph,
    content: &super::Box,
    ctx: &BuildCtx,
    center_y: f64,
    font: FontId,
) -> super::Box {
    let size = ctx.scale;
    let ink = glyph.ink;
    let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
    let width = ink
        .map(|value| (glyph.advance + left_shift).max(value.right + left_shift))
        .unwrap_or(glyph.advance)
        * size;
    let ascent_font = ink.map(|value| value.top.max(0.0)).unwrap_or(0.0);
    let descent_font = ink.map(|value| (-value.bottom).max(0.0)).unwrap_or(0.0);
    let baseline = center_y - (ascent_font - descent_font) / 2.0 * size;
    let top = baseline + ascent_font * size;
    let bottom = baseline - descent_font * size;
    let ink_left = ink.map(|value| (value.left + left_shift) * size);
    let ink_right = ink.map(|value| (value.right + left_shift) * size);
    let item = SceneItem::Glyph(GlyphItem {
        font,
        glyph: glyph.glyph,
        x: left_shift * size,
        y: baseline,
        size,
        color: ctx.color,
    });
    super::Box {
        width,
        advance: Some(glyph.advance * size),
        ascent: content.ascent.max(top.max(0.0)),
        descent: content.descent.max((-bottom).max(0.0)),
        ink_top: ink.map(|value| baseline + value.top * size),
        ink_bottom: ink.map(|value| baseline + value.bottom * size),
        ink_left,
        ink_right,
        script_reach: ink_right,
        italic_correction: Some(glyph.italic * size),
        items: vec![item],
        text_runs: Vec::new(),
        item_bindings: vec![ctx.block_id.map(|block_id| ItemBinding {
            block_id,
            origin: BindingOrigin::Generated,
        })],
        placements: Vec::new(),
    }
}

fn horizontal_outline_box(glyph: &ResolvedGlyph, ctx: &BuildCtx, font: FontId) -> super::Box {
    let size = ctx.scale;
    let ink = glyph.ink;
    let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
    let width = ink
        .map(|value| (glyph.advance + left_shift).max(value.right + left_shift))
        .unwrap_or(glyph.advance)
        * size;
    let ink_top = ink.map(|value| value.top * size);
    let ink_bottom = ink.map(|value| value.bottom * size);
    let ink_left = ink.map(|value| (value.left + left_shift) * size);
    let ink_right = ink.map(|value| (value.right + left_shift) * size);
    let ascent = ink_top.map(|value| 0.0_f64.max(value)).unwrap_or(0.0);
    let descent = ink_bottom.map(|value| 0.0_f64.max(-value)).unwrap_or(0.0);
    let item = SceneItem::Glyph(GlyphItem {
        font,
        glyph: glyph.glyph,
        x: left_shift * size,
        y: 0.0,
        size,
        color: ctx.color,
    });
    super::Box {
        width,
        advance: Some(glyph.advance * size),
        ascent,
        descent,
        ink_top,
        ink_bottom,
        ink_left,
        ink_right,
        script_reach: None,
        italic_correction: Some(glyph.italic * size),
        items: vec![item],
        text_runs: Vec::new(),
        item_bindings: vec![ctx.block_id.map(|block_id| ItemBinding {
            block_id,
            origin: BindingOrigin::Generated,
        })],
        placements: Vec::new(),
    }
}

fn repeat_extenders(parts: &[AssemblyPart], copies: usize) -> Vec<AssemblyPart> {
    let mut out = Vec::new();
    for part in parts {
        if part.extender {
            for _ in 0..copies {
                out.push(part.clone());
            }
        } else {
            out.push(part.clone());
        }
    }
    out
}

fn compressed_overlaps(parts: &[AssemblyPart], min_overlap: f64, excess: f64) -> Option<Vec<f64>> {
    if excess <= 1e-6 || parts.len() < 2 {
        return None;
    }
    let mut overlaps: Vec<f64> = parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            if index == 0 {
                0.0
            } else {
                min_overlap
                    .min(parts[index - 1].end_connector)
                    .min(part.start_connector)
            }
        })
        .collect();
    let mut capacities: Vec<f64> = parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            if index == 0 {
                0.0
            } else {
                let previous = &parts[index - 1];
                (previous.end_connector.min(part.start_connector) - overlaps[index]).max(0.0)
            }
        })
        .collect();
    let mut remaining = excess.min(capacities.iter().sum::<f64>());
    while remaining > 1e-6 {
        let active: Vec<usize> = capacities
            .iter()
            .enumerate()
            .filter(|(_, capacity)| **capacity > 1e-6)
            .map(|(index, _)| index)
            .collect();
        if active.is_empty() {
            break;
        }
        let share = remaining / active.len() as f64;
        for index in active {
            let add = share.min(capacities[index]);
            overlaps[index] += add;
            capacities[index] -= add;
            remaining -= add;
        }
    }
    Some(overlaps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(glyph: u32, start: f64, end: f64, advance: f64, extender: bool) -> AssemblyPart {
        AssemblyPart {
            glyph,
            start_connector: start,
            end_connector: end,
            full_advance: advance,
            extender,
        }
    }

    #[test]
    fn repeat_extenders_only_duplicates_extender_parts() {
        let parts = vec![
            part(1, 0.0, 0.1, 0.5, false),
            part(2, 0.1, 0.1, 0.4, true),
            part(3, 0.1, 0.0, 0.5, false),
        ];
        let repeated = repeat_extenders(&parts, 3);
        assert_eq!(repeated.len(), 5);
        assert_eq!(repeated[0].glyph, 1);
        assert_eq!(repeated[1].glyph, 2);
        assert_eq!(repeated[2].glyph, 2);
        assert_eq!(repeated[3].glyph, 2);
        assert_eq!(repeated[4].glyph, 3);
    }

    #[test]
    fn default_overlap_is_bounded_by_min_connectors() {
        // MathML Core section 5.3: the default overlap is the smallest of the minimum connector overlap and the two adjacent connector lengths.
        let parts = vec![
            part(1, 0.0, 0.2, 1.0, false),
            part(2, 0.15, 0.3, 1.0, false),
            part(3, 0.02, 0.0, 1.0, false),
        ];
        let overlaps = compressed_overlaps(&parts, 0.2, 0.0);
        assert!(overlaps.is_none());
        // Assembly height with default overlaps: 3.0 - (0.15 + 0.02) = 2.83.
        let min_overlap: f64 = 0.2;
        let mut baselines: Vec<f64> = vec![0.0];
        let mut baseline: f64 = 0.0;
        for index in 1..parts.len() {
            let overlap = min_overlap
                .min(parts[index - 1].end_connector)
                .min(parts[index].start_connector);
            assert!(overlap <= min_overlap);
            assert!(overlap <= parts[index - 1].end_connector);
            assert!(overlap <= parts[index].start_connector);
            baseline += parts[index - 1].full_advance - overlap;
            baselines.push(baseline);
        }
        assert!((baselines[1] - 0.85).abs() < 1e-12);
        assert!((baselines[2] - 1.83).abs() < 1e-12);
    }

    #[test]
    fn compressed_overlaps_absorbs_excess_up_to_connector_capacity() {
        let parts = vec![
            part(1, 0.0, 0.3, 1.0, false),
            part(2, 0.3, 0.3, 1.0, true),
            part(3, 0.3, 0.0, 1.0, false),
        ];
        let min_overlap: f64 = 0.2;
        let default_height = |overlaps: Option<&[f64]>| -> f64 {
            let mut baseline: f64 = 0.0;
            let mut top: f64 = 0.0;
            for index in 0..parts.len() {
                if index > 0 {
                    let overlap = overlaps
                        .and_then(|values| values.get(index).copied())
                        .unwrap_or_else(|| {
                            min_overlap
                                .min(parts[index - 1].end_connector)
                                .min(parts[index].start_connector)
                        });
                    baseline += parts[index - 1].full_advance - overlap;
                }
                top = top.max(baseline + 1.0);
            }
            top
        };
        let full_height = default_height(None);
        let excess = 0.1;
        let overlaps = compressed_overlaps(&parts, min_overlap, excess).expect("overlaps");
        assert_eq!(overlaps.len(), parts.len());
        assert_eq!(overlaps[0], 0.0);
        for overlap in overlaps.iter().skip(1) {
            assert!(*overlap >= min_overlap);
            assert!(*overlap <= 0.3);
        }
        let compressed = default_height(Some(&overlaps));
        assert!((full_height - compressed - excess).abs() < 1e-9);

        let saturated = compressed_overlaps(&parts, min_overlap, 1.0).expect("overlaps");
        assert!((saturated[1] - 0.3).abs() < 1e-9);
        assert!((saturated[2] - 0.3).abs() < 1e-9);
    }

    #[test]
    fn compressed_overlaps_ignores_zero_excess_and_single_part() {
        let parts = vec![part(1, 0.0, 0.3, 1.0, false)];
        assert!(compressed_overlaps(&parts, 0.2, 0.5).is_none());
        let parts = vec![part(1, 0.0, 0.3, 1.0, false), part(2, 0.3, 0.0, 1.0, false)];
        assert!(compressed_overlaps(&parts, 0.2, 0.0).is_none());
    }
}
