//! Radical layout (`\sqrt`, `\sqrt[n]`).

use mathwright_font::{MathConstant, MathwrightError};
use mathwright_scene::{PathCmd, RuleItem, SceneItem};

use super::{BuildCtx, Layout, stroke_item};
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
            Some(expr) => Some(self.build(expr, &self.script_ctx(ctx))?),
            None => None,
        };
        Ok(self.sqrt_box(&content, index_box.as_ref(), ctx, size))
    }

    fn sqrt_box(
        &self,
        content: &super::Box,
        index: Option<&super::Box>,
        ctx: &BuildCtx,
        size: f64,
    ) -> super::Box {
        let radical_width = 0.62 * size;
        let index_width = index
            .map(|value| value.width * 0.75 + 0.06 * size)
            .unwrap_or(0.0);
        let start_x = index_width;
        let bar_start = start_x + radical_width;
        let bar_width = content.width + 0.08 * size;
        let bar_end = bar_start + bar_width;
        let content_ink_left = content.ink_left.unwrap_or(0.0);
        let content_ink_right = content.ink_right.unwrap_or(content.width);
        let content_ink_center = (content_ink_left + content_ink_right) / 2.0;
        let content_x = bar_start + bar_width / 2.0 - content_ink_center;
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
        let top = (content.ascent + gap + extra).max(0.72 * size);
        let bottom = content.descent.max(0.25 * size);
        let mut items = Vec::new();
        if let Some(index) = index {
            let baseline = top - index.ascent - 0.12 * size;
            items.extend(super::shifted(index, 0.0, baseline));
        }
        let stem = start_x + (0.55 * size).min(radical_width * 0.35);
        let sign_width = radical_width + 0.1 * size;
        items.push(stroke_item(
            vec![
                PathCmd::M(start_x, -0.12 * size),
                PathCmd::L(start_x + 0.12 * size, -0.12 * size),
                PathCmd::L(start_x + 0.3 * size, -bottom),
                PathCmd::L(stem, top),
                PathCmd::L(start_x + sign_width, top),
            ],
            rule,
            ctx.color,
            mathwright_scene::Color::BLACK,
        ));
        items.push(SceneItem::Rule(RuleItem {
            x: bar_start,
            y_top: top + rule / 2.0,
            width: bar_width,
            thickness: rule,
            color: ctx.color,
        }));
        items.extend(super::shifted(content, content_x, 0.0));
        let width = bar_end
            .max(content_x + content.width)
            .max(content_x + content_ink_right)
            .max(start_x + sign_width);
        let ink_left = start_x.min(bar_start).min(content_x + content_ink_left);
        let ink_right = bar_end
            .max(content_x + content_ink_right)
            .max(start_x + sign_width);
        super::Box {
            width,
            advance: None,
            ascent: top.max(content.ascent),
            descent: bottom.max(content.descent),
            ink_top: None,
            ink_bottom: None,
            ink_left: Some(ink_left),
            ink_right: Some(ink_right),
            script_reach: None,
            italic_correction: None,
            items,
        }
    }
}
