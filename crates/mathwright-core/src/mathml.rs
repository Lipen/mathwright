//! MathML Core serialization from the expression IR for accessibility.
//!
//! The output uses presentation MathML elements and attributes supported by MathML Core.
//! It is intended as a semantic sibling of Scene output, not as a layout description.

use std::fmt::Write as _;

use mathwright_font::{MathStyle, MathwrightError};
use mathwright_ir::MathIrDocument;
use mathwright_scene::Color;

use crate::ir::{AccentKind, Align, EnvKind, Expr, FracKind, LimitsMode, SmashMode};
use crate::limits::Limits;

/// Converts a canonical Math IR document to MathML Core.
pub fn try_to_math_ml_document(
    document: &MathIrDocument,
    display: bool,
) -> Result<String, MathwrightError> {
    let expr = crate::canonical::lower_ir_to_expr(document, &Limits::default())?;
    Ok(to_math_ml_with_display(&expr, display))
}

/// Converts a canonical Math IR document to MathML Core using document display metadata.
pub fn to_math_ml_document(document: &MathIrDocument) -> String {
    let display = document.metadata.display;
    try_to_math_ml_document(document, display).unwrap_or_else(|_| String::new())
}

/// Converts a canonical Math IR document to MathML Core with an explicit display flag.
pub fn to_math_ml_document_with_display(document: &MathIrDocument, display: bool) -> String {
    try_to_math_ml_document(document, display).unwrap_or_else(|_| String::new())
}

/// Converts an internal expression tree to a MathML Core `<math>` element.
pub(crate) fn to_math_ml_with_display(expr: &Expr, display: bool) -> String {
    let mut writer = Writer {
        out: String::new(),
        style: None,
    };
    writer
        .out
        .push_str("<math xmlns=\"http://www.w3.org/1998/Math/MathML\"");
    if display {
        writer.out.push_str(" display=\"block\"");
    }
    writer.out.push('>');
    writer.write_expr(expr);
    writer.out.push_str("</math>");
    writer.out
}

struct Writer {
    out: String,
    style: Option<MathStyle>,
}

fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn mathvariant(style: MathStyle) -> Option<&'static str> {
    match style {
        MathStyle::Base => None,
        MathStyle::Roman => Some("normal"),
        MathStyle::Bold => Some("bold"),
        MathStyle::BoldItalic => Some("bold-italic"),
        MathStyle::Italic => Some("italic"),
        MathStyle::Blackboard => Some("double-struck"),
        MathStyle::Calligraphic | MathStyle::Script => Some("script"),
        MathStyle::Fraktur => Some("fraktur"),
        MathStyle::SansSerif => Some("sans-serif"),
        MathStyle::SansSerifBold => Some("sans-serif-bold"),
        MathStyle::Typewriter => Some("monospace"),
    }
}

fn accent_char(kind: &AccentKind) -> Option<(String, bool)> {
    match kind {
        AccentKind::Above(ch) | AccentKind::StretchAbove(ch) => {
            let rendered = match *ch {
                '\u{0302}' => "^".to_string(),
                '\u{0303}' => "~".to_string(),
                '\u{20D7}' => "→".to_string(),
                '\u{0301}' => "´".to_string(),
                '\u{0300}' => "`".to_string(),
                '\u{0306}' => "˘".to_string(),
                '\u{030C}' => "ˇ".to_string(),
                '\u{030A}' => "∘".to_string(),
                other => other.to_string(),
            };
            Some((rendered, true))
        }
        AccentKind::Below(ch) | AccentKind::StretchBelow(ch) => {
            let rendered = match *ch {
                '\u{0302}' => "^".to_string(),
                '\u{0303}' => "~".to_string(),
                '\u{0301}' => "´".to_string(),
                '\u{0300}' => "`".to_string(),
                '\u{0306}' => "˘".to_string(),
                '\u{030C}' => "ˇ".to_string(),
                '\u{030A}' => "∘".to_string(),
                other => other.to_string(),
            };
            Some((rendered, false))
        }
        _ => None,
    }
}

impl Writer {
    fn write_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Symbol { ch, .. } => {
                let variant = self
                    .style
                    .and_then(mathvariant)
                    .filter(|_| self.style.is_some_and(|value| value != MathStyle::Base));
                let variant_attr = variant
                    .map(|value| format!(" mathvariant=\"{value}\""))
                    .unwrap_or_default();
                if ch.is_alphabetic() {
                    let _ = write!(
                        self.out,
                        "<mi{variant_attr}>{}</mi>",
                        escape_text(&ch.to_string())
                    );
                } else if ch.is_numeric() {
                    let _ = write!(self.out, "<mn>{}</mn>", escape_text(&ch.to_string()));
                } else {
                    let _ = write!(
                        self.out,
                        "<mo{}>{}</mo>",
                        variant_attr,
                        escape_text(&ch.to_string())
                    );
                }
            }
            Expr::Row { atoms } => {
                self.write_row(atoms);
            }
            Expr::Frac {
                num,
                den,
                kind,
                align,
            } => self.write_frac(num, den, kind, *align),
            Expr::Radical { degree, body } => {
                if let Some(degree) = degree {
                    self.out.push_str("<mroot>");
                    self.write_expr(body);
                    self.write_expr(degree);
                    self.out.push_str("</mroot>");
                } else {
                    self.out.push_str("<msqrt>");
                    self.write_expr(body);
                    self.out.push_str("</msqrt>");
                }
            }
            Expr::Scripts {
                base,
                sup,
                sub,
                limits,
            } => self.write_scripts(base, sup.as_deref(), sub.as_deref(), *limits),
            Expr::BigOp { op, .. } => {
                let _ = write!(
                    self.out,
                    "<mo largeop=\"true\">{}</mo>",
                    escape_text(&op.to_string())
                );
            }
            Expr::OpName { name, .. } => {
                let _ = write!(
                    self.out,
                    "<mi mathvariant=\"normal\">{}</mi>",
                    escape_text(name)
                );
            }
            Expr::Delim {
                left,
                body,
                right,
                middle,
            } => {
                self.out.push_str("<mrow>");
                if let Some(glyph) = left.glyph {
                    let _ = write!(
                        self.out,
                        "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                        escape_text(&glyph.to_string())
                    );
                }
                self.write_expr(body);
                for part in middle {
                    if let Some(glyph) = part.delim.glyph {
                        let _ = write!(
                            self.out,
                            "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                            escape_text(&glyph.to_string())
                        );
                    }
                    self.write_expr(&part.body);
                }
                if let Some(glyph) = right.glyph {
                    let _ = write!(
                        self.out,
                        "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                        escape_text(&glyph.to_string())
                    );
                }
                self.out.push_str("</mrow>");
            }
            Expr::FixedDelim { glyph, .. } => {
                let _ = write!(
                    self.out,
                    "<mo stretchy=\"false\">{}</mo>",
                    escape_text(&glyph.to_string())
                );
            }
            Expr::Middle { glyph, .. } => {
                let _ = write!(
                    self.out,
                    "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                    escape_text(&glyph.to_string())
                );
            }
            Expr::Accent { base, kind, .. } => self.write_accent(base, kind),
            Expr::Brace {
                body,
                annotation,
                over,
            } => self.write_brace(body, annotation.as_deref(), *over),
            Expr::Text { value, .. } => {
                let _ = write!(self.out, "<mtext>{}</mtext>", escape_text(value));
            }
            Expr::FontStyle { body, style } => {
                let previous = self.style;
                self.style = Some(*style);
                self.write_expr(body);
                self.style = previous;
            }
            Expr::SizeMode {
                body,
                display,
                script_level,
                ..
            } => {
                let _ = write!(
                    self.out,
                    "<mstyle displaystyle=\"{}\" scriptlevel=\"{}\">",
                    if *display { "true" } else { "false" },
                    script_level
                );
                self.write_expr(body);
                self.out.push_str("</mstyle>");
            }
            Expr::Space { em } => {
                let _ = write!(self.out, "<mspace width=\"{em}em\"/>");
            }
            Expr::Environment {
                kind, cols, rows, ..
            } => self.write_environment(kind, cols, rows),
            Expr::Cramped { body } | Expr::Scale { body, .. } => self.write_expr(body),
            Expr::BlockTag { body, .. } => self.write_expr(body),
            Expr::Overset { over, body, .. } => {
                self.out.push_str("<mover>");
                self.write_expr(body);
                self.write_expr(over);
                self.out.push_str("</mover>");
            }
            Expr::Underset { under, body, .. } => {
                self.out.push_str("<munder>");
                self.write_expr(body);
                self.write_expr(under);
                self.out.push_str("</munder>");
            }
            Expr::Boxed {
                body,
                background,
                border,
                ..
            } => {
                if let Some(background) = background {
                    let _ = write!(
                        self.out,
                        "<mstyle mathbackground=\"{}\">",
                        background.to_css_hex()
                    );
                }
                if *border {
                    self.out.push_str("<menclose notation=\"box\">");
                }
                self.write_expr(body);
                if *border {
                    self.out.push_str("</menclose>");
                }
                if background.is_some() {
                    self.out.push_str("</mstyle>");
                }
            }
            Expr::Cancel {
                body,
                kind,
                inverted,
                cross,
                ..
            } => {
                let both = *cross || matches!(kind, mathwright_ir::StrikeKind::Cross);
                let reverse = *inverted || matches!(kind, mathwright_ir::StrikeKind::Reverse);
                let notation = if both {
                    "updiagonalstrike downdiagonalstrike"
                } else if reverse {
                    "updiagonalstrike"
                } else {
                    "downdiagonalstrike"
                };
                let _ = write!(self.out, "<menclose notation=\"{notation}\">");
                self.write_expr(body);
                self.out.push_str("</menclose>");
            }
            Expr::Attach {
                base,
                top,
                bottom,
                top_left,
                bottom_left,
                top_right,
                bottom_right,
            } => self.write_attach(
                base,
                top.as_deref(),
                bottom.as_deref(),
                top_left.as_deref(),
                bottom_left.as_deref(),
                top_right.as_deref(),
                bottom_right.as_deref(),
            ),
            Expr::Phantom { body, .. } => {
                self.out.push_str("<mphantom>");
                self.write_expr(body);
                self.out.push_str("</mphantom>");
            }
            Expr::Smash { body, mode } => {
                let attrs = match mode {
                    SmashMode::Both => "height=\"0\" depth=\"0\"",
                    SmashMode::Top => "height=\"0\"",
                    SmashMode::Bottom => "depth=\"0\"",
                };
                let _ = write!(self.out, "<mpadded {attrs}>");
                self.write_expr(body);
                self.out.push_str("</mpadded>");
            }
            Expr::Lap { body, .. } => {
                self.out.push_str("<mpadded width=\"0\">");
                self.write_expr(body);
                self.out.push_str("</mpadded>");
            }
            Expr::StretchyArrow {
                symbol,
                above,
                below,
            } => {
                let glyph = escape_text(&symbol.to_string());
                if let Some(below) = below {
                    self.out.push_str("<munderover>");
                    let _ = write!(self.out, "<mo stretchy=\"true\">{glyph}</mo>");
                    self.write_expr(below);
                    self.write_expr(above);
                    self.out.push_str("</munderover>");
                } else {
                    self.out.push_str("<mover>");
                    let _ = write!(self.out, "<mo stretchy=\"true\">{glyph}</mo>");
                    self.write_expr(above);
                    self.out.push_str("</mover>");
                }
            }
            Expr::Color { color, body } => {
                let _ = write!(
                    self.out,
                    "<mstyle mathcolor=\"{}\">",
                    Color::to_css_hex(*color)
                );
                self.write_expr(body);
                self.out.push_str("</mstyle>");
            }
            Expr::Class { body, .. } => self.write_expr(body),
            Expr::BreakBefore { body, .. } => self.write_expr(body),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn write_attach(
        &mut self,
        base: &Expr,
        top: Option<&Expr>,
        bottom: Option<&Expr>,
        top_left: Option<&Expr>,
        bottom_left: Option<&Expr>,
        top_right: Option<&Expr>,
        bottom_right: Option<&Expr>,
    ) {
        let has_corners = top_left.is_some()
            || bottom_left.is_some()
            || top_right.is_some()
            || bottom_right.is_some();
        if has_corners {
            let has_top = top.is_some();
            let has_bottom = bottom.is_some();
            match (has_top, has_bottom) {
                (true, true) => self.out.push_str("<munderover>"),
                (true, false) => self.out.push_str("<mover>"),
                (false, true) => self.out.push_str("<munder>"),
                (false, false) => {}
            }
            self.write_corner_scripts(base, top_left, bottom_left, top_right, bottom_right);
            if let Some(bottom) = bottom {
                self.write_expr(bottom);
            }
            if let Some(top) = top {
                self.write_expr(top);
            }
            match (has_top, has_bottom) {
                (true, true) => self.out.push_str("</munderover>"),
                (true, false) => self.out.push_str("</mover>"),
                (false, true) => self.out.push_str("</munder>"),
                (false, false) => {}
            }
            return;
        }
        match (top, bottom) {
            (Some(top), Some(bottom)) => {
                self.out.push_str("<munderover>");
                self.write_expr(base);
                self.write_expr(bottom);
                self.write_expr(top);
                self.out.push_str("</munderover>");
            }
            (Some(top), None) => {
                self.out.push_str("<mover>");
                self.write_expr(base);
                self.write_expr(top);
                self.out.push_str("</mover>");
            }
            (None, Some(bottom)) => {
                self.out.push_str("<munder>");
                self.write_expr(base);
                self.write_expr(bottom);
                self.out.push_str("</munder>");
            }
            (None, None) => self.write_expr(base),
        }
    }

    fn write_corner_scripts(
        &mut self,
        base: &Expr,
        top_left: Option<&Expr>,
        bottom_left: Option<&Expr>,
        top_right: Option<&Expr>,
        bottom_right: Option<&Expr>,
    ) {
        self.out.push_str("<mmultiscripts>");
        self.write_expr(base);
        self.write_script_pair(bottom_right, top_right);
        self.out.push_str("<mprescripts/>");
        self.write_script_pair(bottom_left, top_left);
        self.out.push_str("</mmultiscripts>");
    }

    fn write_script_pair(&mut self, sub: Option<&Expr>, sup: Option<&Expr>) {
        match sub {
            Some(sub) => self.write_expr(sub),
            None => self.out.push_str("<mrow></mrow>"),
        }
        match sup {
            Some(sup) => self.write_expr(sup),
            None => self.out.push_str("<mrow></mrow>"),
        }
    }

    fn write_row(&mut self, atoms: &[Expr]) {
        if atoms.len() == 1 {
            self.write_expr(&atoms[0]);
            return;
        }
        self.out.push_str("<mrow>");
        for atom in atoms {
            self.write_expr(atom);
        }
        self.out.push_str("</mrow>");
    }

    fn write_frac(&mut self, num: &Expr, den: &Expr, kind: &FracKind, align: Align) {
        let (bar, delimiters, thickness, display) = match kind {
            FracKind::Normal | FracKind::Above => (true, None, None, None),
            FracKind::Display => (true, None, None, Some(true)),
            FracKind::Text => (true, None, None, Some(false)),
            FracKind::Atop => (false, None, None, None),
            FracKind::Choose => (false, Some(('(', ')')), None, None),
            FracKind::Binom => (false, Some(('(', ')')), None, None),
            FracKind::DisplayBinom => (false, Some(('(', ')')), None, Some(true)),
            FracKind::TextBinom => (false, Some(('(', ')')), None, Some(false)),
            FracKind::Genfrac {
                bar,
                rule_thickness,
                left,
                right,
                forced_display,
            } => {
                let delimiters = match (left, right) {
                    (None, None) => None,
                    (Some(left), Some(right)) => Some((*left, *right)),
                    (Some(left), None) => Some((*left, ' ')),
                    (None, Some(right)) => Some((' ', *right)),
                };
                (*bar, delimiters, *rule_thickness, *forced_display)
            }
        };
        if let Some((left, right)) = delimiters {
            self.out.push_str("<mrow>");
            if left != ' ' {
                let _ = write!(
                    self.out,
                    "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                    escape_text(&left.to_string())
                );
            }
            self.write_mfrac(num, den, bar, thickness, display, align);
            if right != ' ' {
                let _ = write!(
                    self.out,
                    "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                    escape_text(&right.to_string())
                );
            }
            self.out.push_str("</mrow>");
        } else {
            self.write_mfrac(num, den, bar, thickness, display, align);
        }
    }

    fn write_mfrac(
        &mut self,
        num: &Expr,
        den: &Expr,
        bar: bool,
        thickness: Option<f64>,
        display: Option<bool>,
        align: Align,
    ) {
        let mut attr = if !bar {
            " linethickness=\"0\"".to_string()
        } else if let Some(thickness) = thickness {
            format!(" linethickness=\"{thickness}\"")
        } else {
            String::new()
        };
        if let Some(display) = display {
            attr.push_str(&format!(
                " displaystyle=\"{}\"",
                if display { "true" } else { "false" }
            ));
        }
        match align {
            Align::Center => {}
            Align::Left => attr.push_str(" numalign=\"left\" denalign=\"left\""),
            Align::Right => attr.push_str(" numalign=\"right\" denalign=\"right\""),
        }
        let _ = write!(self.out, "<mfrac{attr}>");
        self.write_expr(num);
        self.write_expr(den);
        self.out.push_str("</mfrac>");
    }

    fn write_scripts(
        &mut self,
        base: &Expr,
        sup: Option<&Expr>,
        sub: Option<&Expr>,
        limits: LimitsMode,
    ) {
        let limits_mode = match limits {
            LimitsMode::Forced => true,
            LimitsMode::Suppressed => false,
            LimitsMode::Auto => base.default_limits(),
        };
        let tag = match (sup.is_some(), sub.is_some(), limits_mode) {
            (true, true, false) => "msubsup",
            (true, false, false) => "msup",
            (false, true, false) => "msub",
            (true, true, true) => "munderover",
            (true, false, true) => "mover",
            (false, true, true) => "munder",
            (false, false, _) => {
                self.write_expr(base);
                return;
            }
        };
        let _ = write!(self.out, "<{tag}>");
        self.write_expr(base);
        if let Some(sub) = sub {
            self.write_expr(sub);
        }
        if let Some(sup) = sup {
            self.write_expr(sup);
        }
        let _ = write!(self.out, "</{tag}>");
    }

    fn write_accent(&mut self, base: &Expr, kind: &AccentKind) {
        match kind {
            AccentKind::Overline | AccentKind::Bar => {
                self.out.push_str("<mover accent=\"true\">");
                self.write_expr(base);
                self.out.push_str("<mo stretchy=\"true\">‾</mo></mover>");
            }
            AccentKind::Underline => {
                self.out.push_str("<munder accentunder=\"true\">");
                self.write_expr(base);
                self.out.push_str("<mo stretchy=\"true\">_</mo></munder>");
            }
            AccentKind::Vec => {
                self.out.push_str("<mover accent=\"true\">");
                self.write_expr(base);
                self.out.push_str("<mo stretchy=\"true\">→</mo></mover>");
            }
            AccentKind::Dot { count } => {
                let dot = match count {
                    1 => "˙",
                    2 => "¨",
                    _ => "⃛",
                };
                self.out.push_str("<mover accent=\"true\">");
                self.write_expr(base);
                let _ = write!(self.out, "<mo>{dot}</mo></mover>");
            }
            other => {
                if let Some((accent, over)) = accent_char(other) {
                    let tag = if over { "mover" } else { "munder" };
                    let attr = if over { "accent" } else { "accentunder" };
                    let _ = write!(self.out, "<{tag} {attr}=\"true\">");
                    self.write_expr(base);
                    let _ = write!(
                        self.out,
                        "<mo stretchy=\"true\">{}</mo></{tag}>",
                        escape_text(&accent)
                    );
                } else {
                    self.write_expr(base);
                }
            }
        }
    }

    fn write_brace(&mut self, body: &Expr, annotation: Option<&Expr>, over: bool) {
        let symbol = if over { "⏞" } else { "⏟" };
        let tag = if over { "mover" } else { "munder" };
        let attr = if over { "accent" } else { "accentunder" };
        if let Some(annotation) = annotation {
            if over {
                self.out.push_str("<mover><mover accent=\"true\">");
                self.write_expr(body);
                let _ = write!(self.out, "<mo stretchy=\"true\">{symbol}</mo>");
                self.out.push_str("</mover>");
                self.write_expr(annotation);
                self.out.push_str("</mover>");
            } else {
                self.out.push_str("<munder><munder accentunder=\"true\">");
                self.write_expr(body);
                let _ = write!(self.out, "<mo stretchy=\"true\">{symbol}</mo>");
                self.out.push_str("</munder>");
                self.write_expr(annotation);
                self.out.push_str("</munder>");
            }
        } else {
            let _ = write!(self.out, "<{tag} {attr}=\"true\">");
            self.write_expr(body);
            let _ = write!(self.out, "<mo stretchy=\"true\">{symbol}</mo></{tag}>");
        }
    }

    fn write_environment(&mut self, kind: &EnvKind, cols: &[crate::ir::Align], rows: &[Vec<Expr>]) {
        let (open, close) = match kind {
            EnvKind::Matrix { left, right } => (*left, *right),
            EnvKind::Cases {
                reversed: false, ..
            } => (Some('{'), None),
            EnvKind::Cases { reversed: true, .. } => (None, Some('}')),
            _ => (None, None),
        };
        if open.is_some() || close.is_some() {
            self.out.push_str("<mrow>");
            if let Some(symbol) = open {
                let _ = write!(
                    self.out,
                    "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                    escape_text(&symbol.to_string())
                );
            }
        }
        let column_align = match kind {
            EnvKind::Array => {
                let items: Vec<&str> = cols
                    .iter()
                    .map(|align| match align {
                        crate::ir::Align::Left => "left",
                        crate::ir::Align::Center => "center",
                        crate::ir::Align::Right => "right",
                    })
                    .collect();
                (!items.is_empty()).then(|| items.join(" "))
            }
            EnvKind::Aligned | EnvKind::AlignedAt { .. } => Some("right left".to_string()),
            EnvKind::Cases { .. } => Some("left left".to_string()),
            EnvKind::Gathered | EnvKind::Substack => Some("center".to_string()),
            EnvKind::Matrix { .. } => {
                if cols.is_empty() {
                    Some("center".to_string())
                } else {
                    Some(
                        cols.iter()
                            .map(|align| match align {
                                crate::ir::Align::Left => "left",
                                crate::ir::Align::Center => "center",
                                crate::ir::Align::Right => "right",
                            })
                            .collect::<Vec<_>>()
                            .join(" "),
                    )
                }
            }
        };
        match column_align {
            Some(align) => {
                let _ = write!(self.out, "<mtable columnalign=\"{align}\">");
            }
            None => self.out.push_str("<mtable>"),
        }
        for row in rows {
            self.out.push_str("<mtr>");
            for cell in row {
                self.out.push_str("<mtd>");
                self.write_expr(cell);
                self.out.push_str("</mtd>");
            }
            self.out.push_str("</mtr>");
        }
        self.out.push_str("</mtable>");
        if open.is_some() || close.is_some() {
            if let Some(symbol) = close {
                let _ = write!(
                    self.out,
                    "<mo fence=\"true\" stretchy=\"true\">{}</mo>",
                    escape_text(&symbol.to_string())
                );
            }
            self.out.push_str("</mrow>");
        }
    }
}
