//! Accent, overline, underline and over/underbrace layout.

use mathwright_font::{GlyphRef, MathwrightError};
use mathwright_model::BindingOrigin;
use mathwright_scene::{Color, PathCmd, RuleItem, SceneItem};

use super::{BuildCtx, Layout, append_box, line_stroke, push_owned_item, stroke_item};
use crate::ir::{AccentKind, Expr};

impl Layout<'_> {
    pub(crate) fn build_accent(
        &mut self,
        base: &Expr,
        kind: &AccentKind,
        scale: Option<f64>,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let base_box = self.build(base, ctx)?;
        let mut accent_ctx = *ctx;
        if let Some(scale) = scale {
            accent_ctx.scale = ctx.scale * scale;
        }
        self.accent_box(&base_box, kind, &accent_ctx)
    }

    pub(crate) fn build_brace(
        &mut self,
        body: &Expr,
        annotation: Option<&Expr>,
        over: bool,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let content = self.build(body, ctx)?;
        let mut boxed = self.brace_box(&content, over, ctx);
        if let Some(annotation) = annotation {
            let annotation_box = self.build(annotation, &self.script_ctx(ctx))?;
            boxed = if over {
                super::limits_box(&boxed, Some(&annotation_box), None, ctx.scale, 0.08)
            } else {
                super::limits_box(&boxed, None, Some(&annotation_box), ctx.scale, 0.08)
            };
        }
        Ok(boxed)
    }

    fn accent_using_glyph(
        &mut self,
        base: &super::Box,
        character: char,
        target_width: f64,
        ctx: &BuildCtx,
    ) -> Option<super::Box> {
        let size = ctx.scale;
        let accent = self.horizontal_glyph_box(character, target_width, ctx)?;
        if accent.items.is_empty() {
            return None;
        }
        let gap = 0.08 * size;
        let ink_top = accent.ink_top.unwrap_or(accent.ascent);
        let ink_bottom = accent.ink_bottom.unwrap_or(-accent.descent);
        let dy = base.ascent + gap - ink_bottom;
        let base_ink_left = base.ink_left.unwrap_or(0.0);
        let base_ink_right = base.ink_right.unwrap_or(base.width);
        let accent_ink_left = accent.ink_left.unwrap_or(0.0);
        let accent_ink_right = accent.ink_right.unwrap_or(accent.width);
        let accent_x = (base_ink_left + base_ink_right - accent_ink_left - accent_ink_right) / 2.0;
        let min_x = 0.0_f64
            .min(accent_x)
            .min(base_ink_left)
            .min(accent_x + accent_ink_left);
        let max_x = base
            .width
            .max(accent_x + accent.width)
            .max(base_ink_right)
            .max(accent_x + accent_ink_right);
        let offset = -min_x;
        let width = max_x - min_x;
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            base,
            offset,
            0.0,
        );
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            &accent,
            offset + accent_x,
            dy,
        );
        Some(super::Box {
            width,
            advance: Some(width),
            ascent: base.ascent.max(dy + ink_top),
            descent: base.descent.max(-(dy + ink_bottom)),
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

    fn accent_box(
        &mut self,
        base: &super::Box,
        kind: &AccentKind,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let size = ctx.scale;
        let thickness = 0.06 * size;
        let gap = 0.08 * size;
        let mut items = base.items.clone();
        let text_runs = base.text_runs.clone();
        let mut item_bindings = base.item_bindings.clone();
        let placements = base.placements.clone();
        let mut ascent = base.ascent;
        let mut descent = base.descent;
        let mid = base.width / 2.0;
        let top = base.ascent + gap;
        match kind {
            AccentKind::Above(character) => {
                if let Some(accent) = self.accent_using_glyph(base, *character, 0.0, ctx) {
                    return Ok(accent);
                }
                if !matches!(
                    *character,
                    '\u{0302}'
                        | '\u{0303}'
                        | '\u{20D7}'
                        | '\u{0301}'
                        | '\u{0300}'
                        | '\u{0304}'
                        | '\u{0306}'
                        | '\u{030C}'
                        | '\u{0308}'
                ) {
                    return Err(MathwrightError::MissingGlyph {
                        font: self.math_font,
                        what: GlyphRef::Char(*character),
                        context: "math accent".to_string(),
                    });
                }
                match *character {
                    '\u{0303}' => {
                        self.wave_path(
                            &mut items,
                            &mut item_bindings,
                            base,
                            top,
                            size,
                            thickness,
                            ctx,
                        );
                        ascent = ascent.max(top + 0.1 * size);
                    }
                    '\u{20D7}' => {
                        self.vec_path(
                            &mut items,
                            &mut item_bindings,
                            base,
                            top,
                            size,
                            thickness,
                            ctx,
                        );
                        ascent = ascent.max(top + 0.12 * size);
                    }
                    _ => {
                        let half = (0.1 * size).max((0.26 * size).min(base.width * 0.32));
                        push_owned_item(
                            &mut items,
                            &mut item_bindings,
                            stroke_item(
                                vec![
                                    PathCmd::M(mid - half, top),
                                    PathCmd::L(mid, top + 0.16 * size),
                                    PathCmd::L(mid + half, top),
                                ],
                                thickness,
                                ctx.color,
                            ),
                            ctx,
                            BindingOrigin::Generated,
                        );
                        ascent = ascent.max(top + 0.18 * size);
                    }
                }
            }
            AccentKind::StretchAbove(character) => {
                if let Some(accent) = self.accent_using_glyph(base, *character, base.width, ctx) {
                    if is_framing_stretch(*character) && accent.width + 0.01 < base.width {
                        return Err(MathwrightError::MissingGlyph {
                            font: self.math_font,
                            what: GlyphRef::Char(*character),
                            context: "stretch accent".to_string(),
                        });
                    }
                    return Ok(accent);
                }
                if is_framing_stretch(*character) {
                    return Err(MathwrightError::MissingGlyph {
                        font: self.math_font,
                        what: GlyphRef::Char(*character),
                        context: "stretch accent".to_string(),
                    });
                }
                match *character {
                    '\u{0303}' => {
                        self.wave_path(
                            &mut items,
                            &mut item_bindings,
                            base,
                            top,
                            size,
                            thickness,
                            ctx,
                        );
                        ascent = ascent.max(top + 0.1 * size);
                    }
                    '\u{2192}' | '\u{2190}' | '\u{2194}' => {
                        self.arrow_path(&mut items, &mut item_bindings, base, top, *character, ctx);
                        ascent = ascent.max(top + 0.12 * size);
                    }
                    _ => {
                        let half = (0.14 * size).max(base.width * 0.44);
                        push_owned_item(
                            &mut items,
                            &mut item_bindings,
                            stroke_item(
                                vec![
                                    PathCmd::M(mid - half, top),
                                    PathCmd::L(mid, top + 0.16 * size),
                                    PathCmd::L(mid + half, top),
                                ],
                                thickness,
                                ctx.color,
                            ),
                            ctx,
                            BindingOrigin::Generated,
                        );
                        ascent = ascent.max(top + 0.18 * size);
                    }
                }
            }
            AccentKind::Below(character) => {
                if let Some(accent) = self.below_accent_glyph(base, *character, ctx) {
                    return Ok(accent);
                }
                descent = descent.max(base.descent + gap + 0.1 * size);
            }
            AccentKind::StretchBelow(character) => {
                if let Some(accent) = self.below_accent_glyph(base, *character, ctx) {
                    if is_framing_stretch(*character) && accent.width + 0.01 < base.width {
                        return Err(MathwrightError::MissingGlyph {
                            font: self.math_font,
                            what: GlyphRef::Char(*character),
                            context: "stretch accent".to_string(),
                        });
                    }
                    return Ok(accent);
                }
                if is_framing_stretch(*character) {
                    return Err(MathwrightError::MissingGlyph {
                        font: self.math_font,
                        what: GlyphRef::Char(*character),
                        context: "stretch accent".to_string(),
                    });
                }
                descent = descent.max(base.descent + gap + 0.1 * size);
            }
            AccentKind::Overline => {
                let x0 = 0.0;
                let width = base.width;
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    SceneItem::Rule(RuleItem {
                        x: x0,
                        y_top: top + thickness / 2.0,
                        width,
                        thickness,
                        color: ctx.color,
                    }),
                    ctx,
                    BindingOrigin::Generated,
                );
                ascent = ascent.max(top + thickness / 2.0);
            }
            AccentKind::Bar => {
                let width = base.width.min(0.52 * size);
                let x0 = (base.width - width) / 2.0;
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    SceneItem::Rule(RuleItem {
                        x: x0,
                        y_top: top + thickness / 2.0,
                        width,
                        thickness,
                        color: ctx.color,
                    }),
                    ctx,
                    BindingOrigin::Generated,
                );
                ascent = ascent.max(top + thickness / 2.0);
            }
            AccentKind::Underline => {
                let bottom = -(base.descent + gap);
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    SceneItem::Rule(RuleItem {
                        x: 0.0,
                        y_top: bottom + thickness / 2.0,
                        width: base.width,
                        thickness,
                        color: ctx.color,
                    }),
                    ctx,
                    BindingOrigin::Generated,
                );
                descent = descent.max(-bottom + thickness / 2.0);
            }
            AccentKind::Vec => {
                let half = (0.08 * size).max((0.16 * size).min(base.width * 0.18));
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    line_stroke(0.0, base.width, top, thickness, ctx.color),
                    ctx,
                    BindingOrigin::Generated,
                );
                push_owned_item(
                    &mut items,
                    &mut item_bindings,
                    stroke_item(
                        vec![
                            PathCmd::M(base.width - half, top + half * 0.7),
                            PathCmd::L(base.width, top),
                            PathCmd::L(base.width - half, top - half * 0.7),
                        ],
                        thickness,
                        ctx.color,
                    ),
                    ctx,
                    BindingOrigin::Generated,
                );
                ascent = ascent.max(top + half * 0.8);
            }
            AccentKind::Dot { count } => {
                let radius = 0.085 * size;
                let cy = top + 0.04 * size;
                let count = *count;
                let d = (0.14 * size).min(base.width * 0.22);
                let centers: Vec<f64> = match count {
                    1 => vec![mid],
                    2 => vec![mid - d, mid + d],
                    _ => vec![mid - d, mid, mid + d],
                };
                for cx in centers {
                    push_owned_item(
                        &mut items,
                        &mut item_bindings,
                        SceneItem::Path(mathwright_scene::PathItem {
                            cmds: vec![
                                PathCmd::M(cx, cy + radius),
                                PathCmd::L(cx + radius, cy),
                                PathCmd::L(cx, cy - radius),
                                PathCmd::L(cx - radius, cy),
                                PathCmd::Z,
                            ],
                            fill: Some(ctx.color.unwrap_or(Color::BLACK)),
                            stroke: None,
                        }),
                        ctx,
                        BindingOrigin::Generated,
                    );
                }
                ascent = ascent.max(cy + radius);
            }
        }
        Ok(super::Box {
            width: base.width,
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

    fn below_accent_glyph(
        &mut self,
        base: &super::Box,
        character: char,
        ctx: &BuildCtx,
    ) -> Option<super::Box> {
        let size = ctx.scale;
        let accent = self.horizontal_glyph_box(character, base.width, ctx)?;
        if accent.items.is_empty() {
            return None;
        }
        let gap = 0.08 * size;
        let ink_top = accent.ink_top.unwrap_or(accent.ascent);
        let dy = -(base.descent + gap) - ink_top;
        let accent_x = (base.width - accent.width) / 2.0;
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            base,
            0.0,
            0.0,
        );
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            &accent,
            accent_x,
            dy,
        );
        Some(super::Box {
            width: base.width.max(accent_x + accent.width),
            advance: base.advance,
            ascent: base.ascent,
            descent: base
                .descent
                .max(-(dy + accent.ink_bottom.unwrap_or(-accent.descent))),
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

    #[allow(clippy::too_many_arguments)]
    fn wave_path(
        &self,
        items: &mut Vec<SceneItem>,
        item_bindings: &mut Vec<Option<super::ItemBinding>>,
        base: &super::Box,
        top: f64,
        size: f64,
        thickness: f64,
        ctx: &BuildCtx,
    ) {
        let mid = base.width / 2.0;
        let span = (base.width * 0.8).min(0.6 * size);
        let x0 = 0.0_f64.max(mid - span / 2.0);
        let x1 = base.width.min(mid + span / 2.0);
        let quarter = (x1 - x0) / 4.0;
        let amp = 0.055 * size;
        let wave_y = top + 0.1 * size;
        push_owned_item(
            items,
            item_bindings,
            stroke_item(
                vec![
                    PathCmd::M(x0, wave_y),
                    PathCmd::L(x0 + quarter, wave_y + amp),
                    PathCmd::L(x0 + quarter * 2.0, wave_y),
                    PathCmd::L(x0 + quarter * 3.0, wave_y - amp),
                    PathCmd::L(x1, wave_y),
                ],
                thickness,
                ctx.color,
            ),
            ctx,
            BindingOrigin::Generated,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn vec_path(
        &self,
        items: &mut Vec<SceneItem>,
        item_bindings: &mut Vec<Option<super::ItemBinding>>,
        base: &super::Box,
        top: f64,
        size: f64,
        thickness: f64,
        ctx: &BuildCtx,
    ) {
        let half = (0.08 * size).max((0.16 * size).min(base.width * 0.18));
        push_owned_item(
            items,
            item_bindings,
            line_stroke(0.0, base.width, top, thickness, ctx.color),
            ctx,
            BindingOrigin::Generated,
        );
        push_owned_item(
            items,
            item_bindings,
            stroke_item(
                vec![
                    PathCmd::M(base.width - half, top + half * 0.7),
                    PathCmd::L(base.width, top),
                    PathCmd::L(base.width - half, top - half * 0.7),
                ],
                thickness,
                ctx.color,
            ),
            ctx,
            BindingOrigin::Generated,
        );
    }

    fn arrow_path(
        &self,
        items: &mut Vec<SceneItem>,
        item_bindings: &mut Vec<Option<super::ItemBinding>>,
        base: &super::Box,
        top: f64,
        character: char,
        ctx: &BuildCtx,
    ) {
        let size = ctx.scale;
        let thickness = 0.06 * size;
        push_owned_item(
            items,
            item_bindings,
            line_stroke(0.0, base.width, top, thickness, ctx.color),
            ctx,
            BindingOrigin::Generated,
        );
        let head = (0.12 * size).max((0.16 * size).min(base.width * 0.14));
        if matches!(character, '\u{2192}' | '\u{2194}') {
            push_owned_item(
                items,
                item_bindings,
                stroke_item(
                    vec![
                        PathCmd::M(base.width - head, top + head * 0.6),
                        PathCmd::L(base.width, top),
                        PathCmd::L(base.width - head, top - head * 0.6),
                    ],
                    thickness,
                    ctx.color,
                ),
                ctx,
                BindingOrigin::Generated,
            );
        }
        if matches!(character, '\u{2190}' | '\u{2194}') {
            push_owned_item(
                items,
                item_bindings,
                stroke_item(
                    vec![
                        PathCmd::M(head, top + head * 0.6),
                        PathCmd::L(0.0, top),
                        PathCmd::L(head, top - head * 0.6),
                    ],
                    thickness,
                    ctx.color,
                ),
                ctx,
                BindingOrigin::Generated,
            );
        }
    }

    fn brace_box(&mut self, content: &super::Box, over: bool, ctx: &BuildCtx) -> super::Box {
        let size = ctx.scale;
        let pad = 0.1 * size;
        let height = 0.24 * size;
        let width = content.width + 2.0 * pad;
        let gap = 0.1 * size;
        let glyph_char = if over { '\u{23DE}' } else { '\u{23DF}' };
        if let Some(glyph) = self.horizontal_glyph_box(glyph_char, width, ctx)
            && !glyph.items.is_empty()
        {
            let content_ink_left = content.ink_left.unwrap_or(0.0);
            let content_ink_right = content.ink_right.unwrap_or(content.width);
            let glyph_ink_left = glyph.ink_left.unwrap_or(0.0);
            let glyph_ink_right = glyph.ink_right.unwrap_or(glyph.width);
            let content_x =
                (glyph_ink_left + glyph_ink_right - content_ink_left - content_ink_right) / 2.0;
            let min_x = 0.0_f64
                .min(content_x)
                .min(glyph_ink_left)
                .min(content_x + content_ink_left);
            let max_x = glyph
                .width
                .max(content_x + content.width)
                .max(glyph_ink_right)
                .max(content_x + content_ink_right);
            let offset = -min_x;
            let final_width = max_x - min_x;
            let ink_top = glyph.ink_top.unwrap_or(glyph.ascent);
            let ink_bottom = glyph.ink_bottom.unwrap_or(-glyph.descent);
            let baseline = if over {
                content.ascent + gap - ink_bottom
            } else {
                -(content.descent + gap) - ink_top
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
                content,
                offset + content_x,
                0.0,
            );
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                &glyph,
                offset,
                baseline,
            );
            return super::Box {
                width: final_width,
                advance: Some(final_width),
                ascent: if over {
                    content.ascent.max(baseline + ink_top)
                } else {
                    content.ascent
                },
                descent: if over {
                    content.descent
                } else {
                    content.descent.max(-(baseline + ink_bottom))
                },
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
            };
        }
        let y_edge = if over {
            content.ascent + gap
        } else {
            -(content.descent + gap)
        };
        let y_outer = if over {
            y_edge + height
        } else {
            y_edge - height
        };
        let y_cusp = y_edge;
        let w = width;
        let mid = w / 2.0;
        let d = vec![
            PathCmd::M(0.0, y_edge),
            PathCmd::C([w * 0.14, y_outer, w * 0.26, y_outer, w * 0.36, y_outer]),
            PathCmd::L(mid - height * 0.5, y_outer),
            PathCmd::C([
                mid - height * 0.18,
                y_outer,
                mid,
                y_outer + (y_cusp - y_outer) * 0.35,
                mid,
                y_cusp,
            ]),
            PathCmd::C([
                mid,
                y_outer + (y_cusp - y_outer) * 0.35,
                mid + height * 0.18,
                y_outer,
                mid + height * 0.5,
                y_outer,
            ]),
            PathCmd::L(w * 0.64, y_outer),
            PathCmd::C([w * 0.74, y_outer, w * 0.86, y_outer, w, y_edge]),
        ];
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            content,
            pad,
            0.0,
        );
        push_owned_item(
            &mut items,
            &mut item_bindings,
            stroke_item(d, 0.06 * size, ctx.color),
            ctx,
            BindingOrigin::Generated,
        );
        super::Box {
            width,
            advance: Some(width),
            ascent: if over {
                content.ascent.max(y_outer + 0.03 * size)
            } else {
                content.ascent
            },
            descent: if over {
                content.descent
            } else {
                content.descent.max(-(y_outer - 0.03 * size))
            },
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
        }
    }
}

fn is_framing_stretch(character: char) -> bool {
    matches!(
        character,
        '\u{23B4}' | '\u{23B5}' | '\u{23DC}' | '\u{23DD}' | '\u{23E0}' | '\u{23E1}'
    )
}
