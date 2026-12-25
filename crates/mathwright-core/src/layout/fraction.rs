//! Fraction and binomial layout (`\frac`, `\binom`, `\over`, `\atop`, `\choose`).

use mathwright_font::MathwrightError;
use mathwright_model::BindingOrigin;
use mathwright_scene::{RuleItem, SceneItem};

use super::{BuildCtx, Layout, append_box, push_owned_item};
use crate::ir::{Align, Expr, FracKind};

impl Layout<'_> {
    pub(crate) fn build_fraction(
        &mut self,
        num: &Expr,
        den: &Expr,
        kind: &FracKind,
        align: Align,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        let (display_style, bar, delimiters, thickness_override) = match kind {
            FracKind::Normal => (ctx.display, true, None, None),
            FracKind::Display => (true, true, None, None),
            FracKind::Text => (false, true, None, None),
            FracKind::Above => (ctx.display, true, None, None),
            FracKind::Atop => (ctx.display, false, None, None),
            FracKind::Choose => (ctx.display, false, Some(('(', ')')), None),
            FracKind::Binom => (ctx.display, false, Some(('(', ')')), None),
            FracKind::DisplayBinom => (true, false, Some(('(', ')')), None),
            FracKind::TextBinom => (false, false, Some(('(', ')')), None),
            FracKind::Genfrac {
                bar,
                rule_thickness,
                left,
                right,
                forced_display,
            } => {
                let custom = match (left, right) {
                    (Some(left), Some(right)) => Some((*left, *right)),
                    (Some(left), None) => Some((*left, ' ')),
                    (None, Some(right)) => Some((' ', *right)),
                    (None, None) => None,
                };
                (
                    forced_display.unwrap_or(ctx.display),
                    *bar,
                    custom,
                    *rule_thickness,
                )
            }
        };
        let child_scale = if display_style { size } else { size * 0.82 };
        let child = BuildCtx {
            display: false,
            script_level: ctx.script_level,
            scale: child_scale,
            color: ctx.color,
            style: ctx.style,
            cramped: ctx.cramped,
            block_id: ctx.block_id,
        };
        let numerator = self.build(num, &child)?;
        let denominator = self.build(den, &child)?;
        let thickness = thickness_override
            .map(|value| value * size)
            .unwrap_or_else(|| (if display_style { 0.065 } else { 0.06 }) * size);
        let body = self.frac_box(
            &numerator,
            &denominator,
            ctx,
            bar,
            display_style,
            thickness,
            align,
        );
        if let Some((left, right)) = delimiters {
            let left = if left == ' ' { None } else { Some(left) };
            let right = if right == ' ' { None } else { Some(right) };
            self.wrap_delimiters(&body, left, right, ctx)
        } else {
            Ok(body)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn frac_box(
        &self,
        numerator: &super::Box,
        denominator: &super::Box,
        ctx: &BuildCtx,
        bar: bool,
        display_style: bool,
        thickness: f64,
        align: Align,
    ) -> super::Box {
        let size = ctx.scale;
        let pad = (if display_style { 0.2 } else { 0.18 }) * size;
        let gap = (if bar {
            if display_style { 0.24 } else { 0.2 }
        } else {
            0.1
        }) * size;
        let bar_y = (if bar {
            if display_style { 0.34 } else { 0.3 }
        } else {
            0.18
        }) * size;
        let width = numerator.width.max(denominator.width) + 2.0 * pad;
        let numerator_ink_left = numerator.ink_left.unwrap_or(0.0);
        let numerator_ink_right = numerator.ink_right.unwrap_or(numerator.width);
        let denominator_ink_left = denominator.ink_left.unwrap_or(0.0);
        let denominator_ink_right = denominator.ink_right.unwrap_or(denominator.width);
        let (numerator_x, denominator_x) = match align {
            Align::Center => (
                width / 2.0 - (numerator_ink_left + numerator_ink_right) / 2.0,
                width / 2.0 - (denominator_ink_left + denominator_ink_right) / 2.0,
            ),
            Align::Left => (pad - numerator_ink_left, pad - denominator_ink_left),
            Align::Right => (
                width - pad - numerator_ink_right,
                width - pad - denominator_ink_right,
            ),
        };
        let min_x = 0.0_f64
            .min(numerator_x)
            .min(denominator_x)
            .min(numerator_x + numerator_ink_left)
            .min(denominator_x + denominator_ink_left);
        let max_x = width
            .max(numerator_x + numerator.width)
            .max(denominator_x + denominator.width)
            .max(numerator_x + numerator_ink_right)
            .max(denominator_x + denominator_ink_right);
        let offset = -min_x;
        let final_width = max_x - min_x;
        let numerator_baseline = bar_y + gap + numerator.descent;
        let denominator_baseline = bar_y - gap - denominator.ascent;
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            numerator,
            offset + numerator_x,
            numerator_baseline,
        );
        if bar {
            push_owned_item(
                &mut items,
                &mut item_bindings,
                SceneItem::Rule(RuleItem {
                    x: offset + pad,
                    y_top: bar_y + thickness / 2.0,
                    width: (width - 2.0 * pad).max(0.0),
                    thickness,
                    color: ctx.color,
                }),
                ctx,
                BindingOrigin::Generated,
            );
        }
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            denominator,
            offset + denominator_x,
            denominator_baseline,
        );
        let ink_left = (offset + numerator_x + numerator_ink_left)
            .min(offset + denominator_x + denominator_ink_left)
            .min(if bar { offset + pad } else { f64::INFINITY });
        let ink_right = (offset + numerator_x + numerator_ink_right)
            .max(offset + denominator_x + denominator_ink_right)
            .max(if bar {
                offset + width - pad
            } else {
                f64::NEG_INFINITY
            });
        let bar_top = if bar { bar_y + thickness / 2.0 } else { 0.0 };
        let bar_depth = if bar {
            (-(bar_y - thickness / 2.0)).max(0.0)
        } else {
            0.0
        };
        super::Box {
            width: final_width,
            advance: None,
            ascent: (numerator_baseline + numerator.ascent).max(bar_top),
            descent: (denominator.descent - denominator_baseline)
                .max(bar_depth)
                .max(0.0),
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
        }
    }
}
