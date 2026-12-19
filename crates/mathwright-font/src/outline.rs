//! Outline extraction into typed [`PathCmd`] lists in `em` units.

use mathwright_scene::PathCmd;

/// A [`skrifa::PathSink`] that records glyph outlines as `em`-scaled typed commands.
pub(crate) struct PathCollector {
    pub cmds: Vec<PathCmd>,
    pub units_per_em: f64,
}

impl PathCollector {
    fn em(&self, value: f32) -> f64 {
        f64::from(value) / self.units_per_em
    }
}

impl skrifa::PathSink for PathCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cmds.push(PathCmd::M(self.em(x), self.em(y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.cmds.push(PathCmd::L(self.em(x), self.em(y)));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.cmds.push(PathCmd::Q([
            self.em(cx0),
            self.em(cy0),
            self.em(x),
            self.em(y),
        ]));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.cmds.push(PathCmd::C([
            self.em(cx0),
            self.em(cy0),
            self.em(cx1),
            self.em(cy1),
            self.em(x),
            self.em(y),
        ]));
    }

    fn close(&mut self) {
        self.cmds.push(PathCmd::Z);
    }
}

/// Draws a glyph outline into `cmds` (already in `em`).
///
/// Returns `false` if the font has no outline for the glyph.
pub(crate) fn draw_outline(
    font: &read_fonts::model::Font,
    glyph: u32,
    units_per_em: f64,
    cmds: &mut Vec<PathCmd>,
) -> bool {
    let scaler = skrifa::ScalerFont::unhinted(font.clone(), None);
    let glyph_id = read_fonts::types::GlyphId::new(glyph);
    let Some(outline) = scaler.outline(glyph_id) else {
        return false;
    };
    let mut collector = PathCollector {
        cmds: std::mem::take(cmds),
        units_per_em,
    };
    let result = outline.draw(skrifa::DrawMemory::Scratch, &mut collector);
    *cmds = collector.cmds;
    result.is_ok() && !cmds.is_empty()
}
