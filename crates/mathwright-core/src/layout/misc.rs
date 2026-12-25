//! Boxed, cancel, phantom and smash layout.

use mathwright_font::MathwrightError;
use mathwright_ir::StrikeKind;
use mathwright_model::BindingOrigin;
use mathwright_scene::{Color, PathCmd, RuleItem, SceneItem};

use super::{BuildCtx, Layout, append_box, push_owned_item, stroke_item};
use crate::ir::{Expr, PhantomMode, SmashMode};

fn deterministic_sqrt(value: f64) -> f64 {
    if !value.is_finite() || value <= 0.0 {
        return 0.0;
    }
    let mut scaled = value;
    let mut factor = 1.0_f64;
    while scaled > 4.0 {
        scaled /= 4.0;
        factor *= 2.0;
    }
    while scaled < 0.25 {
        scaled *= 4.0;
        factor *= 0.5;
    }
    let mut guess = (scaled + 1.0) * 0.5;
    for _ in 0..32 {
        guess = (guess + scaled / guess) * 0.5;
    }
    guess * factor
}

fn deterministic_sin_cos_degrees(degrees: f64) -> (f64, f64) {
    let mut angle = degrees;
    let mut quadrant = 0i32;
    while angle > 45.0 {
        angle -= 90.0;
        quadrant += 1;
    }
    while angle < -45.0 {
        angle += 90.0;
        quadrant -= 1;
    }
    while quadrant < 0 {
        quadrant += 4;
    }
    while quadrant >= 4 {
        quadrant -= 4;
    }
    let x = angle * 0.017453292519943295_f64;
    let x2 = x * x;
    let sin_small = x
        * (1.0
            + x2 * (-0.16666666666666666
                + x2 * (0.008333333333333333
                    + x2 * (-0.0001984126984126984
                        + x2 * (0.0000027557319223985893
                            + x2 * (-0.00000002505210838544172
                                + x2 * (1.6059043836821613e-10 + x2 * -7.647163731819816e-13)))))));
    let cos_small = 1.0
        + x2 * (-0.5
            + x2 * (0.041666666666666664
                + x2 * (-0.001388888888888889
                    + x2 * (0.0000248015873015873
                        + x2 * (-0.0000002755731922398589
                            + x2 * (0.00000000208767569878681
                                + x2 * (-1.1470745597729725e-11 + x2 * 4.779477332387385e-14)))))));
    match quadrant {
        0 => (sin_small, cos_small),
        1 => (cos_small, -sin_small),
        2 => (-sin_small, -cos_small),
        _ => (-cos_small, sin_small),
    }
}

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
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        if let Some(background) = background {
            push_owned_item(
                &mut items,
                &mut item_bindings,
                SceneItem::Rule(RuleItem {
                    x: 0.0,
                    y_top: ascent,
                    width,
                    thickness: ascent + descent,
                    color: Some(background),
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
            &content,
            content_x,
            0.0,
        );
        if border {
            push_owned_item(
                &mut items,
                &mut item_bindings,
                stroke_item(
                    vec![
                        PathCmd::M(0.0, -descent),
                        PathCmd::L(width, -descent),
                        PathCmd::L(width, ascent),
                        PathCmd::L(0.0, ascent),
                        PathCmd::Z,
                    ],
                    0.06 * size,
                    ctx.color,
                ),
                ctx,
                BindingOrigin::Generated,
            );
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
            text_runs,
            item_bindings,
            placements,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_cancel(
        &mut self,
        body: &Expr,
        kind: StrikeKind,
        length_percent: Option<f64>,
        length_em: Option<f64>,
        inverted: bool,
        cross: bool,
        angle: Option<f64>,
        stroke_width: Option<f64>,
        stroke_color: Option<Color>,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        let size = ctx.scale;
        let line_width = stroke_width.unwrap_or(0.06) * size;
        let margin = line_width / 2.0;
        let color = stroke_color.or(ctx.color);
        let effective_inverted = inverted || matches!(kind, StrikeKind::Reverse);
        let effective_cross = cross || matches!(kind, StrikeKind::Cross);
        let percent = length_percent.unwrap_or(100.0) / 100.0;
        let extra = length_em.unwrap_or(0.0) * size;
        let ink_left = content.ink_left.unwrap_or(0.0);
        let ink_right = content.ink_right.unwrap_or(content.width);
        let ink_center = (ink_left + ink_right) / 2.0;
        let union_left = 0.0_f64.min(ink_left);
        let union_right = content.width.max(ink_right);
        let half = (ink_center - union_left).max(union_right - ink_center);
        let box_width = half * 2.0;
        let content_x = half - ink_center;
        let has_typst_options = length_percent.is_some()
            || length_em.is_some()
            || angle.is_some()
            || inverted
            || cross
            || stroke_width.is_some()
            || stroke_color.is_some();
        if !has_typst_options {
            let width = box_width + 2.0 * margin;
            let ascent = content.ascent + margin;
            let descent = content.descent + margin;
            let left = margin;
            let right = margin + box_width;
            let top = content.ascent;
            let bottom = -content.descent;
            let mut items = Vec::new();
            let mut text_runs = Vec::new();
            let mut item_bindings = Vec::new();
            let mut placements = Vec::new();
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                &content,
                content_x + margin,
                0.0,
            );
            match kind {
                StrikeKind::Single => push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    stroke_item(
                        vec![PathCmd::M(left, top), PathCmd::L(right, bottom)],
                        line_width,
                        color,
                    ),
                    ctx,
                    BindingOrigin::Generated,
                ),
                StrikeKind::Reverse => push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    stroke_item(
                        vec![PathCmd::M(left, bottom), PathCmd::L(right, top)],
                        line_width,
                        color,
                    ),
                    ctx,
                    BindingOrigin::Generated,
                ),
                StrikeKind::Cross => {
                    push_owned_item(
                        &mut items,
                        &mut item_bindings,
                        stroke_item(
                            vec![PathCmd::M(left, top), PathCmd::L(right, bottom)],
                            line_width,
                            color,
                        ),
                        ctx,
                        BindingOrigin::Generated,
                    );
                    push_owned_item(
                        &mut items,
                        &mut item_bindings,
                        stroke_item(
                            vec![PathCmd::M(left, bottom), PathCmd::L(right, top)],
                            line_width,
                            color,
                        ),
                        ctx,
                        BindingOrigin::Generated,
                    );
                }
            }
            return Ok(super::Box {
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
                text_runs,
                item_bindings,
                placements,
            });
        }
        let center_x = half;
        let center_y = (content.ascent - content.descent) / 2.0;
        let (dx, dy) = if let Some(degrees) = angle {
            let diagonal = deterministic_sqrt(
                box_width * box_width
                    + (content.ascent + content.descent) * (content.ascent + content.descent),
            );
            let half_length = (diagonal * percent + extra) / 2.0;
            let effective_degrees = if effective_inverted {
                -degrees
            } else {
                degrees
            };
            let (sin, cos) = deterministic_sin_cos_degrees(effective_degrees);
            (cos * half_length, sin * half_length)
        } else {
            let dx = box_width / 2.0 * percent;
            let mut dy = (content.ascent + content.descent) / 2.0 * percent;
            if effective_inverted {
                dy = -dy;
            }
            let length = deterministic_sqrt(dx * dx + dy * dy);
            if extra > 0.0 && length > 0.0 {
                (
                    dx + extra / 2.0 * dx / length,
                    dy + extra / 2.0 * dy / length,
                )
            } else {
                (dx, dy)
            }
        };
        let mut endpoints = vec![
            (center_x - dx, center_y + dy),
            (center_x + dx, center_y - dy),
        ];
        if effective_cross {
            if let Some(degrees) = angle {
                let length = deterministic_sqrt(dx * dx + dy * dy);
                let effective_degrees = if effective_inverted {
                    -degrees
                } else {
                    degrees
                };
                let (sin, cos) = deterministic_sin_cos_degrees(effective_degrees + 90.0);
                let (px, py) = (cos * length, sin * length);
                endpoints.push((center_x - px, center_y + py));
                endpoints.push((center_x + px, center_y - py));
            } else {
                endpoints.push((center_x - dx, center_y - dy));
                endpoints.push((center_x + dx, center_y + dy));
            }
        }
        let min_x = endpoints
            .iter()
            .map(|(x, _)| *x)
            .fold(0.0_f64, f64::min)
            .min(0.0)
            - margin;
        let max_x = endpoints
            .iter()
            .map(|(x, _)| *x)
            .fold(box_width, f64::max)
            .max(box_width)
            + margin;
        let min_y = endpoints
            .iter()
            .map(|(_, y)| *y)
            .fold(-content.descent, f64::min)
            .min(-content.descent)
            - margin;
        let max_y = endpoints
            .iter()
            .map(|(_, y)| *y)
            .fold(content.ascent, f64::max)
            .max(content.ascent)
            + margin;
        let offset_x = -min_x;
        let width = max_x - min_x;
        let ascent = max_y.max(0.0);
        let descent = (-min_y).max(0.0);
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            &content,
            content_x + offset_x,
            0.0,
        );
        for pair in endpoints.chunks(2) {
            if let [a, b] = pair {
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    stroke_item(
                        vec![
                            PathCmd::M(a.0 + offset_x, a.1),
                            PathCmd::L(b.0 + offset_x, b.1),
                        ],
                        line_width,
                        color,
                    ),
                    ctx,
                    BindingOrigin::Generated,
                );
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
            text_runs,
            item_bindings,
            placements,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_attach(
        &mut self,
        base: &Expr,
        top: Option<&Expr>,
        bottom: Option<&Expr>,
        top_left: Option<&Expr>,
        bottom_left: Option<&Expr>,
        top_right: Option<&Expr>,
        bottom_right: Option<&Expr>,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let base_box = self.build(base, ctx)?;
        let script_ctx = self.script_ctx(ctx);
        let build = |layout: &mut Self,
                     expr: Option<&Expr>|
         -> Result<Option<super::Box>, MathwrightError> {
            expr.map(|expr| layout.build(expr, &script_ctx)).transpose()
        };
        let top_box = build(self, top)?;
        let bottom_box = build(self, bottom)?;
        let top_left_box = build(self, top_left)?;
        let bottom_left_box = build(self, bottom_left)?;
        let top_right_box = build(self, top_right)?;
        let bottom_right_box = build(self, bottom_right)?;
        let size = ctx.scale;
        let gap = 0.08 * size;
        let left_width = top_left_box
            .as_ref()
            .map(|value| value.width)
            .unwrap_or(0.0)
            .max(
                bottom_left_box
                    .as_ref()
                    .map(|value| value.width)
                    .unwrap_or(0.0),
            );
        let right_width = top_right_box
            .as_ref()
            .map(|value| value.width)
            .unwrap_or(0.0)
            .max(
                bottom_right_box
                    .as_ref()
                    .map(|value| value.width)
                    .unwrap_or(0.0),
            );
        let base_x = if left_width > 0.0 {
            left_width + gap
        } else {
            0.0
        };
        let width = base_x
            + base_box.width
            + if right_width > 0.0 {
                gap + right_width
            } else {
                0.0
            };
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            &base_box,
            base_x,
            0.0,
        );
        let mut ascent = base_box.ascent;
        let mut descent = base_box.descent;
        let top_line = base_box.ascent + gap;
        let bottom_line = -(base_box.descent + gap);
        if let Some(boxed) = &top_box {
            let baseline = top_line + boxed.descent;
            let x = base_x + (base_box.width - boxed.width) / 2.0;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                x,
                baseline,
            );
            ascent = ascent.max(baseline + boxed.ascent);
        }
        if let Some(boxed) = &top_left_box {
            let baseline = top_line + boxed.descent;
            let x = left_width - boxed.width;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                x,
                baseline,
            );
            ascent = ascent.max(baseline + boxed.ascent);
        }
        if let Some(boxed) = &top_right_box {
            let baseline = top_line + boxed.descent;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                base_x + base_box.width + gap,
                baseline,
            );
            ascent = ascent.max(baseline + boxed.ascent);
        }
        if let Some(boxed) = &bottom_box {
            let baseline = bottom_line - boxed.ascent;
            let x = base_x + (base_box.width - boxed.width) / 2.0;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                x,
                baseline,
            );
            descent = descent.max(-baseline + boxed.descent);
        }
        if let Some(boxed) = &bottom_left_box {
            let baseline = bottom_line - boxed.ascent;
            let x = left_width - boxed.width;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                x,
                baseline,
            );
            descent = descent.max(-baseline + boxed.descent);
        }
        if let Some(boxed) = &bottom_right_box {
            let baseline = bottom_line - boxed.ascent;
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                boxed,
                base_x + base_box.width + gap,
                baseline,
            );
            descent = descent.max(-baseline + boxed.descent);
        }
        Ok(super::Box {
            width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: None,
            ink_right: None,
            script_reach: None,
            italic_correction: None,
            items,
            text_runs,
            item_bindings,
            placements,
        })
    }

    pub(crate) fn build_phantom(
        &mut self,
        body: &Expr,
        mode: PhantomMode,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        let mut boxed = match mode {
            PhantomMode::Horizontal => super::Box::plain(content.width, 0.0, 0.0, Vec::new()),
            PhantomMode::Vertical => {
                super::Box::plain(0.0, content.ascent, content.descent, Vec::new())
            }
            PhantomMode::Full => {
                super::Box::plain(content.width, content.ascent, content.descent, Vec::new())
            }
        };
        boxed.placements = content.placements;
        Ok(boxed)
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

#[cfg(test)]
mod tests {
    use super::{deterministic_sin_cos_degrees, deterministic_sqrt};

    #[test]
    fn deterministic_sqrt_handles_extreme_scales() {
        for (value, expected) in [(5.0625, 2.25), (1.0e-200, 1.0e-100), (1.0e60, 1.0e30)] {
            let actual = deterministic_sqrt(value);
            let relative_error = ((actual - expected) / expected).abs();
            assert!(relative_error < 1e-12, "{value}: {actual} vs {expected}");
        }
        assert_eq!(deterministic_sqrt(0.0), 0.0);
        assert_eq!(deterministic_sqrt(-1.0), 0.0);
        assert_eq!(deterministic_sqrt(f64::NAN), 0.0);
    }

    #[test]
    fn deterministic_sin_cos_matches_quarter_turns() {
        for (degrees, expected_sin, expected_cos) in [
            (0.0, 0.0, 1.0),
            (90.0, 1.0, 0.0),
            (180.0, 0.0, -1.0),
            (-90.0, -1.0, 0.0),
            (30.0, 0.5, 0.8660254037844386),
            (
                45.0,
                std::f64::consts::FRAC_1_SQRT_2,
                std::f64::consts::FRAC_1_SQRT_2,
            ),
        ] {
            let (sin, cos) = deterministic_sin_cos_degrees(degrees);
            assert!((sin - expected_sin).abs() < 1e-12, "{degrees}: sin={sin}");
            assert!((cos - expected_cos).abs() < 1e-12, "{degrees}: cos={cos}");
        }
    }
}
