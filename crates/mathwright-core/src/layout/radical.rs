//! Radical layout (`\sqrt`, `\sqrt[n]`).

use mathwright_font::{MathConstant, MathwrightError};
use mathwright_model::BindingOrigin;
use mathwright_scene::{RuleItem, SceneItem};

use super::{BuildCtx, Layout, append_box, push_owned_item};
use crate::ir::Expr;

impl Layout<'_> {
    pub(crate) fn build_radical(
        &mut self,
        degree: Option<&Expr>,
        body: &Expr,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        let content = self.build(body, ctx)?;
        let index_box = match degree {
            Some(expr) => {
                let once = self.script_ctx(ctx);
                let degree_ctx = self.script_ctx(&once);
                Some(self.build(expr, &degree_ctx)?)
            }
            None => None,
        };
        self.sqrt_box(&content, index_box.as_ref(), ctx, size)
    }

    fn sqrt_box(
        &mut self,
        content: &super::Box,
        index: Option<&super::Box>,
        ctx: &BuildCtx,
        size: f64,
    ) -> Result<super::Box, MathwrightError> {
        let index_width = index
            .map(|value| value.width * 0.75 + 0.06 * size)
            .unwrap_or(0.0);
        let start_x = index_width;
        let gap_constant = if ctx.display {
            MathConstant::RadicalDisplayStyleVerticalGap
        } else {
            MathConstant::RadicalVerticalGap
        };
        let gap = self.constant(gap_constant, size, 0.18);
        let extra = self.constant(MathConstant::RadicalExtraAscender, size, 0.0);
        let rule = self
            .constant(MathConstant::RadicalRuleThickness, size, 0.06)
            .max(0.02 * size);
        let mut top = (content.ascent + gap + extra).max(0.72 * size);
        let bottom = content.descent.max(0.25 * size);
        let mut bar_top = top + rule / 2.0;
        let target_height = bar_top + bottom;
        let center_y = (bar_top - bottom) / 2.0;
        let sign_box = self.delimiter_box(
            Some('\u{221A}'),
            &super::Box::empty(),
            ctx,
            Some(target_height),
            Some(center_y),
        )?;
        let sign_height = (sign_box.ascent + sign_box.descent).max(0.0);
        let excess = (sign_height - target_height).max(0.0);
        if excess > 0.0 {
            top += excess / 2.0;
            bar_top = top + rule / 2.0;
        }
        let bar_bottom = bar_top - rule;
        let sign_shift = bar_bottom - sign_box.ascent;
        let sign_width = sign_box.width.max(0.0);
        let bar_start = start_x + (sign_width - 0.04 * size).max(0.0);
        let bar_width = content.width + 0.08 * size;
        let bar_end = bar_start + bar_width;
        let content_ink_left = content.ink_left.unwrap_or(0.0);
        let content_ink_right = content.ink_right.unwrap_or(content.width);
        let content_ink_center = (content_ink_left + content_ink_right) / 2.0;
        let content_x = bar_start + bar_width / 2.0 - content_ink_center;
        let sign_ascent = (sign_box.ascent + sign_shift).max(0.0);
        let sign_descent = (sign_box.descent - sign_shift).max(0.0);
        let base_ascent = content.ascent.max(bar_top).max(sign_ascent);
        let base_descent = content.descent.max(bottom).max(sign_descent);
        let raise = self
            .constant(MathConstant::RadicalDegreeBottomRaisePercent, 1.0, 60.0)
            .clamp(0.0, 100.0)
            / 100.0;
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        let mut ascent = base_ascent;
        let mut descent = base_descent;
        if let Some(index) = index {
            let baseline = raise * (base_ascent - base_descent);
            ascent = ascent.max(baseline + index.ascent);
            descent = descent.max(index.descent - baseline);
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                index,
                0.0,
                baseline,
            );
        }
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            &sign_box,
            start_x,
            sign_shift,
        );
        push_owned_item(
            &mut items,
            &mut item_bindings,
            SceneItem::Rule(RuleItem {
                x: bar_start,
                y_top: bar_top,
                width: bar_width,
                thickness: rule,
                color: ctx.color,
            }),
            ctx,
            BindingOrigin::Generated,
        );
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            content,
            content_x,
            0.0,
        );
        let width = bar_end
            .max(content_x + content.width)
            .max(content_x + content_ink_right)
            .max(start_x + sign_width);
        let mut ink_left = start_x.min(bar_start).min(content_x + content_ink_left);
        if let Some(index) = index {
            ink_left = ink_left.min(index.ink_left.unwrap_or(0.0));
        }
        let ink_right = bar_end
            .max(content_x + content_ink_right)
            .max(start_x + sign_width);
        Ok(super::Box {
            width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: Some(ink_left),
            ink_right: Some(ink_right),
            script_reach: None,
            italic_correction: None,
            items,
            text_runs,
            item_bindings,
            placements,
        })
    }
}
