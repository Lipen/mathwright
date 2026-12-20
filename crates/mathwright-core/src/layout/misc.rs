//! Boxed, cancel, phantom and smash layout.

use mathwright_font::MathwrightError;
use mathwright_ir::StrikeKind;
use mathwright_scene::{Color, PathCmd, RuleItem, SceneItem};

use super::{BuildCtx, Layout, stroke_item};
use crate::ir::{Expr, PhantomMode, SmashMode};

impl Layout<'_> {
    pub(crate) fn build_boxed(
        &mut self,
        body: &Expr,
        background: Option<Color>,
        padding: Option<f64>,
        border: bool,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        let size = ctx.scale;
        let pad = padding.unwrap_or(0.12) * size;
        let ink_left = content.ink_left.unwrap_or(0.0);
        let ink_right = content.ink_right.unwrap_or(content.width);
        let ink_width = 0.0_f64.max(ink_right - ink_left);
        let width = ink_width + 2.0 * pad;
        let content_x = pad - ink_left;
        let ascent = content.ascent + pad;
        let descent = content.descent + pad;
        let mut items = Vec::new();
        if let Some(background) = background {
            items.push(SceneItem::Rule(RuleItem {
                x: 0.0,
                y_top: ascent,
                width,
                thickness: ascent + descent,
                color: Some(background),
            }));
        }
        items.extend(super::shifted(&content, content_x, 0.0));
        if border {
            items.push(stroke_item(
                vec![
                    PathCmd::M(0.0, -descent),
                    PathCmd::L(width, -descent),
                    PathCmd::L(width, ascent),
                    PathCmd::L(0.0, ascent),
                    PathCmd::Z,
                ],
                0.06 * size,
                ctx.color,
            ));
        }
        Ok(super::Box {
            width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: Some(0.0),
            ink_right: Some(width),
            script_reach: None,
            italic_correction: None,
            items,
        })
    }

    pub(crate) fn build_cancel(
        &mut self,
        body: &Expr,
        kind: StrikeKind,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        let size = ctx.scale;
        let ink_left = content.ink_left.unwrap_or(0.0);
        let ink_right = content.ink_right.unwrap_or(content.width);
        let ink_center = (ink_left + ink_right) / 2.0;
        let union_left = 0.0_f64.min(ink_left);
        let union_right = content.width.max(ink_right);
        let half = (ink_center - union_left).max(union_right - ink_center);
        let box_width = half * 2.0;
        let content_x = half - ink_center;
        let stroke_width = 0.06 * size;
        let margin = stroke_width / 2.0;
        let width = box_width + 2.0 * margin;
        let ascent = content.ascent + margin;
        let descent = content.descent + margin;
        let mut items = super::shifted(&content, content_x + margin, 0.0);
        let left = margin;
        let right = margin + box_width;
        let top = content.ascent;
        let bottom = -content.descent;
        let add_stroke = |items: &mut Vec<SceneItem>, start: (f64, f64), end: (f64, f64)| {
            items.push(stroke_item(
                vec![PathCmd::M(start.0, start.1), PathCmd::L(end.0, end.1)],
                stroke_width,
                ctx.color,
            ));
        };
        match kind {
            StrikeKind::Single => add_stroke(&mut items, (left, top), (right, bottom)),
            StrikeKind::Reverse => add_stroke(&mut items, (left, bottom), (right, top)),
            StrikeKind::Cross => {
                add_stroke(&mut items, (left, top), (right, bottom));
                add_stroke(&mut items, (left, bottom), (right, top));
            }
        }
        Ok(super::Box {
            width,
            advance: content.advance,
            ascent,
            descent,
            ink_top: Some(ascent),
            ink_bottom: Some(-descent),
            ink_left: Some(0.0),
            ink_right: Some(width),
            script_reach: None,
            italic_correction: content.italic_correction,
            items,
        })
    }

    pub(crate) fn build_phantom(
        &mut self,
        body: &Expr,
        mode: PhantomMode,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        Ok(match mode {
            PhantomMode::Horizontal => super::Box::plain(content.width, 0.0, 0.0, Vec::new()),
            PhantomMode::Vertical => {
                super::Box::plain(0.0, content.ascent, content.descent, Vec::new())
            }
            PhantomMode::Full => {
                super::Box::plain(content.width, content.ascent, content.descent, Vec::new())
            }
        })
    }

    pub(crate) fn build_smash(
        &mut self,
        body: &Expr,
        mode: SmashMode,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let mut boxed = self.build(body, ctx)?;
        if mode != SmashMode::Bottom {
            boxed.ascent = 0.0;
        }
        if mode != SmashMode::Top {
            boxed.descent = 0.0;
        }
        Ok(boxed)
    }
}
