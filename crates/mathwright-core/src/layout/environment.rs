//! Grid and environment layout: matrices, arrays, cases, aligned, gathered and substack.

use mathwright_font::{MathConstant, MathwrightError};
use mathwright_model::BindingOrigin;

use super::{
    BuildCtx, Layout, MU_EM, SPACING_TABLE, append_box, class_index, push_owned_item, shift_box,
    stroke_item,
};
use crate::ir::{Align, AtomClass, EnvKind, Expr};
use mathwright_scene::PathCmd;

/// Returns the spacing class of the first visible atom in a cell expression.
fn leading_class(expr: &Expr) -> AtomClass {
    match expr.untag() {
        Expr::Row { atoms } => atoms
            .iter()
            .find(|atom| !atom.is_space())
            .map(leading_class)
            .unwrap_or(AtomClass::Ord),
        other => other.class(),
    }
}

/// Adds horizontal space before a built cell.
fn pad_left(boxed: &super::Box, pad: f64) -> super::Box {
    let mut padded = shift_box(boxed, pad, 0.0);
    padded.width = boxed.width + pad;
    padded.advance = boxed.advance.map(|advance| advance + pad);
    padded.ink_left = boxed.ink_left.map(|left| left + pad);
    padded.ink_right = boxed.ink_right.map(|right| right + pad);
    padded.script_reach = boxed.script_reach.map(|reach| reach + pad);
    padded
}

impl Layout<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_environment(
        &mut self,
        kind: &EnvKind,
        cols: &[Align],
        rows: &[Vec<Expr>],
        augment: Option<u32>,
        row_gap: Option<f64>,
        column_gap: Option<f64>,
        ctx: &BuildCtx,
    ) -> Result<super::Box, MathwrightError> {
        let aligned = matches!(kind, EnvKind::Aligned | EnvKind::AlignedAt { .. });
        let gathered = matches!(kind, EnvKind::Gathered | EnvKind::Substack);
        let display_cases = matches!(kind, EnvKind::Cases { display: true, .. });
        let cell_ctx = BuildCtx {
            display: ctx.display && (aligned || gathered || display_cases),
            script_level: ctx.script_level,
            scale: ctx.scale,
            color: ctx.color,
            style: ctx.style,
            cramped: ctx.cramped,
            block_id: ctx.block_id,
        };
        let mut built_rows: Vec<Vec<super::Box>> = Vec::new();
        for row in rows {
            let mut built = Vec::with_capacity(row.len());
            for (column, cell) in row.iter().enumerate() {
                let mut cell_box = self.build(cell, &cell_ctx)?;
                if aligned && column % 2 == 1 {
                    let level = SPACING_TABLE[0][class_index(leading_class(cell))] as usize;
                    let pad = MU_EM.get(level).copied().unwrap_or(0.0) * cell_ctx.scale;
                    if pad > 0.0 {
                        cell_box = pad_left(&cell_box, pad);
                    }
                }
                built.push(cell_box);
            }
            if !built.is_empty() {
                built_rows.push(built);
            }
        }
        let align_of = |column: usize| -> Align {
            match kind {
                EnvKind::Array => cols.get(column).copied().unwrap_or(Align::Center),
                EnvKind::Cases { .. } => Align::Left,
                EnvKind::Aligned | EnvKind::AlignedAt { .. } => {
                    if column.is_multiple_of(2) {
                        Align::Right
                    } else {
                        Align::Left
                    }
                }
                EnvKind::Gathered | EnvKind::Substack => Align::Center,
                EnvKind::Matrix { .. } => cols.get(column).copied().unwrap_or(Align::Center),
            }
        };
        let row_gap_em = row_gap.unwrap_or(0.34) * ctx.scale;
        let column_gap_em = column_gap.unwrap_or(0.55) * ctx.scale;
        let pair_gap_em = match kind {
            EnvKind::Aligned => 2.0 * ctx.scale,
            EnvKind::AlignedAt { .. } => 0.0,
            _ => column_gap_em,
        };
        let gap_after = |column: usize| -> f64 {
            if aligned {
                if column.is_multiple_of(2) {
                    0.0
                } else {
                    pair_gap_em
                }
            } else {
                column_gap_em
            }
        };
        let grid = self.grid_box(
            &built_rows,
            ctx.scale,
            row_gap_em,
            &gap_after,
            augment,
            ctx,
            &align_of,
        );
        match kind {
            EnvKind::Matrix { left, right } => self.wrap_delimiters(&grid, *left, *right, ctx),
            EnvKind::Cases {
                reversed: false, ..
            } => self.wrap_delimiters(&grid, Some('{'), None, ctx),
            EnvKind::Cases { reversed: true, .. } => {
                self.wrap_delimiters(&grid, None, Some('}'), ctx)
            }
            _ => Ok(grid),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn grid_box(
        &self,
        rows: &[Vec<super::Box>],
        size: f64,
        row_gap: f64,
        column_gap: &dyn Fn(usize) -> f64,
        augment: Option<u32>,
        ctx: &BuildCtx,
        align_of: &dyn Fn(usize) -> Align,
    ) -> super::Box {
        if rows.is_empty() {
            return super::Box::empty();
        }
        let columns = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut widths = vec![0.0_f64; columns];
        let mut heights: Vec<(f64, f64)> = Vec::with_capacity(rows.len());
        for row in rows {
            let mut ascent = 0.0_f64;
            let mut descent = 0.0_f64;
            for (column, cell) in row.iter().enumerate() {
                widths[column] = widths[column].max(cell.width);
                ascent = ascent.max(cell.ascent);
                descent = descent.max(cell.descent);
            }
            heights.push((ascent, descent));
        }
        let total_height: f64 = heights
            .iter()
            .map(|(ascent, descent)| ascent + descent)
            .sum::<f64>()
            + row_gap * (rows.len() as f64 - 1.0).max(0.0);
        let total_width: f64 = widths.iter().sum::<f64>()
            + (0..columns.saturating_sub(1)).map(column_gap).sum::<f64>();
        let axis = self.constant(MathConstant::AxisHeight, size, 0.25);
        let ascent = total_height / 2.0 + axis;
        let bottom = ascent - total_height;
        let descent = (-bottom).max(0.0);
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        let mut ink_left: Option<f64> = None;
        let mut ink_right: Option<f64> = None;
        let mut ink_complete = true;
        let mut top = ascent;
        for (row_index, row) in rows.iter().enumerate() {
            let (row_ascent, row_descent) = heights[row_index];
            let row_baseline = top - row_ascent;
            let mut x = 0.0;
            for (column, &column_width) in widths.iter().enumerate() {
                let empty = super::Box::empty();
                let cell = row.get(column).unwrap_or(&empty);
                let cell_ink_center = if cell.ink_left.is_some() || cell.ink_right.is_some() {
                    (cell.ink_left.unwrap_or(0.0) + cell.ink_right.unwrap_or(cell.width)) / 2.0
                } else {
                    cell.width / 2.0
                };
                let cell_x = match align_of(column) {
                    Align::Center => x + column_width / 2.0 - cell_ink_center,
                    Align::Right => x + column_width - cell.width,
                    Align::Left => x,
                };
                append_box(
                    &mut items,
                    &mut text_runs,
                    &mut item_bindings,
                    &mut placements,
                    cell,
                    cell_x,
                    row_baseline,
                );
                if cell.ink_left.is_some() || cell.ink_right.is_some() {
                    let left = cell_x + cell.ink_left.unwrap_or(0.0);
                    let right = cell_x + cell.ink_right.unwrap_or(cell.width);
                    ink_left = Some(ink_left.map_or(left, |old| old.min(left)));
                    ink_right = Some(ink_right.map_or(right, |old| old.max(right)));
                } else if !cell.items.is_empty() {
                    ink_complete = false;
                }
                x += column_width;
                if column + 1 < columns {
                    x += column_gap(column);
                }
            }
            top -= row_ascent + row_descent + row_gap;
        }
        if let Some(boundary) = augment
            && boundary > 0
            && (boundary as usize) < widths.len().max(1) + 1
        {
            let boundary = boundary as usize;
            let columns_before = boundary.min(widths.len());
            let mut line_x: f64 = widths.iter().take(columns_before).sum::<f64>();
            for gap_index in 0..columns_before.saturating_sub(1) {
                line_x += column_gap(gap_index);
            }
            if columns_before > 0 && columns_before < widths.len() {
                line_x += 0.5 * column_gap(columns_before - 1);
            }
            let line_x = line_x.min(total_width);
            push_owned_item(
                &mut items,
                &mut item_bindings,
                stroke_item(
                    vec![PathCmd::M(line_x, bottom), PathCmd::L(line_x, ascent)],
                    0.04 * size,
                    ctx.color,
                ),
                ctx,
                BindingOrigin::Generated,
            );
        }
        let has_ink = ink_complete && ink_left.is_some() && ink_right.is_some();
        super::Box {
            width: total_width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: if has_ink { ink_left } else { None },
            ink_right: if has_ink { ink_right } else { None },
            script_reach: None,
            italic_correction: None,
            items,
            text_runs,
            item_bindings,
            placements,
        }
    }
}
