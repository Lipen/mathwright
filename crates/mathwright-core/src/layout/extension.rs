//! Layout for mathtools laps and amsmath stretchy arrows.

use mathwright_font::{GlyphRef, MathwrightError};

use super::{BlockPlacement, Box, BuildCtx, Layout, limits_box, shifted};
use crate::ir::{Align, Expr};

impl Layout<'_> {
    pub(crate) fn build_lap(
        &mut self,
        body: &Expr,
        align: Align,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        self.has_lap = true;
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => -content.width / 2.0,
            Align::Right => -content.width,
        };
        let items = shifted(&content, shift, 0.0);
        let placements = content
            .placements
            .iter()
            .map(|placement| BlockPlacement {
                x: placement.x + shift,
                ..*placement
            })
            .collect();
        Ok(Box {
            width: 0.0,
            advance: Some(0.0),
            ascent: content.ascent,
            descent: content.descent,
            ink_top: content.ink_top,
            ink_bottom: content.ink_bottom,
            ink_left: content.ink_left.map(|value| value + shift),
            ink_right: content.ink_right.map(|value| value + shift),
            script_reach: None,
            italic_correction: None,
            items,
            text_runs: content.text_runs.clone(),
            item_bindings: content.item_bindings.clone(),
            placements,
        })
    }

    pub(crate) fn build_stretchy_arrow(
        &mut self,
        symbol: char,
        above: &Expr,
        below: Option<&Expr>,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let label_ctx = self.script_ctx(ctx);
        let above_box = self.build(above, &label_ctx)?;
        let below_box = below.map(|expr| self.build(expr, &label_ctx)).transpose()?;
        let label_width = above_box
            .width
            .max(below_box.as_ref().map(|value| value.width).unwrap_or(0.0));
        let target = (label_width + 0.5 * ctx.scale).max(0.9 * ctx.scale);
        let arrow = self
            .horizontal_glyph_box(symbol, target, ctx)
            .ok_or_else(|| MathwrightError::MissingGlyph {
                font: self.math_font,
                what: GlyphRef::Char(symbol),
                context: "stretchy arrow".to_string(),
            })?;
        Ok(limits_box(
            &arrow,
            Some(&above_box),
            below_box.as_ref(),
            ctx.scale,
            0.1,
        ))
    }
}
