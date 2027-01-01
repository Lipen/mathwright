//! Deterministic text export of canonical Math IR to TeX and UnicodeMath.
//!
//! Writers traverse a [`MathIrDocument`] directly without layout, fonts, files,
//! network access or parsing limits. Every construct either maps to exact target
//! syntax, to a documented canonical substitution with an explicit loss entry,
//! or is rejected by the input format before this module is called.

use std::fmt;

use mathwright_input::tex::{
    delimiter_source, glyph_role, symbol_command, symbol_command_for_role, text_command,
};
use mathwright_input::unicodemath::{
    is_operator_character, operator_character_role, recognized_operator_word,
};
use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, GridKind, IrColor, IrNode,
    LimitsPlacement, MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, Presentation,
    StrikeKind, TextStyle,
};
use serde::{Deserialize, Serialize};

/// Output syntax of a text export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextExportFormat {
    /// TeX math subset accepted by the current default TeX frontend.
    Tex,
    /// UnicodeMath syntax accepted by the current UnicodeMath frontend.
    UnicodeMath,
    /// Standalone Office Math Markup Language fragment.
    Omml,
}

impl TextExportFormat {
    /// Returns the stable machine-readable format identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tex => "tex",
            Self::UnicodeMath => "unicodemath",
            Self::Omml => "omml",
        }
    }

    /// Parses a stable text export format identifier.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tex" => Some(Self::Tex),
            "unicodemath" | "unicode-math" | "unicode_math" => Some(Self::UnicodeMath),
            "omml" => Some(Self::Omml),
            _ => None,
        }
    }
}

impl fmt::Display for TextExportFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Options for one text export.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextExportOptions {
    /// Display style hint for document-mode callers.
    ///
    /// OMML exports wrap the formula in `m:oMathPara` when this flag or the
    /// document metadata selects display style. TeX and UnicodeMath exporters
    /// emit a math body without document wrappers, so the flag does not insert
    /// style commands or change node order there.
    pub display: bool,
}

/// One explicit approximation or dropped hint in a text export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextExportLoss {
    /// Stable snake_case loss code.
    pub code: String,
    /// Identifier of the IR node that caused the loss.
    pub node_id: NodeId,
    /// Short deterministic explanation of the substitution.
    pub message: String,
}

/// Result of exporting one canonical Math IR document to text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextExport {
    /// Canonical single-line formula text.
    pub text: String,
    /// Output syntax of `text`.
    pub format: TextExportFormat,
    /// Explicit losses encountered in preorder.
    pub losses: Vec<TextExportLoss>,
}

/// Exports canonical Math IR to TeX math subset text.
pub fn to_tex_document(document: &MathIrDocument, options: &TextExportOptions) -> TextExport {
    let _ = options.display;
    let mut writer = TexWriter::new();
    writer.write_document(document);
    TextExport {
        text: writer.out,
        format: TextExportFormat::Tex,
        losses: writer.losses,
    }
}

/// Exports canonical Math IR to UnicodeMath subset text.
pub fn to_unicode_math_document(
    document: &MathIrDocument,
    options: &TextExportOptions,
) -> TextExport {
    let _ = options.display;
    let mut writer = UnicodeMathWriter::new();
    writer.write_document(document);
    TextExport {
        text: writer.out,
        format: TextExportFormat::UnicodeMath,
        losses: writer.losses,
    }
}

fn has_wrapping_presentation(presentation: &Presentation) -> bool {
    presentation.color.is_some() || presentation.variant.is_some()
}

fn presentation_color_hex(color: IrColor) -> String {
    if color.a == 255 {
        format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
    } else {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            color.r, color.g, color.b, color.a
        )
    }
}

fn escape_tex_raw_group(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' | '{' | '}' | '%' | '$' | '&' | '_' | '#' => {
                out.push('\\');
                out.push(ch);
            }
            other => out.push(other),
        }
    }
    out
}

fn is_greek(ch: char) -> bool {
    ('\u{0370}'..='\u{03FF}').contains(&ch) && ch.is_alphabetic()
}

fn greek_default_variant(ch: char) -> MathVariant {
    if is_greek(ch) && ch.is_lowercase() {
        MathVariant::Italic
    } else {
        MathVariant::Normal
    }
}

fn is_ascii_safe_symbol(ch: char) -> bool {
    ch.is_ascii() && !matches!(ch, '{' | '}' | '^' | '_' | '&' | '\\')
}

fn natural_binary_operator_emission(symbol: &str) -> bool {
    let mut chars = symbol.chars();
    let Some(ch) = chars.next() else {
        return false;
    };
    if chars.next().is_some() {
        return false;
    }
    if ch == '-' || ch == '−' {
        return glyph_role('−') == MathRole::Binary;
    }
    if let Some(command) = symbol_command(ch) {
        return !is_large_operator_command(command) && glyph_role(ch) == MathRole::Binary;
    }
    is_ascii_safe_symbol(ch) && !ch.is_ascii_alphabetic() && glyph_role(ch) == MathRole::Binary
}

fn role_command(role: MathRole) -> Option<&'static str> {
    match role {
        MathRole::Ordinary => Some("mathord"),
        MathRole::Operator => None,
        MathRole::Binary => Some("mathbin"),
        MathRole::Relation => Some("mathrel"),
        MathRole::Opening => Some("mathopen"),
        MathRole::Closing => Some("mathclose"),
        MathRole::Punctuation => Some("mathpunct"),
        MathRole::Fence => Some("mathopen"),
        MathRole::Inner => Some("mathinner"),
    }
}

fn tex_variant_command(variant: MathVariant) -> (&'static str, bool) {
    match variant {
        MathVariant::Normal => ("mathrm", false),
        MathVariant::Italic => ("mathit", false),
        MathVariant::Bold => ("mathbf", false),
        MathVariant::BoldItalic => ("boldsymbol", false),
        MathVariant::DoubleStruck => ("mathbb", false),
        MathVariant::Calligraphic => ("mathcal", false),
        MathVariant::Fraktur => ("mathfrak", false),
        MathVariant::SansSerif => ("mathsf", false),
        MathVariant::Monospace => ("mathtt", false),
        MathVariant::Script => ("mathcal", true),
        MathVariant::BoldScript => ("mathcal", true),
        MathVariant::BoldFraktur => ("mathfrak", true),
        MathVariant::SansSerifBold => ("mathsf", true),
    }
}

#[derive(Clone, Copy)]
enum BarSide {
    Open,
    Close,
}

struct TexWriter {
    out: String,
    losses: Vec<TextExportLoss>,
    pending_command: bool,
    bar_side: Option<BarSide>,
}

impl TexWriter {
    fn new() -> Self {
        Self {
            out: String::new(),
            losses: Vec::new(),
            pending_command: false,
            bar_side: None,
        }
    }

    fn loss(&mut self, code: &'static str, node: &IrNode, message: impl Into<String>) {
        self.losses.push(TextExportLoss {
            code: code.to_string(),
            node_id: node.id,
            message: message.into(),
        });
    }

    fn command(&mut self, name: &str) {
        if self.pending_command {
            self.out.push(' ');
        }
        self.out.push('\\');
        self.out.push_str(name);
        self.pending_command = name
            .as_bytes()
            .last()
            .is_some_and(|byte| byte.is_ascii_alphabetic());
    }

    fn raw(&mut self, text: &str) {
        self.pending_command = false;
        self.out.push_str(text);
    }

    fn raw_atom(&mut self, text: &str) {
        if self.pending_command
            && text
                .as_bytes()
                .first()
                .is_some_and(|byte| byte.is_ascii_alphanumeric())
        {
            self.out.push(' ');
        }
        self.pending_command = false;
        self.out.push_str(text);
    }

    fn raw_char(&mut self, ch: char) {
        let mut buffer = [0u8; 4];
        self.raw_atom(ch.encode_utf8(&mut buffer));
    }

    fn push_token(&mut self, token: &str) {
        if let Some(name) = token.strip_prefix('\\') {
            self.command(name);
        } else {
            self.raw_atom(token);
        }
    }

    fn push_hex_color(&mut self, color: IrColor) {
        let hex = presentation_color_hex(color);
        self.raw(&hex);
    }

    fn write_document(&mut self, document: &MathIrDocument) {
        let root = &document.expression;
        if let NodeKind::Row { children } = &root.kind
            && !has_wrapping_presentation(&root.presentation)
        {
            self.write_break_hint(root);
            self.record_nonwrapping_losses(root);
            self.write_children(children);
        } else {
            if !matches!(root.kind, NodeKind::Row { .. }) {
                self.loss(
                    "root_row_wrapped",
                    root,
                    "TeX parser wraps the root expression in a row",
                );
            }
            self.write_atom(root);
        }
    }

    fn record_nonwrapping_losses(&mut self, node: &IrNode) {
        if !node.extensions.is_empty() {
            self.loss(
                "extensions_ignored",
                node,
                "extensions are not represented in TeX text",
            );
        }
        if node.presentation.cramped == Some(true) {
            self.loss(
                "cramped_ignored",
                node,
                "TeX subset has no cramped style command",
            );
        }
        if let Some(size) = node.presentation.size
            && !matches!(node.kind, NodeKind::Delimiter { .. })
        {
            self.loss(
                "scale_ignored",
                node,
                format!("TeX subset has no scale command for factor {size}"),
            );
        }
    }

    fn write_sequence(&mut self, node: &IrNode) {
        if let NodeKind::Row { children } = &node.kind
            && !has_wrapping_presentation(&node.presentation)
        {
            self.write_break_hint(node);
            self.record_nonwrapping_losses(node);
            self.write_children(children);
        } else {
            self.write_atom(node);
        }
    }

    fn write_children(&mut self, children: &[IrNode]) {
        let mut previous_compact_unary = false;
        let mut open_bars = 0usize;
        let mut previous_non_space: Option<&IrNode> = None;
        let mut previous_bar_closed = false;
        for (index, child) in children.iter().enumerate() {
            if index > 0 && !previous_compact_unary {
                self.raw(" ");
            }
            let omitted_role = Self::omitted_ordinary_binary_role(children, index);
            let written = omitted_role.unwrap_or(child);
            if Self::is_bare_bar(written) {
                let previous_operand = previous_non_space
                    .filter(|previous| !Self::is_bare_bar(previous))
                    .is_some_and(|previous| {
                        matches!(
                            previous.role(),
                            MathRole::Ordinary | MathRole::Closing | MathRole::Inner
                        )
                    });
                let has_later_bar = children[index + 1..].iter().any(Self::is_bare_bar);
                let close = open_bars > 0 && (previous_bar_closed || previous_operand);
                let open = !close && !previous_operand && has_later_bar;
                let side = if close {
                    open_bars -= 1;
                    Some(BarSide::Close)
                } else if open {
                    open_bars += 1;
                    Some(BarSide::Open)
                } else {
                    None
                };
                self.bar_side = side;
                self.write_atom(written);
                self.bar_side = None;
                previous_bar_closed = matches!(side, Some(BarSide::Close));
            } else {
                self.write_atom(written);
                previous_bar_closed = false;
            }
            if !child.is_space() {
                previous_non_space = Some(child);
            }
            previous_compact_unary = omitted_role.is_some();
        }
    }

    fn is_bare_bar(node: &IrNode) -> bool {
        matches!(
            &node.kind,
            NodeKind::Operator {
                symbol,
                role: MathRole::Ordinary,
                ..
            } if symbol == "|"
        )
    }

    fn omitted_ordinary_binary_role(children: &[IrNode], index: usize) -> Option<&IrNode> {
        let node = children.get(index)?;
        if node.presentation != Presentation::default() || !node.extensions.is_empty() {
            return None;
        }
        let NodeKind::RoleOverride {
            role: MathRole::Ordinary,
            body,
        } = &node.kind
        else {
            return None;
        };
        if body.presentation != Presentation::default() || !body.extensions.is_empty() {
            return None;
        }
        let NodeKind::Operator {
            symbol,
            variant: MathVariant::Normal,
            role: MathRole::Binary,
        } = &body.kind
        else {
            return None;
        };
        if !natural_binary_operator_emission(symbol) {
            return None;
        }
        let before = Self::neighbor_role(children, index, true);
        let after = Self::neighbor_role(children, index, false);
        let unary = matches!(
            before,
            None | Some(MathRole::Binary)
                | Some(MathRole::Operator)
                | Some(MathRole::Relation)
                | Some(MathRole::Opening)
                | Some(MathRole::Punctuation)
        );
        let dangling = matches!(
            after,
            None | Some(MathRole::Relation) | Some(MathRole::Closing) | Some(MathRole::Punctuation)
        );
        (unary || dangling).then_some(body.as_ref())
    }

    fn neighbor_role(children: &[IrNode], index: usize, before: bool) -> Option<MathRole> {
        let step = if before { -1 } else { 1 };
        let mut cursor = index as isize + step;
        while cursor >= 0 && (cursor as usize) < children.len() {
            let node = &children[cursor as usize];
            if !matches!(node.kind, NodeKind::Space { .. }) {
                return Some(node.role());
            }
            cursor += step;
        }
        None
    }

    fn write_break_hint(&mut self, node: &IrNode) {
        if let Some(hint) = node.presentation.break_before {
            if matches!(&node.kind, NodeKind::Row { children } if children.is_empty()) {
                self.loss(
                    "break_hint_ignored",
                    node,
                    "break hint cannot attach to an empty row",
                );
                return;
            }
            match hint {
                mathwright_ir::BreakHint::Forbidden => self.command("nobreak"),
                mathwright_ir::BreakHint::Allowed => self.command("allowbreak"),
            }
        }
    }

    fn write_atom(&mut self, node: &IrNode) {
        self.write_break_hint(node);
        self.record_nonwrapping_losses(node);
        let color = node.presentation.color;
        let variant = node.presentation.variant;
        let wrapped = color.is_some() || variant.is_some();
        if let Some(color) = color {
            self.command("textcolor");
            self.raw("{");
            self.push_hex_color(color);
            self.raw("}{");
        }
        if let Some(variant) = variant {
            let (command, approximate) = tex_variant_command(variant);
            if approximate {
                self.loss(
                    "variant_approx",
                    node,
                    format!("TeX subset approximates {variant:?} with \\{command}"),
                );
            }
            self.command(command);
            self.raw("{");
        }
        if wrapped && let NodeKind::Row { children } = &node.kind {
            self.write_children(children);
        } else {
            self.write_kind(node);
        }
        if variant.is_some() {
            self.raw("}");
        }
        if color.is_some() {
            self.raw("}");
        }
    }

    fn write_argument(&mut self, node: &IrNode) {
        match &node.kind {
            NodeKind::Row { children } if !has_wrapping_presentation(&node.presentation) => {
                self.record_nonwrapping_losses(node);
                self.raw("{");
                self.write_break_hint(node);
                self.write_children(children);
                self.raw("}");
            }
            _ if self.writes_single_atom(node) => self.write_atom(node),
            _ => {
                self.loss(
                    "argument_grouped",
                    node,
                    "argument requires braces to remain one TeX atom",
                );
                self.raw("{");
                if let NodeKind::Row { children } = &node.kind
                    && !has_wrapping_presentation(&node.presentation)
                {
                    self.record_nonwrapping_losses(node);
                    self.write_children(children);
                } else {
                    self.write_atom(node);
                }
                self.raw("}");
            }
        }
    }

    fn writes_single_atom(&self, node: &IrNode) -> bool {
        match &node.kind {
            NodeKind::Row { .. } => has_wrapping_presentation(&node.presentation),
            NodeKind::Identifier { text, .. } | NodeKind::Number { text, .. } => {
                text.chars().count() <= 1
            }
            NodeKind::Operator { symbol, .. } => symbol.chars().count() <= 1,
            NodeKind::Scripts {
                base,
                superscript,
                subscript,
                ..
            } => superscript.is_none() && subscript.is_none() && self.writes_single_atom(base),
            NodeKind::SizeMode { .. } => false,
            _ => true,
        }
    }

    fn write_kind(&mut self, node: &IrNode) {
        match &node.kind {
            NodeKind::Row { children } => self.write_row_atom(node, children),
            NodeKind::Identifier {
                text,
                variant,
                role,
            } => self.write_identifier(node, text, *variant, *role),
            NodeKind::Number {
                text,
                variant,
                role,
            } => self.write_number(node, text, *variant, *role),
            NodeKind::Operator {
                symbol,
                variant,
                role,
            } => self.write_operator(node, symbol, *variant, *role),
            NodeKind::Fraction {
                numerator,
                denominator,
            } => self.write_fraction(node, numerator, denominator),
            NodeKind::Radical { radicand, degree } => self.write_radical(node, radicand, degree),
            NodeKind::Scripts {
                base,
                superscript,
                subscript,
                limits,
            } => self.write_scripts(node, base, superscript, subscript, *limits),
            NodeKind::LargeOperator {
                symbol,
                limits_default,
            } => self.write_large_operator(node, *symbol, *limits_default),
            NodeKind::OperatorName {
                name,
                limits_default,
                role,
            } => self.write_operator_name(node, name, *limits_default, *role),
            NodeKind::Fenced {
                left,
                body,
                right,
                middle,
            } => self.write_fenced(node, *left, body, *right, middle),
            NodeKind::Delimiter { glyph, role } => {
                self.write_delimiter(node, *glyph, *role);
            }
            NodeKind::Accent { base, accent } => self.write_accent(node, base, accent),
            NodeKind::Brace {
                body,
                annotation,
                over,
            } => self.write_brace(node, body, annotation, *over),
            NodeKind::Text { text } => self.write_text(node, text),
            NodeKind::Style { body, variant } => {
                let (command, approximate) = tex_variant_command(*variant);
                if approximate {
                    self.loss(
                        "variant_approx",
                        node,
                        format!("TeX subset approximates {variant:?} with \\{command}"),
                    );
                }
                self.command(command);
                self.write_argument(body);
            }
            NodeKind::SizeMode {
                body,
                display,
                script_level,
                cramped,
            } => self.write_size_mode(node, body, *display, *script_level, *cramped),
            NodeKind::Space { em } => self.write_space(node, *em),
            NodeKind::Grid {
                kind,
                columns,
                rows,
                augment,
            } => self.write_grid(node, *kind, columns, rows, *augment),
            NodeKind::Over {
                annotation,
                base,
                role,
            } => self.write_over(node, annotation, base, *role),
            NodeKind::Under {
                annotation,
                base,
                role,
            } => self.write_under(node, annotation, base, *role),
            NodeKind::Frame {
                body,
                background,
                padding,
                border,
            } => self.write_frame(node, body, *background, *padding, *border),
            NodeKind::Strike { body, kind } => self.write_strike(node, body, *kind),
            NodeKind::Phantom { body, mode } => self.write_phantom(node, body, *mode),
            NodeKind::Smash { body, mode } => self.write_smash(node, body, *mode),
            NodeKind::Lap { body, align } => self.write_lap(node, body, *align),
            NodeKind::StretchyArrow {
                symbol,
                above,
                below,
            } => self.write_stretchy_arrow(node, *symbol, above, below),
            NodeKind::Color { color, body } => {
                self.command("textcolor");
                self.raw("{");
                self.push_hex_color(*color);
                self.raw("}");
                self.write_argument(body);
            }
            NodeKind::Attach {
                base,
                top,
                bottom,
                top_left,
                bottom_left,
                top_right,
                bottom_right,
            } => self.write_attach(
                node,
                base,
                top.as_deref(),
                bottom.as_deref(),
                top_left.as_deref(),
                bottom_left.as_deref(),
                top_right.as_deref(),
                bottom_right.as_deref(),
            ),
            NodeKind::Middle { glyph } => {
                self.loss(
                    "delimiter_as_operator",
                    node,
                    "TeX renders a standalone middle delimiter as a plain delimiter token",
                );
                if let Some(token) = delimiter_source(*glyph) {
                    self.push_token(token);
                } else {
                    self.write_glyph_as_operator(node, *glyph, MathRole::Ordinary);
                }
            }
            NodeKind::RoleOverride { role, body } => {
                self.write_role_override(node, *role, body);
            }
            NodeKind::Group { body } => {
                self.loss("group_flattened", node, "TeX subset has no grouping node");
                self.raw("{");
                self.write_sequence(body);
                self.raw("}");
            }
        }
    }

    fn write_row_atom(&mut self, node: &IrNode, children: &[IrNode]) {
        if let Some(inner) = pmod_inner(children) {
            self.command("pmod");
            self.write_argument(inner);
            return;
        }
        if let Some((numerator, denominator)) = infix_atop_fraction(children) {
            let _ = node;
            self.raw("{");
            self.write_sequence(numerator);
            self.raw(" ");
            self.command("atop");
            self.raw(" ");
            self.write_sequence(denominator);
            self.raw("}");
        } else {
            self.raw("{");
            self.write_children(children);
            self.raw("}");
        }
    }

    fn write_identifier(
        &mut self,
        node: &IrNode,
        text: &str,
        variant: MathVariant,
        role: MathRole,
    ) {
        let chars: Vec<char> = text.chars().collect();
        if chars.len() != 1 {
            if chars.is_empty() {
                self.loss(
                    "identifier_split",
                    node,
                    "empty identifier text becomes an empty group",
                );
                self.raw("{}");
                return;
            }
            self.loss(
                "identifier_split",
                node,
                "multi-character identifier is split into single characters",
            );
            for (index, ch) in chars.iter().enumerate() {
                if index > 0 {
                    self.raw(" ");
                }
                self.write_identifier_char(node, *ch, variant, role);
            }
            return;
        }
        self.write_identifier_char(node, chars[0], variant, role);
    }

    fn write_identifier_char(
        &mut self,
        node: &IrNode,
        ch: char,
        variant: MathVariant,
        role: MathRole,
    ) {
        enum Base {
            Raw(char, MathVariant, MathRole, Option<&'static str>),
            Command(&'static str, MathVariant, MathRole, Option<&'static str>),
            Text(char, MathVariant, MathRole, Option<&'static str>),
        }
        let base = if ch.is_ascii_alphabetic() {
            Base::Raw(ch, MathVariant::Italic, MathRole::Ordinary, None)
        } else if ch.is_ascii_digit() {
            Base::Raw(
                ch,
                MathVariant::Normal,
                MathRole::Ordinary,
                Some("identifier_as_number"),
            )
        } else if ch.is_alphabetic()
            && let Some(command) = symbol_command(ch)
        {
            Base::Command(command, greek_default_variant(ch), MathRole::Ordinary, None)
        } else if ch.is_alphabetic() {
            Base::Text(
                ch,
                MathVariant::Normal,
                MathRole::Ordinary,
                Some("identifier_as_text"),
            )
        } else if is_ascii_safe_symbol(ch) {
            Base::Raw(
                ch,
                MathVariant::Normal,
                glyph_role(ch),
                Some("identifier_as_symbol"),
            )
        } else if let Some(command) = symbol_command(ch) {
            Base::Command(
                command,
                MathVariant::Normal,
                glyph_role(ch),
                Some("identifier_as_symbol"),
            )
        } else {
            Base::Text(
                ch,
                MathVariant::Normal,
                MathRole::Ordinary,
                Some("identifier_as_text"),
            )
        };
        let (base_variant, base_role, base_loss) = match &base {
            Base::Raw(_, variant, role, loss)
            | Base::Command(_, variant, role, loss)
            | Base::Text(_, variant, role, loss) => (*variant, *role, *loss),
        };
        if let Some(code) = base_loss {
            self.loss(
                code,
                node,
                "identifier glyph is normalized by the TeX subset",
            );
        }
        let mut closers = 0usize;
        if role != base_role {
            match role_command(role) {
                Some(command) => {
                    self.loss(
                        "role_wrapped",
                        node,
                        "identifier role needs a TeX class wrapper",
                    );
                    self.command(command);
                    self.raw("{");
                    closers += 1;
                }
                None => self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                ),
            }
        }
        if variant != base_variant {
            let (command, approximate) = tex_variant_command(variant);
            if approximate {
                self.loss(
                    "variant_approx",
                    node,
                    format!("TeX subset approximates {variant:?} with \\{command}"),
                );
            }
            self.command(command);
            self.raw("{");
            closers += 1;
        }
        match base {
            Base::Raw(ch, _, _, _) => self.raw_char(ch),
            Base::Command(command, _, _, _) => self.command(command),
            Base::Text(ch, _, _, _) => {
                let mut text = String::new();
                text.push(ch);
                self.command("text");
                self.raw("{");
                self.raw(&escape_tex_raw_group(&text));
                self.raw("}");
            }
        }
        for _ in 0..closers {
            self.raw("}");
        }
    }

    fn write_number(&mut self, node: &IrNode, text: &str, variant: MathVariant, role: MathRole) {
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            self.loss(
                "number_split",
                node,
                "empty number text becomes an empty group",
            );
            self.raw("{}");
            return;
        }
        let needs_split = chars.len() > 1 || chars.iter().any(|ch| !ch.is_ascii_digit());
        if needs_split {
            self.loss(
                "number_split",
                node,
                "number text is split into TeX digits and punctuation",
            );
        }
        let base_variant = MathVariant::Normal;
        let base_role = MathRole::Ordinary;
        let mut closers = 0usize;
        if role != base_role {
            match role_command(role) {
                Some(command) => {
                    self.loss(
                        "role_wrapped",
                        node,
                        "number role needs a TeX class wrapper",
                    );
                    self.command(command);
                    self.raw("{");
                    closers += 1;
                }
                None => self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                ),
            }
        }
        if variant != base_variant {
            let (command, approximate) = tex_variant_command(variant);
            if approximate {
                self.loss(
                    "variant_approx",
                    node,
                    format!("TeX subset approximates {variant:?} with \\{command}"),
                );
            }
            self.command(command);
            self.raw("{");
            closers += 1;
        }
        for (index, ch) in chars.iter().enumerate() {
            if index > 0 {
                self.raw(" ");
            }
            if ch.is_ascii_digit() || matches!(ch, '.' | ',') {
                self.raw_char(*ch);
            } else if let Some(command) = symbol_command(*ch) {
                self.command(command);
            } else {
                self.loss(
                    "symbol_as_text",
                    node,
                    "number glyph has no TeX digit spelling and becomes text",
                );
                let mut single = String::new();
                single.push(*ch);
                self.command("text");
                self.raw("{");
                self.raw(&escape_tex_raw_group(&single));
                self.raw("}");
            }
        }
        for _ in 0..closers {
            self.raw("}");
        }
    }

    fn write_operator(
        &mut self,
        node: &IrNode,
        symbol: &str,
        variant: MathVariant,
        role: MathRole,
    ) {
        let chars: Vec<char> = symbol.chars().collect();
        if chars.is_empty() {
            self.loss(
                "operator_split",
                node,
                "empty operator becomes an empty group",
            );
            self.raw("{}");
            return;
        }
        if chars.len() > 1 {
            self.loss(
                "operator_split",
                node,
                "multi-character operator is split into single glyphs",
            );
            for (index, ch) in chars.iter().enumerate() {
                if index > 0 {
                    self.raw(" ");
                }
                self.write_operator_char(node, *ch, variant, role);
            }
            return;
        }
        self.write_operator_char(node, chars[0], variant, role);
    }

    fn write_operator_char(
        &mut self,
        node: &IrNode,
        ch: char,
        variant: MathVariant,
        role: MathRole,
    ) {
        if let Some(command) = symbol_command(ch)
            && is_large_operator_command(command)
        {
            self.loss(
                "large_operator_as_operator",
                node,
                "TeX large operator commands always parse as LargeOperator nodes",
            );
            let mut closers = 0usize;
            if let Some(class_command) = role_command(role) {
                self.command(class_command);
                self.raw("{");
                closers += 1;
            } else {
                self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                );
            }
            if variant != MathVariant::Normal {
                let (style_command, approximate) = tex_variant_command(variant);
                if approximate {
                    self.loss(
                        "variant_approx",
                        node,
                        format!("TeX subset approximates {variant:?} with \\{style_command}"),
                    );
                }
                self.command(style_command);
                self.raw("{");
                closers += 1;
            }
            self.command(command);
            for _ in 0..closers {
                self.raw("}");
            }
            return;
        }
        enum Base {
            Raw(char, MathRole),
            Command(&'static str, MathRole),
            Text(char),
        }
        let base = if ch == '|' && role == MathRole::Ordinary {
            match self.bar_side.take() {
                Some(BarSide::Open) => Base::Command("lvert", MathRole::Ordinary),
                Some(BarSide::Close) => Base::Command("rvert", MathRole::Ordinary),
                None => Base::Raw('|', MathRole::Ordinary),
            }
        } else if ch == '|' && role == MathRole::Relation {
            Base::Command("mid", MathRole::Relation)
        } else if matches!(ch, '<' | '>') && role == MathRole::Relation {
            Base::Raw(ch, MathRole::Relation)
        } else if ch == '−' || ch == '-' {
            if ch == '-' {
                self.loss(
                    "minus_normalized",
                    node,
                    "ASCII hyphen normalizes to the TeX minus glyph",
                );
            }
            Base::Raw('-', glyph_role('−'))
        } else if let Some(command) = symbol_command_for_role(ch, role) {
            Base::Command(command, role)
        } else if let Some(command) = symbol_command(ch) {
            Base::Command(command, glyph_role(ch))
        } else if is_ascii_safe_symbol(ch) && !ch.is_ascii_alphabetic() {
            Base::Raw(ch, glyph_role(ch))
        } else if ch.is_ascii_alphabetic() {
            self.loss(
                "operator_as_text",
                node,
                "alphabetic operator glyph has no TeX operator spelling",
            );
            Base::Text(ch)
        } else {
            self.loss(
                "operator_as_text",
                node,
                "operator glyph has no TeX spelling and becomes text",
            );
            Base::Text(ch)
        };
        let base_role = match &base {
            Base::Raw(_, role) | Base::Command(_, role) => Some(*role),
            Base::Text(_) => None,
        };
        let base_variant = MathVariant::Normal;
        let mut closers = 0usize;
        if let Some(base_role) = base_role
            && role != base_role
        {
            match role_command(role) {
                Some(command) => {
                    self.loss(
                        "role_wrapped",
                        node,
                        "operator role needs a TeX class wrapper",
                    );
                    self.command(command);
                    self.raw("{");
                    closers += 1;
                }
                None => self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                ),
            }
        } else if base_role.is_none() && role != MathRole::Ordinary {
            if let Some(command) = role_command(role) {
                self.loss(
                    "role_wrapped",
                    node,
                    "operator role needs a TeX class wrapper",
                );
                self.command(command);
                self.raw("{");
                closers += 1;
            } else {
                self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                );
            }
        }
        if variant != base_variant {
            let (command, approximate) = tex_variant_command(variant);
            if approximate {
                self.loss(
                    "variant_approx",
                    node,
                    format!("TeX subset approximates {variant:?} with \\{command}"),
                );
            }
            self.command(command);
            self.raw("{");
            closers += 1;
        }
        match base {
            Base::Raw(ch, _) => self.raw_char(ch),
            Base::Command(command, _) => self.command(command),
            Base::Text(ch) => {
                let mut single = String::new();
                single.push(ch);
                self.command("text");
                self.raw("{");
                self.raw(&escape_tex_raw_group(&single));
                self.raw("}");
            }
        }
        for _ in 0..closers {
            self.raw("}");
        }
    }

    fn write_glyph_as_operator(&mut self, node: &IrNode, glyph: char, role: MathRole) {
        if let Some(symbol) = symbol_command_for_role(glyph, role) {
            self.command(symbol);
            return;
        }
        if let Some(symbol) = symbol_command(glyph) {
            if role != glyph_role(glyph) {
                if let Some(class) = role_command(role) {
                    self.loss("role_wrapped", node, "glyph role needs a TeX class wrapper");
                    self.command(class);
                    self.raw("{");
                    self.command(symbol);
                    self.raw("}");
                    return;
                }
                self.loss(
                    "role_operator_unsupported",
                    node,
                    "TeX subset has no \\mathop class command",
                );
            }
            self.command(symbol);
        } else if is_ascii_safe_symbol(glyph) {
            self.raw_char(glyph);
        } else {
            let mut single = String::new();
            single.push(glyph);
            self.command("text");
            self.raw("{");
            self.raw(&escape_tex_raw_group(&single));
            self.raw("}");
        }
    }

    fn write_fraction(&mut self, node: &IrNode, numerator: &IrNode, denominator: &IrNode) {
        let presentation = &node.presentation;
        let bar = presentation.bar.unwrap_or(true);
        let display = presentation.display;
        let thickness = presentation.thickness;
        let align = presentation.align;
        if let Some(align) = align
            && thickness.is_none()
            && bar
        {
            if display != Some(true) {
                self.loss(
                    "fraction_align_forces_display",
                    node,
                    "TeX \\cfrac forces display style",
                );
            }
            self.command("cfrac");
            match align {
                Alignment::Left => self.raw("[l]"),
                Alignment::Right => self.raw("[r]"),
                Alignment::Center => {}
            }
            self.write_argument(numerator);
            self.write_argument(denominator);
            return;
        }
        if align.is_some() {
            self.loss(
                "fraction_align_dropped",
                node,
                "TeX subset supports numerator alignment only through \\cfrac",
            );
        }
        if thickness.is_none() && bar {
            let command = match display {
                None => "frac",
                Some(true) => "dfrac",
                Some(false) => "tfrac",
            };
            self.command(command);
            self.write_argument(numerator);
            self.write_argument(denominator);
            return;
        }
        if thickness.is_none() && !bar && display.is_none() {
            self.loss(
                "fraction_thickness_normalized",
                node,
                "TeX \\genfrac spells a barless fraction with zero thickness",
            );
        }
        let thickness_value = thickness.unwrap_or(0.0);
        if thickness.is_some() && (bar != (thickness_value > 0.0)) {
            self.loss(
                "fraction_bar_approx",
                node,
                "TeX \\genfrac derives rule visibility from thickness",
            );
        }
        let style = match display {
            None => "",
            Some(true) => "0",
            Some(false) => "1",
        };
        self.command("genfrac");
        self.raw("{}{}{");
        self.raw(&format!("{thickness_value}em"));
        self.raw("}{");
        self.raw(style);
        self.raw("}");
        self.write_argument(numerator);
        self.write_argument(denominator);
    }

    fn write_radical(&mut self, node: &IrNode, radicand: &IrNode, degree: &Option<Box<IrNode>>) {
        self.command("sqrt");
        if let Some(degree) = degree {
            self.raw("[");
            if matches!(degree.kind, NodeKind::Row { .. })
                && !has_wrapping_presentation(&degree.presentation)
            {
                if let NodeKind::Row { children } = &degree.kind {
                    self.write_break_hint(degree);
                    self.record_nonwrapping_losses(degree);
                    self.write_children(children);
                }
            } else {
                self.write_atom(degree);
            }
            self.raw("]");
        }
        self.write_argument(radicand);
        let _ = node;
    }

    fn write_scripts(
        &mut self,
        node: &IrNode,
        base: &IrNode,
        superscript: &Option<Box<IrNode>>,
        subscript: &Option<Box<IrNode>>,
        limits: LimitsPlacement,
    ) {
        if matches!(base.kind, NodeKind::SizeMode { .. }) {
            self.loss(
                "script_base_grouped",
                node,
                "style switch cannot be a script base without braces",
            );
            self.raw("{");
            self.write_atom(base);
            self.raw("}");
        } else {
            self.write_atom(base);
        }
        match limits {
            LimitsPlacement::Auto => {}
            LimitsPlacement::Forced => {
                self.command("limits");
            }
            LimitsPlacement::Suppressed => {
                self.command("nolimits");
            }
        }
        if let Some(subscript) = subscript {
            self.raw("_");
            self.write_argument(subscript);
        }
        if let Some(superscript) = superscript {
            if let NodeKind::Operator { symbol, .. } = &superscript.kind
                && symbol == "′"
                && !has_wrapping_presentation(&superscript.presentation)
                && superscript.presentation.size.is_none()
                && superscript.presentation.cramped != Some(true)
            {
                self.record_nonwrapping_losses(superscript);
                self.raw("'");
            } else {
                self.raw("^");
                self.write_argument(superscript);
            }
        }
    }

    fn write_large_operator(&mut self, node: &IrNode, symbol: char, limits_default: bool) {
        let mapped = match symbol {
            '∑' => Some(("sum", true)),
            '∏' => Some(("prod", true)),
            '∐' => Some(("coprod", true)),
            '⋃' => Some(("bigcup", true)),
            '⋂' => Some(("bigcap", true)),
            '⨁' => Some(("bigoplus", true)),
            '⨂' => Some(("bigotimes", true)),
            '⋁' => Some(("bigvee", true)),
            '⋀' => Some(("bigwedge", true)),
            '⨄' => Some(("biguplus", true)),
            '⨆' => Some(("bigsqcup", true)),
            '⨀' => Some(("bigodot", true)),
            '∫' => Some(("int", false)),
            '∬' => Some(("iint", false)),
            '∭' => Some(("iiint", false)),
            '∮' => Some(("oint", false)),
            '∯' => Some(("oiint", false)),
            '∰' => Some(("oiiint", false)),
            _ => None,
        };
        if let Some((command, expected_limits)) = mapped {
            if limits_default != expected_limits {
                self.loss(
                    "limits_default_approx",
                    node,
                    "TeX large operator fixes limits placement",
                );
            }
            self.command(command);
        } else {
            self.loss(
                "large_operator_approx",
                node,
                "TeX subset has no large operator command for this symbol",
            );
            self.write_glyph_as_operator(node, symbol, MathRole::Operator);
        }
    }

    fn write_operator_name(
        &mut self,
        node: &IrNode,
        name: &str,
        limits_default: bool,
        role: MathRole,
    ) {
        if role == MathRole::Binary && name == "mod" && !limits_default {
            self.command("bmod");
            return;
        }
        if role == MathRole::Operator {
            if let Some(command) = operator_tex_command(name, limits_default) {
                self.command(command);
                return;
            }
            self.command("operatorname");
            if limits_default {
                self.raw("*");
            }
            self.raw("{");
            self.raw(&escape_tex_raw_group(name));
            self.raw("}");
            return;
        }
        self.loss(
            "operator_name_role_wrapped",
            node,
            "TeX operator name with a non-operator role needs a class wrapper",
        );
        if let Some(command) = role_command(role) {
            self.command(command);
            self.raw("{");
        } else {
            self.loss(
                "role_operator_unsupported",
                node,
                "TeX subset has no \\mathop class command",
            );
        }
        self.command("operatorname");
        if limits_default {
            self.raw("*");
        }
        self.raw("{");
        self.raw(&escape_tex_raw_group(name));
        self.raw("}");
        if role_command(role).is_some() {
            self.raw("}");
        }
    }

    fn write_fenced(
        &mut self,
        node: &IrNode,
        left: DelimiterSpec,
        body: &IrNode,
        right: DelimiterSpec,
        middle: &[mathwright_ir::FencedMiddle],
    ) {
        if let Some(size) = node.presentation.delimiter_size
            && size != DelimiterSize::Auto
        {
            self.loss(
                "fenced_delimiter_size_ignored",
                node,
                "TeX \\left and \\right do not encode fixed or relative delimiter size",
            );
        }
        if middle.is_empty()
            && self
                .try_write_fraction_fence(node, left, body, right)
                .is_ok()
        {
            return;
        }
        self.command("left");
        self.write_fenced_delimiter(node, left);
        self.raw(" ");
        self.write_sequence(body);
        for part in middle {
            self.raw(" ");
            if let Some(glyph) = part.delimiter.glyph {
                self.command("middle");
                if let Some(token) = delimiter_source(glyph) {
                    self.push_token(token);
                } else {
                    self.loss(
                        "middle_delimiter_dropped",
                        node,
                        "middle delimiter has no TeX delimiter spelling",
                    );
                }
                self.raw(" ");
                self.write_sequence(&part.body);
            } else {
                self.loss(
                    "middle_delimiter_dropped",
                    node,
                    "invisible middle delimiter is dropped",
                );
                self.write_sequence(&part.body);
            }
        }
        self.raw(" ");
        self.command("right");
        self.write_fenced_delimiter(node, right);
    }

    fn try_write_fraction_fence(
        &mut self,
        node: &IrNode,
        left: DelimiterSpec,
        body: &IrNode,
        right: DelimiterSpec,
    ) -> Result<(), ()> {
        let NodeKind::Fraction {
            numerator,
            denominator,
        } = &body.kind
        else {
            return Err(());
        };
        if has_wrapping_presentation(&body.presentation)
            || !body.extensions.is_empty()
            || body.presentation.cramped == Some(true)
            || body.presentation.size.is_some()
        {
            return Err(());
        }
        let p = &body.presentation;
        let bar = p.bar.unwrap_or(true);
        let display = p.display;
        let thickness = p.thickness;
        if p.align.is_some() {
            return Err(());
        }
        if left.glyph == Some('(') && right.glyph == Some(')') && !bar && thickness.is_none() {
            let command = match display {
                None => "binom",
                Some(true) => "dbinom",
                Some(false) => "tbinom",
            };
            self.record_nonwrapping_losses(body);
            self.command(command);
            self.write_argument(numerator);
            self.write_argument(denominator);
            return Ok(());
        }
        if left.glyph.is_none() && right.glyph.is_none() {
            return Err(());
        }
        if thickness.is_none() && !bar {
            return Err(());
        }
        let left_raw = genfrac_delimiter_raw(left.glyph)?;
        let right_raw = genfrac_delimiter_raw(right.glyph)?;
        if thickness.is_some() && (bar != (thickness.unwrap_or(0.0) > 0.0)) {
            return Err(());
        }
        let style = match display {
            None => "",
            Some(true) => "0",
            Some(false) => "1",
        };
        let thickness_text = match thickness {
            Some(value) => format!("{value}em"),
            None => String::new(),
        };
        self.record_nonwrapping_losses(body);
        self.command("genfrac");
        self.raw("{");
        self.raw(&left_raw);
        self.raw("}{");
        self.raw(&right_raw);
        self.raw("}{");
        self.raw(&thickness_text);
        self.raw("}{");
        self.raw(style);
        self.raw("}");
        self.write_argument(numerator);
        self.write_argument(denominator);
        let _ = node;
        Ok(())
    }

    fn write_fenced_delimiter(&mut self, node: &IrNode, delimiter: DelimiterSpec) {
        if let Some(glyph) = delimiter.glyph {
            if let Some(token) = delimiter_source(glyph) {
                self.push_token(token);
            } else {
                self.loss(
                    "delimiter_as_operator",
                    node,
                    "delimiter has no TeX \\left or \\right spelling",
                );
                self.raw(".");
            }
        } else {
            self.raw(".");
        }
    }

    fn write_delimiter(&mut self, node: &IrNode, glyph: char, role: MathRole) {
        if node.presentation.horizontal == Some(true) {
            self.loss(
                "delimiter_horizontal_ignored",
                node,
                "TeX fixed delimiter commands do not stretch horizontally",
            );
        }
        let scale = node.presentation.size.unwrap_or(1.0);
        let (base, exact) = match_tex_big_command(scale);
        if !exact {
            self.loss(
                "delimiter_size_approx",
                node,
                format!("TeX big delimiter command approximates scale {scale}"),
            );
        }
        if delimiter_source(glyph).is_none() {
            self.loss(
                "delimiter_as_operator",
                node,
                "fixed delimiter glyph has no TeX \\big spelling",
            );
            self.write_glyph_as_operator(node, glyph, role);
            return;
        }
        let role_delta = role != glyph_role(glyph);
        let modifier = if role_delta {
            match role {
                MathRole::Opening => "l",
                MathRole::Closing => "r",
                MathRole::Relation => "m",
                _ => {
                    self.loss(
                        "delimiter_role_ignored",
                        node,
                        "TeX \\big modifier has no equivalent for this delimiter role",
                    );
                    ""
                }
            }
        } else {
            ""
        };
        if modifier.is_empty() {
            self.command(base);
        } else {
            let name = format!("{base}{modifier}");
            self.command(&name);
        }
        if let Some(token) = delimiter_source(glyph) {
            self.push_token(token);
        }
    }

    fn write_accent(&mut self, node: &IrNode, base: &IrNode, accent: &AccentSpec) {
        if let Some(scale) = node.presentation.accent_scale {
            self.loss(
                "accent_scale_ignored",
                node,
                format!("TeX subset has no accent scale command for factor {scale}"),
            );
        }
        let command = match accent {
            AccentSpec::Above('\u{0302}') => Some("hat"),
            AccentSpec::Above('\u{0303}') => Some("tilde"),
            AccentSpec::Above('\u{0301}') => Some("acute"),
            AccentSpec::Above('\u{0300}') => Some("grave"),
            AccentSpec::Above('\u{0306}') => Some("breve"),
            AccentSpec::Above('\u{030C}') => Some("check"),
            AccentSpec::Above('\u{030A}') => Some("mathring"),
            AccentSpec::StretchAbove('\u{0302}') => Some("widehat"),
            AccentSpec::StretchAbove('\u{0303}') => Some("widetilde"),
            AccentSpec::StretchAbove('→') => Some("overrightarrow"),
            AccentSpec::StretchAbove('←') => Some("overleftarrow"),
            AccentSpec::StretchAbove('↔') => Some("overleftrightarrow"),
            AccentSpec::Overline => Some("overline"),
            AccentSpec::Underline => Some("underline"),
            AccentSpec::Bar => Some("bar"),
            AccentSpec::ArrowAbove => Some("vec"),
            AccentSpec::Dots { count: 1 } => Some("dot"),
            AccentSpec::Dots { count: 2 } => Some("ddot"),
            AccentSpec::Dots { count: 3 } => Some("dddot"),
            _ => None,
        };
        if let Some(command) = command {
            self.command(command);
            self.write_argument(base);
            return;
        }
        match accent {
            AccentSpec::Above(ch) => {
                self.command("overset");
                self.write_mark_argument(node, *ch);
                self.write_argument(base);
                self.loss(
                    "accent_approx",
                    node,
                    "unknown above accent is emitted as \\overset",
                );
            }
            AccentSpec::StretchAbove(ch) => {
                self.command("overset");
                self.write_mark_argument(node, *ch);
                self.write_argument(base);
                self.loss(
                    "accent_approx",
                    node,
                    "unknown stretch accent is emitted as \\overset",
                );
            }
            AccentSpec::Below(ch) | AccentSpec::StretchBelow(ch) => {
                self.command("underset");
                self.write_mark_argument(node, *ch);
                self.write_argument(base);
                self.loss(
                    "accent_below_approx",
                    node,
                    "TeX subset has no below accent command and uses \\underset",
                );
            }
            _ => {}
        }
    }

    fn write_mark_argument(&mut self, _node: &IrNode, ch: char) {
        self.raw("{");
        self.command("text");
        self.raw("{");
        let mut single = String::new();
        single.push(ch);
        self.raw(&escape_tex_raw_group(&single));
        self.raw("}");
        self.raw("}");
    }

    fn write_brace(
        &mut self,
        node: &IrNode,
        body: &IrNode,
        annotation: &Option<Box<IrNode>>,
        over: bool,
    ) {
        let command = if over { "overbrace" } else { "underbrace" };
        self.command(command);
        self.write_argument(body);
        if let Some(annotation) = annotation {
            self.loss(
                "brace_annotation_as_script",
                node,
                "TeX parser stores brace annotation as a script",
            );
            if over {
                self.raw("^");
            } else {
                self.raw("_");
            }
            self.write_argument(annotation);
        }
    }

    fn write_text(&mut self, node: &IrNode, text: &str) {
        let style = node.presentation.text_style.unwrap_or(TextStyle::NORMAL);
        if style == TextStyle::NORMAL {
            let mut chars = text.chars();
            if let (Some(ch), None) = (chars.next(), chars.next())
                && let Some(command) = text_command(ch)
            {
                self.command(command);
                return;
            }
        }
        let command = if style.mono && !style.bold && !style.italic {
            "texttt"
        } else if style.bold && !style.italic && !style.mono {
            "textbf"
        } else if style.italic && !style.bold && !style.mono {
            "textit"
        } else if !style.bold && !style.italic && !style.mono {
            "text"
        } else {
            self.loss(
                "text_style_partial",
                node,
                "TeX subset has no combined bold, italic and monospace text command",
            );
            if style.bold {
                "textbf"
            } else if style.italic {
                "textit"
            } else {
                "texttt"
            }
        };
        self.command(command);
        self.raw("{");
        self.raw(&escape_tex_raw_group(text));
        self.raw("}");
    }

    fn write_size_mode(
        &mut self,
        node: &IrNode,
        body: &IrNode,
        display: bool,
        script_level: u8,
        cramped: bool,
    ) {
        if cramped {
            self.loss(
                "cramped_ignored",
                node,
                "TeX subset has no cramped style command",
            );
        }
        let command = if display {
            "displaystyle"
        } else {
            match script_level {
                0 => "textstyle",
                1 => "scriptstyle",
                _ => "scriptscriptstyle",
            }
        };
        self.command(command);
        self.raw(" ");
        self.write_sequence(body);
    }

    fn write_space(&mut self, node: &IrNode, em: f64) {
        const COMMANDS: [(&str, f64); 7] = [
            ("!", -3.0 / 18.0),
            (",", 3.0 / 18.0),
            (":", 4.0 / 18.0),
            (";", 5.0 / 18.0),
            (" ", 1.0 / 3.0),
            ("quad", 1.0),
            ("qquad", 2.0),
        ];
        for (name, value) in COMMANDS {
            if (value - em).abs() < 1e-9 {
                self.command(name);
                return;
            }
        }
        if (0.5 - em).abs() < 1e-9 {
            self.loss(
                "space_decomposed",
                node,
                "0.5em space is decomposed into ~ and \\,",
            );
            self.raw_atom("~");
            self.command(",");
            return;
        }
        let mut best = COMMANDS[0];
        let mut best_distance = f64::INFINITY;
        for candidate in COMMANDS {
            let distance = (candidate.1 - em).abs();
            if distance < best_distance {
                best = candidate;
                best_distance = distance;
            }
        }
        self.loss(
            "space_approx",
            node,
            format!("TeX spacing command approximates {em}em"),
        );
        self.command(best.0);
    }

    fn write_grid(
        &mut self,
        node: &IrNode,
        kind: GridKind,
        columns: &[Alignment],
        rows: &[Vec<IrNode>],
        augment: Option<u32>,
    ) {
        if augment.is_some() {
            self.loss(
                "grid_augment_ignored",
                node,
                "TeX array column rules are not represented in Math IR output",
            );
        }
        if node.presentation.row_gap.is_some() || node.presentation.column_gap.is_some() {
            self.loss(
                "grid_gap_ignored",
                node,
                "TeX environments do not encode explicit row or column gaps",
            );
        }
        match kind {
            GridKind::Substack => {
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "substack has no column alignment syntax",
                    );
                }
                self.command("substack");
                self.raw("{");
                self.write_grid_body(rows);
                self.raw("}");
            }
            GridKind::Cases { display } => {
                if node.presentation.reverse == Some(true) {
                    self.loss(
                        "cases_reverse_ignored",
                        node,
                        "TeX subset has no right-braced cases environment",
                    );
                }
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "cases alignment is fixed by the environment",
                    );
                }
                let name = if display { "dcases" } else { "cases" };
                self.write_environment(name, None, rows);
            }
            GridKind::Aligned => {
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "aligned alignment is fixed by the environment",
                    );
                }
                self.write_environment("aligned", None, rows);
            }
            GridKind::AlignedAt { columns: pairs } => {
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "alignedat alignment is fixed by the column pair count",
                    );
                }
                if (1..=32).contains(&pairs) {
                    self.write_environment("alignedat", Some(&pairs.to_string()), rows);
                } else {
                    self.loss(
                        "alignedat_columns_approx",
                        node,
                        "alignedat column pairs must be in 1..=32 and fall back to aligned",
                    );
                    self.write_environment("aligned", None, rows);
                }
            }
            GridKind::Gathered => {
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "gathered center alignment is fixed by the environment",
                    );
                }
                self.write_environment("gathered", None, rows);
            }
            GridKind::Array => {
                if !columns.is_empty() || rows.iter().any(|row| !row.is_empty()) {
                    let max_columns = rows.iter().map(Vec::len).max().unwrap_or(0);
                    let mut spec = String::new();
                    for alignment in columns {
                        spec.push(alignment_char(*alignment));
                    }
                    if spec.is_empty() {
                        self.loss(
                            "grid_columns_defaulted",
                            node,
                            "array without column alignments defaults to left columns",
                        );
                        for _ in 0..max_columns.max(1) {
                            spec.push('l');
                        }
                    } else if columns.len() < max_columns {
                        self.loss(
                            "grid_columns_padded",
                            node,
                            "array column specification is padded with left columns",
                        );
                        while spec.chars().count() < max_columns {
                            spec.push('l');
                        }
                    }
                    if spec.is_empty() {
                        spec.push('l');
                    }
                    self.write_environment("array", Some(&spec), rows);
                    return;
                }
                self.loss(
                    "grid_columns_defaulted",
                    node,
                    "array without column alignments defaults to one left column",
                );
                self.write_environment("array", Some("l"), rows);
            }
            GridKind::Matrix { left, right } => {
                if !columns.is_empty() {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "matrix alignment is fixed by the environment",
                    );
                }
                let name = match (left, right) {
                    (None, None) => Some("matrix"),
                    (Some('('), Some(')')) => Some("pmatrix"),
                    (Some('['), Some(']')) => Some("bmatrix"),
                    (Some('{'), Some('}')) => Some("Bmatrix"),
                    (Some('|'), Some('|')) => Some("vmatrix"),
                    (Some('‖'), Some('‖')) => Some("Vmatrix"),
                    _ => None,
                };
                if let Some(name) = name {
                    self.write_environment(name, None, rows);
                    return;
                }
                self.loss(
                    "matrix_delimiters_wrapped",
                    node,
                    "matrix delimiters without a named TeX environment use \\left and \\right around matrix",
                );
                self.command("left");
                if let Some(glyph) = left {
                    if let Some(token) = delimiter_source(glyph) {
                        self.push_token(token);
                    } else {
                        self.loss(
                            "delimiter_as_operator",
                            node,
                            "matrix left delimiter has no TeX spelling",
                        );
                        self.raw(".");
                    }
                } else {
                    self.raw(".");
                }
                self.raw(" ");
                self.write_environment("matrix", None, rows);
                self.raw(" ");
                self.command("right");
                if let Some(glyph) = right {
                    if let Some(token) = delimiter_source(glyph) {
                        self.push_token(token);
                    } else {
                        self.loss(
                            "delimiter_as_operator",
                            node,
                            "matrix right delimiter has no TeX spelling",
                        );
                        self.raw(".");
                    }
                } else {
                    self.raw(".");
                }
            }
        }
    }

    fn write_environment(&mut self, name: &str, argument: Option<&str>, rows: &[Vec<IrNode>]) {
        self.command("begin");
        self.raw("{");
        self.raw(name);
        self.raw("}");
        if let Some(argument) = argument {
            self.raw("{");
            self.raw(argument);
            self.raw("}");
        }
        self.raw(" ");
        self.write_grid_body(rows);
        self.raw(" ");
        self.command("end");
        self.raw("{");
        self.raw(name);
        self.raw("}");
    }

    fn write_grid_body(&mut self, rows: &[Vec<IrNode>]) {
        for (row_index, row) in rows.iter().enumerate() {
            if row_index > 0 {
                self.raw(" \\\\ ");
            }
            for (cell_index, cell) in row.iter().enumerate() {
                if cell_index > 0 {
                    self.raw(" & ");
                }
                self.write_sequence(cell);
            }
        }
    }

    fn write_over(&mut self, node: &IrNode, annotation: &IrNode, base: &IrNode, role: MathRole) {
        let command = match role {
            MathRole::Ordinary => "overset",
            MathRole::Relation => "stackrel",
            _ => {
                self.loss(
                    "over_role_wrapped",
                    node,
                    "\\overset role needs a class wrapper",
                );
                if let Some(class_command) = role_command(role) {
                    self.command(class_command);
                    self.raw("{");
                    self.command("overset");
                    self.write_argument(annotation);
                    self.write_argument(base);
                    self.raw("}");
                    return;
                }
                "overset"
            }
        };
        self.command(command);
        self.write_argument(annotation);
        self.write_argument(base);
    }

    fn write_under(&mut self, node: &IrNode, annotation: &IrNode, base: &IrNode, role: MathRole) {
        if role != MathRole::Ordinary {
            self.loss(
                "under_role_wrapped",
                node,
                "\\underset role needs a class wrapper",
            );
            if let Some(class_command) = role_command(role) {
                self.command(class_command);
                self.raw("{");
                self.command("underset");
                self.write_argument(annotation);
                self.write_argument(base);
                self.raw("}");
                return;
            }
        }
        self.command("underset");
        self.write_argument(annotation);
        self.write_argument(base);
    }

    fn write_frame(
        &mut self,
        node: &IrNode,
        body: &IrNode,
        background: Option<IrColor>,
        padding: Option<f64>,
        border: bool,
    ) {
        match (background, border) {
            (Some(color), false) => {
                if let Some(padding) = padding
                    && (padding - 0.12).abs() > 1e-9
                {
                    self.loss(
                        "frame_padding_ignored",
                        node,
                        format!("TeX \\colorbox fixes inner padding instead of {padding}"),
                    );
                }
                if padding.is_none() {
                    self.loss(
                        "frame_padding_ignored",
                        node,
                        "TeX \\colorbox adds default inner padding",
                    );
                }
                self.command("colorbox");
                self.raw("{");
                self.push_hex_color(color);
                self.raw("}");
                self.write_argument(body);
            }
            (None, true) => {
                if let Some(padding) = padding {
                    self.loss(
                        "frame_padding_ignored",
                        node,
                        format!("TeX \\boxed has fixed padding instead of {padding}"),
                    );
                }
                self.command("boxed");
                self.write_argument(body);
            }
            (Some(color), true) => {
                self.loss(
                    "frame_split",
                    node,
                    "TeX emits separate \\colorbox and \\boxed frames",
                );
                self.command("colorbox");
                self.raw("{");
                self.push_hex_color(color);
                self.raw("}");
                self.raw("{");
                self.command("boxed");
                self.write_argument(body);
                self.raw("}");
            }
            (None, false) => {
                self.loss(
                    "frame_dropped",
                    node,
                    "TeX subset has no frame without border or background",
                );
                self.write_atom(body);
            }
        }
    }

    fn write_strike(&mut self, node: &IrNode, body: &IrNode, kind: StrikeKind) {
        let both = node.presentation.cross == Some(true) || matches!(kind, StrikeKind::Cross);
        let reverse =
            node.presentation.inverted == Some(true) || matches!(kind, StrikeKind::Reverse);
        let command = if both {
            "xcancel"
        } else if reverse {
            "bcancel"
        } else {
            "cancel"
        };
        if node.presentation.length_percent.is_some()
            || node.presentation.length_em.is_some()
            || node.presentation.angle.is_some()
            || node.presentation.stroke_width.is_some()
            || node.presentation.stroke_color.is_some()
        {
            self.loss(
                "strike_geometry_ignored",
                node,
                "TeX strike commands do not encode diagonal geometry or stroke style",
            );
        }
        self.command(command);
        self.write_argument(body);
    }

    fn write_phantom(&mut self, node: &IrNode, body: &IrNode, mode: mathwright_ir::PhantomMode) {
        let command = match mode {
            mathwright_ir::PhantomMode::Full => "phantom",
            mathwright_ir::PhantomMode::Horizontal => "hphantom",
            mathwright_ir::PhantomMode::Vertical => "vphantom",
        };
        self.command(command);
        self.write_argument(body);
        let _ = node;
    }

    fn write_smash(&mut self, _node: &IrNode, body: &IrNode, mode: mathwright_ir::SmashMode) {
        self.command("smash");
        match mode {
            mathwright_ir::SmashMode::Both => {}
            mathwright_ir::SmashMode::Top => self.raw("[t]"),
            mathwright_ir::SmashMode::Bottom => self.raw("[b]"),
        }
        self.write_argument(body);
    }

    fn write_lap(&mut self, _node: &IrNode, body: &IrNode, align: Alignment) {
        let command = match align {
            Alignment::Center => "mathclap",
            Alignment::Right => "mathllap",
            Alignment::Left => "mathrlap",
        };
        self.command(command);
        self.write_argument(body);
    }

    fn write_stretchy_arrow(
        &mut self,
        node: &IrNode,
        symbol: char,
        above: &IrNode,
        below: &Option<Box<IrNode>>,
    ) {
        let command = match symbol {
            '→' => Some("xrightarrow"),
            '←' => Some("xleftarrow"),
            '↔' => Some("xleftrightarrow"),
            _ => None,
        };
        if let Some(command) = command {
            self.command(command);
            if let Some(below) = below {
                self.raw("[");
                self.write_sequence(below);
                self.raw("]");
            }
            self.write_argument(above);
            return;
        }
        self.loss(
            "stretchy_arrow_approx",
            node,
            "TeX subset has stretch arrow commands only for →, ← and ↔",
        );
        if let Some(below) = below {
            self.command("underset");
            self.write_argument(below);
            self.raw("{");
        }
        self.command("overset");
        self.write_argument(above);
        self.raw("{");
        self.write_glyph_as_operator(node, symbol, MathRole::Relation);
        self.raw("}");
        if below.is_some() {
            self.raw("}");
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn write_attach(
        &mut self,
        node: &IrNode,
        base: &IrNode,
        top: Option<&IrNode>,
        bottom: Option<&IrNode>,
        top_left: Option<&IrNode>,
        bottom_left: Option<&IrNode>,
        top_right: Option<&IrNode>,
        bottom_right: Option<&IrNode>,
    ) {
        if top_left.is_some()
            || bottom_left.is_some()
            || top_right.is_some()
            || bottom_right.is_some()
        {
            self.loss(
                "attach_corners_approximated",
                node,
                "TeX subset has no corner attachment placement",
            );
        }
        if top.is_none()
            && bottom.is_none()
            && top_left.is_none()
            && bottom_left.is_none()
            && top_right.is_none()
            && bottom_right.is_none()
        {
            self.loss(
                "attach_as_over_under",
                node,
                "TeX subset has no empty attachment node",
            );
        }
        let mut top_nodes: Vec<&IrNode> = Vec::new();
        if let Some(node) = top_left {
            top_nodes.push(node);
        }
        if let Some(node) = top {
            top_nodes.push(node);
        }
        if let Some(node) = top_right {
            top_nodes.push(node);
        }
        let mut bottom_nodes: Vec<&IrNode> = Vec::new();
        if let Some(node) = bottom_left {
            bottom_nodes.push(node);
        }
        if let Some(node) = bottom {
            bottom_nodes.push(node);
        }
        if let Some(node) = bottom_right {
            bottom_nodes.push(node);
        }
        if !top_nodes.is_empty() || !bottom_nodes.is_empty() {
            self.loss(
                "attach_as_over_under",
                node,
                "TeX represents top and bottom attachments with \\overset and \\underset",
            );
        }
        if !bottom_nodes.is_empty() {
            self.command("underset");
            self.write_annotations(&bottom_nodes);
            self.raw("{");
        }
        if !top_nodes.is_empty() {
            self.command("overset");
            self.write_annotations(&top_nodes);
            self.raw("{");
        }
        self.write_atom(base);
        if !top_nodes.is_empty() {
            self.raw("}");
        }
        if !bottom_nodes.is_empty() {
            self.raw("}");
        }
    }

    fn write_annotations(&mut self, nodes: &[&IrNode]) {
        self.raw("{");
        for (index, node) in nodes.iter().enumerate() {
            if index > 0 {
                self.raw(" ");
            }
            self.write_sequence(node);
        }
        self.raw("}");
    }

    fn write_role_override(&mut self, node: &IrNode, role: MathRole, body: &IrNode) {
        if let Some(command) = role_command(role) {
            if role == MathRole::Fence {
                self.loss(
                    "role_fence_approx",
                    node,
                    "TeX subset has no separate fence role and uses \\mathopen",
                );
            }
            self.command(command);
            self.write_argument(body);
        } else {
            self.loss(
                "role_operator_unsupported",
                node,
                "TeX subset has no \\mathop class command",
            );
            self.command("mathord");
            self.write_argument(body);
        }
    }
}

fn pmod_inner(children: &[IrNode]) -> Option<&IrNode> {
    if children.len() != 6 {
        return None;
    }
    let is_plain =
        |node: &IrNode| node.presentation == Presentation::default() && node.extensions.is_empty();
    if !is_plain(&children[0])
        || !matches!(&children[0].kind, NodeKind::Space { em } if (em - 0.5).abs() < 1e-9)
    {
        return None;
    }
    let left_ok = matches!(
        &children[1].kind,
        NodeKind::Operator { symbol, variant, role }
            if symbol == "(" && *variant == MathVariant::Normal && *role == MathRole::Ordinary
    ) && is_plain(&children[1]);
    let name_ok = matches!(
        &children[2].kind,
        NodeKind::OperatorName { name, limits_default: false, role: MathRole::Ordinary }
            if name == "mod"
    ) && is_plain(&children[2]);
    let space_ok = is_plain(&children[3])
        && matches!(&children[3].kind, NodeKind::Space { em } if (em - 0.22).abs() < 1e-9);
    let right_ok = is_plain(&children[5])
        && matches!(
            &children[5].kind,
            NodeKind::Operator { symbol, variant, role }
                if symbol == ")" && *variant == MathVariant::Normal && *role == MathRole::Ordinary
        );
    if left_ok && name_ok && space_ok && right_ok {
        Some(&children[4])
    } else {
        None
    }
}

fn infix_atop_fraction(children: &[IrNode]) -> Option<(&IrNode, &IrNode)> {
    if children.len() != 1 {
        return None;
    }
    let child = &children[0];
    if has_wrapping_presentation(&child.presentation)
        || !child.extensions.is_empty()
        || child.presentation.cramped == Some(true)
        || child.presentation.size.is_some()
    {
        return None;
    }
    let expected = Presentation {
        bar: Some(false),
        ..Presentation::default()
    };
    if child.presentation != expected {
        return None;
    }
    if let NodeKind::Fraction {
        numerator,
        denominator,
    } = &child.kind
    {
        Some((numerator, denominator))
    } else {
        None
    }
}

fn match_tex_big_command(scale: f64) -> (&'static str, bool) {
    for (name, value) in [("big", 1.2), ("Big", 1.8), ("bigg", 2.4), ("Bigg", 3.0)] {
        if (scale - value).abs() < 1e-9 {
            return (name, true);
        }
    }
    let mut best = ("big", 1.2);
    let mut distance = f64::INFINITY;
    for (name, value) in [("big", 1.2), ("Big", 1.8), ("bigg", 2.4), ("Bigg", 3.0)] {
        let candidate = (scale - value).abs();
        if candidate < distance {
            distance = candidate;
            best = (name, value);
        }
    }
    let _ = best.1;
    (best.0, false)
}

fn genfrac_delimiter_raw(glyph: Option<char>) -> Result<String, ()> {
    let Some(glyph) = glyph else {
        return Ok(String::new());
    };
    if matches!(glyph, '(' | ')' | '[' | ']' | '|' | '/' | '<' | '>') {
        return Ok(glyph.to_string());
    }
    if glyph == '{' {
        return Ok("\\{".to_string());
    }
    if glyph == '}' {
        return Ok("\\}".to_string());
    }
    if let Some(token) = delimiter_source(glyph)
        && let Some(name) = token.strip_prefix('\\')
    {
        return Ok(format!("\\{name}"));
    }
    Err(())
}

fn is_large_operator_command(command: &str) -> bool {
    matches!(
        command,
        "sum"
            | "prod"
            | "coprod"
            | "int"
            | "iint"
            | "iiint"
            | "oint"
            | "bigcup"
            | "bigcap"
            | "bigoplus"
            | "bigotimes"
            | "bigvee"
            | "bigwedge"
            | "biguplus"
            | "bigsqcup"
    )
}

fn operator_tex_command(name: &str, limits_default: bool) -> Option<&'static str> {
    if limits_default {
        match name {
            "lim" => Some("lim"),
            "lim sup" => Some("limsup"),
            "lim inf" => Some("liminf"),
            "max" => Some("max"),
            "min" => Some("min"),
            "sup" => Some("sup"),
            "inf" => Some("inf"),
            "det" => Some("det"),
            "gcd" => Some("gcd"),
            "ker" => Some("ker"),
            _ => None,
        }
    } else {
        match name {
            "sin" => Some("sin"),
            "cos" => Some("cos"),
            "tan" => Some("tan"),
            "cot" => Some("cot"),
            "sec" => Some("sec"),
            "csc" => Some("csc"),
            "arcsin" => Some("arcsin"),
            "arccos" => Some("arccos"),
            "arctan" => Some("arctan"),
            "sinh" => Some("sinh"),
            "cosh" => Some("cosh"),
            "tanh" => Some("tanh"),
            "coth" => Some("coth"),
            "log" => Some("log"),
            "ln" => Some("ln"),
            "lg" => Some("lg"),
            "exp" => Some("exp"),
            "arg" => Some("arg"),
            "dim" => Some("dim"),
            "deg" => Some("deg"),
            "hom" => Some("hom"),
            "Pr" => Some("Pr"),
            _ => None,
        }
    }
}

fn alignment_char(alignment: Alignment) -> char {
    match alignment {
        Alignment::Left => 'l',
        Alignment::Center => 'c',
        Alignment::Right => 'r',
    }
}

// UnicodeMath writer is added below.

struct UnicodeMathWriter {
    out: String,
    losses: Vec<TextExportLoss>,
}

impl UnicodeMathWriter {
    fn new() -> Self {
        Self {
            out: String::new(),
            losses: Vec::new(),
        }
    }

    fn loss(&mut self, code: &'static str, node: &IrNode, message: impl Into<String>) {
        self.losses.push(TextExportLoss {
            code: code.to_string(),
            node_id: node.id,
            message: message.into(),
        });
    }

    fn raw(&mut self, text: &str) {
        self.out.push_str(text);
    }

    fn raw_char(&mut self, ch: char) {
        self.out.push(ch);
    }

    fn space(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with(' ') {
            self.out.push(' ');
        }
    }

    fn token(&mut self, token: &str) {
        if token.is_empty() {
            return;
        }
        if let (Some(last), Some(first)) = (self.out.chars().last(), token.chars().next())
            && last.is_ascii_alphanumeric()
            && first.is_ascii_alphanumeric()
        {
            self.out.push(' ');
        }
        self.out.push_str(token);
    }

    fn write_document(&mut self, document: &MathIrDocument) {
        let root = &document.expression;
        if matches!(root.kind, NodeKind::Row { .. }) {
            self.write_sequence(root);
        } else {
            self.loss(
                "root_row_wrapped",
                root,
                "UnicodeMath parser wraps the root expression in a row",
            );
            self.write_atom(root);
        }
    }

    fn record_presentation_losses(&mut self, node: &IrNode) {
        if !node.extensions.is_empty() {
            self.loss(
                "extensions_ignored",
                node,
                "extensions are not represented in UnicodeMath text",
            );
        }
        let presentation = &node.presentation;
        if presentation.color.is_some() {
            self.loss(
                "color_ignored",
                node,
                "UnicodeMath subset has no color syntax",
            );
        }
        if presentation.variant.is_some() {
            self.loss(
                "presentation_variant_ignored",
                node,
                "UnicodeMath subset has no style switch syntax",
            );
        }
        if presentation.size.is_some() && !matches!(node.kind, NodeKind::Delimiter { .. }) {
            self.loss(
                "presentation_size_ignored",
                node,
                "UnicodeMath subset has no scale syntax",
            );
        }
        if presentation.cramped == Some(true) {
            self.loss(
                "cramped_ignored",
                node,
                "UnicodeMath subset has no cramped style",
            );
        }
        if presentation.break_before.is_some() {
            self.loss(
                "break_hint_ignored",
                node,
                "UnicodeMath subset has no explicit line-break control",
            );
        }
    }

    fn write_sequence(&mut self, node: &IrNode) {
        if let NodeKind::Row { children } = &node.kind {
            self.record_presentation_losses(node);
            self.write_children(children);
        } else {
            self.write_atom(node);
        }
    }

    fn write_children(&mut self, children: &[IrNode]) {
        let mut index = 0usize;
        while index < children.len() {
            if index > 0 {
                self.space();
            }
            if let Some(close) = matching_paren_pair(children, index) {
                let open = &children[index];
                self.record_presentation_losses(open);
                self.loss(
                    "operator_parens_fenced",
                    open,
                    "UnicodeMath represents literal parentheses as a fenced group",
                );
                if let NodeKind::Operator { symbol, .. } = &children[index].kind {
                    self.raw(symbol);
                }
                self.write_children(&children[index + 1..close]);
                if let NodeKind::Operator { symbol, .. } = &children[close].kind {
                    self.raw(symbol);
                }
                index = close + 1;
            } else {
                self.write_atom(&children[index]);
                index += 1;
            }
        }
    }

    fn write_contents(&mut self, node: &IrNode) {
        if let NodeKind::Row { children } = &node.kind {
            self.record_presentation_losses(node);
            self.write_children(children);
        } else {
            self.write_atom(node);
        }
    }

    fn write_grouped(&mut self, node: &IrNode) {
        self.raw("{");
        self.write_contents(node);
        self.raw("}");
    }

    fn write_atom(&mut self, node: &IrNode) {
        self.record_presentation_losses(node);
        match &node.kind {
            NodeKind::Row { .. } => self.write_grouped(node),
            NodeKind::Identifier {
                text,
                variant,
                role,
            } => self.write_identifier(node, text, *variant, *role),
            NodeKind::Number {
                text,
                variant,
                role,
            } => self.write_number(node, text, *variant, *role),
            NodeKind::Operator {
                symbol,
                variant,
                role,
            } => self.write_operator(node, symbol, *variant, *role),
            NodeKind::Fraction {
                numerator,
                denominator,
            } => self.write_fraction(node, numerator, denominator),
            NodeKind::Radical { radicand, degree } => self.write_radical(node, radicand, degree),
            NodeKind::Scripts {
                base,
                superscript,
                subscript,
                limits,
            } => self.write_scripts(node, base, superscript, subscript, *limits),
            NodeKind::LargeOperator {
                symbol,
                limits_default,
            } => self.write_large_operator(node, *symbol, *limits_default),
            NodeKind::OperatorName {
                name,
                limits_default,
                role,
            } => self.write_operator_name(node, name, *limits_default, *role),
            NodeKind::Fenced {
                left,
                body,
                right,
                middle,
            } => self.write_fenced(node, *left, body, *right, middle),
            NodeKind::Delimiter { glyph, role } => {
                self.loss(
                    "delimiter_as_operator",
                    node,
                    "UnicodeMath has no standalone delimiter size syntax",
                );
                if node.presentation.size.is_some() || node.presentation.horizontal == Some(true) {
                    self.loss(
                        "delimiter_size_ignored",
                        node,
                        "UnicodeMath has no fixed delimiter size or stretch control",
                    );
                }
                let _ = role;
                self.write_fallback_delimiter(node, *glyph);
            }
            NodeKind::Accent { base, accent } => self.write_accent(node, base, accent),
            NodeKind::Brace {
                body,
                annotation,
                over,
            } => self.write_brace(node, body, annotation, *over),
            NodeKind::Text { text } => self.write_text(node, text),
            NodeKind::Style { body, variant } => {
                self.loss(
                    "style_ignored",
                    node,
                    format!("UnicodeMath subset has no style switch for {variant:?}"),
                );
                self.write_sequence(body);
            }
            NodeKind::SizeMode {
                body,
                display,
                script_level,
                cramped,
            } => {
                self.loss(
                    "size_mode_ignored",
                    node,
                    format!(
                        "UnicodeMath subset has no style switch for display={display}, script_level={script_level}, cramped={cramped}"
                    ),
                );
                self.write_sequence(body);
            }
            NodeKind::Space { em } => {
                self.loss(
                    "space_ignored",
                    node,
                    format!("UnicodeMath parser ignores explicit {em}em spacing"),
                );
            }
            NodeKind::Grid {
                kind,
                columns,
                rows,
                augment,
            } => self.write_grid(node, *kind, columns, rows, *augment),
            NodeKind::Over {
                annotation,
                base,
                role,
            } => {
                self.loss(
                    "over_as_script",
                    node,
                    format!("UnicodeMath approximates \\overset role {role:?} with a superscript"),
                );
                self.write_script_base(base);
                self.raw("^");
                self.write_script_argument(annotation);
            }
            NodeKind::Under {
                annotation,
                base,
                role,
            } => {
                self.loss(
                    "under_as_script",
                    node,
                    format!("UnicodeMath approximates \\underset role {role:?} with a subscript"),
                );
                self.write_script_base(base);
                self.raw("_");
                self.write_script_argument(annotation);
            }
            NodeKind::Frame {
                body,
                background,
                padding,
                border,
            } => {
                self.loss(
                    "frame_ignored",
                    node,
                    format!(
                        "UnicodeMath subset has no frame for border={border}, background={background:?}, padding={padding:?}"
                    ),
                );
                self.write_sequence(body);
            }
            NodeKind::Strike { body, kind } => {
                self.loss(
                    "strike_as_notation",
                    node,
                    format!("UnicodeMath emits {kind:?} strike as textual notation"),
                );
                let name = match strike_command(node, *kind) {
                    "xcancel" => "xcancel",
                    "bcancel" => "bcancel",
                    _ => "cancel",
                };
                self.raw(name);
                self.write_grouped(body);
            }
            NodeKind::Phantom { body, mode } => {
                self.loss(
                    "phantom_as_notation",
                    node,
                    format!("UnicodeMath emits {mode:?} phantom as textual notation"),
                );
                let name = match mode {
                    mathwright_ir::PhantomMode::Full => "phantom",
                    mathwright_ir::PhantomMode::Horizontal => "hphantom",
                    mathwright_ir::PhantomMode::Vertical => "vphantom",
                };
                self.raw(name);
                self.write_grouped(body);
            }
            NodeKind::Smash { body, mode } => {
                self.loss(
                    "smash_as_notation",
                    node,
                    format!("UnicodeMath emits {mode:?} smash as textual notation"),
                );
                self.raw("smash");
                self.write_grouped(body);
            }
            NodeKind::Lap { body, align } => {
                self.loss(
                    "lap_ignored",
                    node,
                    format!("UnicodeMath has no zero-width lap for alignment {align:?}"),
                );
                self.write_sequence(body);
            }
            NodeKind::StretchyArrow {
                symbol,
                above,
                below,
            } => {
                self.loss(
                    "stretchy_arrow_as_script",
                    node,
                    "UnicodeMath emits a stretchy arrow as an operator with scripts",
                );
                self.write_arrow_token(node, *symbol);
                self.raw("^");
                self.write_script_argument(above);
                if let Some(below) = below {
                    self.raw("_");
                    self.write_script_argument(below);
                }
            }
            NodeKind::Color { color, body } => {
                self.loss(
                    "color_ignored",
                    node,
                    format!("UnicodeMath subset has no color syntax for {color:?}"),
                );
                self.write_sequence(body);
            }
            NodeKind::Attach {
                base,
                top,
                bottom,
                top_left,
                bottom_left,
                top_right,
                bottom_right,
            } => {
                self.loss(
                    "attach_as_notation",
                    node,
                    "UnicodeMath emits corner and limit attachments as textual notation",
                );
                self.raw("attach");
                self.raw("{");
                self.write_contents(base);
                for attachment in [
                    top.as_deref(),
                    bottom.as_deref(),
                    top_left.as_deref(),
                    bottom_left.as_deref(),
                    top_right.as_deref(),
                    bottom_right.as_deref(),
                ]
                .into_iter()
                .flatten()
                {
                    self.raw(", ");
                    self.write_contents(attachment);
                }
                self.raw("}");
            }
            NodeKind::Middle { glyph } => {
                self.loss(
                    "delimiter_as_operator",
                    node,
                    "standalone middle delimiter has no UnicodeMath syntax",
                );
                self.write_fallback_delimiter(node, *glyph);
            }
            NodeKind::RoleOverride { role, body } => {
                self.loss(
                    "role_override_ignored",
                    node,
                    format!("UnicodeMath has no class override for role {role:?}"),
                );
                self.write_sequence(body);
            }
            NodeKind::Group { body } => {
                self.loss(
                    "group_ignored",
                    node,
                    "UnicodeMath has no semantic grouping node",
                );
                self.write_sequence(body);
            }
        }
    }

    fn write_identifier(
        &mut self,
        node: &IrNode,
        text: &str,
        variant: MathVariant,
        role: MathRole,
    ) {
        if role != MathRole::Ordinary {
            self.loss(
                "role_ignored",
                node,
                format!("UnicodeMath identifiers have fixed role ordinary, not {role:?}"),
            );
        }
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            self.loss(
                "identifier_split",
                node,
                "empty identifier text becomes an empty group",
            );
            self.raw("{}");
            return;
        }
        if chars.len() > 1 {
            self.loss(
                "identifier_split",
                node,
                "multi-character identifier is split into single characters",
            );
        }
        for (index, ch) in chars.iter().enumerate() {
            if index > 0 {
                self.space();
            }
            self.write_identifier_char(node, *ch, variant);
        }
    }

    fn write_identifier_char(&mut self, node: &IrNode, ch: char, variant: MathVariant) {
        if ch.is_ascii_alphabetic() {
            if variant != MathVariant::Italic {
                self.loss(
                    "identifier_variant_ignored",
                    node,
                    format!("UnicodeMath plain letters are italic, not {variant:?}"),
                );
            }
            self.token(&ch.to_string());
        } else if ch.is_alphabetic() {
            let expected = if is_greek(ch) {
                greek_default_variant(ch)
            } else {
                MathVariant::Italic
            };
            if variant != expected {
                self.loss(
                    "identifier_variant_ignored",
                    node,
                    format!("UnicodeMath alphabetic glyph has fixed variant {expected:?}"),
                );
            }
            self.token(&ch.to_string());
        } else if ch.is_ascii_digit() {
            self.loss(
                "identifier_as_number",
                node,
                "digit identifier text becomes a UnicodeMath number",
            );
            self.token(&ch.to_string());
        } else if is_operator_character(ch) && !matches!(ch, '(' | ')' | '[' | ']' | '|') {
            self.loss(
                "identifier_as_operator",
                node,
                "non-letter identifier becomes a UnicodeMath operator",
            );
            self.token(&ch.to_string());
        } else {
            self.loss(
                "identifier_as_name",
                node,
                "non-letter identifier has no UnicodeMath spelling and becomes a name",
            );
            let name = us_symbol_name(ch);
            self.token(&name);
        }
    }

    fn write_number(&mut self, node: &IrNode, text: &str, variant: MathVariant, role: MathRole) {
        if variant != MathVariant::Normal {
            self.loss(
                "number_variant_ignored",
                node,
                format!("UnicodeMath numbers are upright, not {variant:?}"),
            );
        }
        if role != MathRole::Ordinary {
            self.loss(
                "role_ignored",
                node,
                format!("UnicodeMath numbers have role ordinary, not {role:?}"),
            );
        }
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            self.loss(
                "number_split",
                node,
                "empty number text becomes an empty group",
            );
            self.raw("{}");
            return;
        }
        if chars.len() > 1 || chars.iter().any(|ch| !ch.is_ascii_digit()) {
            self.loss(
                "number_split",
                node,
                "number text is split into UnicodeMath digits and fallback notes",
            );
        }
        for (index, ch) in chars.iter().enumerate() {
            if index > 0 {
                self.space();
            }
            if ch.is_ascii_digit() {
                self.token(&ch.to_string());
            } else if *ch == ',' {
                self.token(",");
            } else if *ch == '.' {
                self.token("dot");
            } else {
                let name = us_symbol_name(*ch);
                self.token(&name);
            }
        }
    }

    fn write_operator(
        &mut self,
        node: &IrNode,
        symbol: &str,
        variant: MathVariant,
        role: MathRole,
    ) {
        let chars: Vec<char> = symbol.chars().collect();
        if chars.is_empty() {
            self.loss(
                "operator_split",
                node,
                "empty operator becomes an empty group",
            );
            self.raw("{}");
            return;
        }
        if chars.len() > 1 {
            self.loss(
                "operator_split",
                node,
                "multi-character operator is split into single glyphs",
            );
            for (index, ch) in chars.iter().enumerate() {
                if index > 0 {
                    self.space();
                }
                self.write_operator_char(node, *ch, variant, role);
            }
            return;
        }
        self.write_operator_char(node, chars[0], variant, role);
    }

    fn write_operator_char(
        &mut self,
        node: &IrNode,
        ch: char,
        variant: MathVariant,
        role: MathRole,
    ) {
        if ch == '−' {
            if variant != MathVariant::Normal {
                self.loss(
                    "operator_variant_ignored",
                    node,
                    format!("UnicodeMath operators are upright, not {variant:?}"),
                );
            }
            let expected = operator_character_role('−');
            if role != expected && role != MathRole::Ordinary {
                self.loss(
                    "operator_role_ignored",
                    node,
                    format!("UnicodeMath operator role follows glyph {expected:?}"),
                );
            }
            self.token("−");
            return;
        }
        if ch == '-' {
            self.loss(
                "minus_normalized",
                node,
                "UnicodeMath parser normalizes ASCII hyphen to the minus glyph",
            );
            self.token("-");
            return;
        }
        if matches!(ch, '∑' | '∏' | '∐' | '∫' | '∬' | '∭' | '∮') {
            self.loss(
                "large_operator_as_operator",
                node,
                "UnicodeMath parses large operator glyphs as LargeOperator nodes",
            );
        }
        if is_operator_character(ch) && !matches!(ch, '(' | ')' | '[' | ']' | '|') {
            if variant != MathVariant::Normal {
                self.loss(
                    "operator_variant_ignored",
                    node,
                    format!("UnicodeMath operators are upright, not {variant:?}"),
                );
            }
            let expected = operator_character_role(ch);
            if role != expected {
                self.loss(
                    "operator_role_ignored",
                    node,
                    format!("UnicodeMath operator role follows glyph {expected:?}"),
                );
            }
            self.token(&ch.to_string());
            return;
        }
        if matches!(ch, '(' | ')' | '[' | ']' | '|') {
            self.loss(
                "delimiter_as_name",
                node,
                "literal delimiter operator has no standalone UnicodeMath fence spelling",
            );
            let token = us_delimiter_fallback(ch);
            self.token(token);
            return;
        }
        if ch.is_alphabetic() {
            self.loss(
                "operator_as_identifier",
                node,
                "alphabetic operator glyph becomes a UnicodeMath identifier",
            );
            self.token(&ch.to_string());
            return;
        }
        if is_operator_character(ch) {
            self.loss(
                "operator_as_identifier",
                node,
                "operator glyph maps to a safe fallback",
            );
            let name = us_symbol_name(ch);
            self.token(&name);
            return;
        }
        self.loss(
            "symbol_as_name",
            node,
            "unsupported operator glyph becomes a readable name",
        );
        let name = us_symbol_name(ch);
        self.token(&name);
    }

    fn write_operator_name(
        &mut self,
        node: &IrNode,
        name: &str,
        limits_default: bool,
        role: MathRole,
    ) {
        if role != MathRole::Operator {
            self.loss(
                "operator_name_role_ignored",
                node,
                format!("UnicodeMath operator names have role operator, not {role:?}"),
            );
        }
        if let Some((word, exact_limits)) = operator_name_word(name, limits_default) {
            if !exact_limits {
                self.loss(
                    "limits_default_ignored",
                    node,
                    format!("UnicodeMath operator word fixes limits placement for {name}"),
                );
            }
            self.token(&word);
            return;
        }
        self.loss(
            "operator_name_as_identifiers",
            node,
            format!("UnicodeMath has no operator name command for {name:?}"),
        );
        self.write_word_as_identifiers(node, name);
    }

    fn write_word_as_identifiers(&mut self, _node: &IrNode, name: &str) {
        for ch in name.chars() {
            if ch.is_whitespace() {
                self.space();
            } else if ch.is_alphabetic()
                || ch.is_ascii_digit()
                || (is_operator_character(ch) && !matches!(ch, '(' | ')' | '[' | ']' | '|'))
            {
                self.token(&ch.to_string());
                self.space();
            } else if matches!(ch, '(' | ')' | '[' | ']' | '|') {
                let token = us_delimiter_fallback(ch);
                self.token(token);
                self.space();
            } else {
                let token = us_symbol_name(ch);
                self.token(&token);
                self.space();
            }
        }
    }

    fn write_large_operator(&mut self, node: &IrNode, symbol: char, limits_default: bool) {
        let expected_limits = match symbol {
            '∑' | '∏' | '∐' => Some(true),
            '∫' | '∬' | '∭' | '∮' => Some(false),
            _ => None,
        };
        if let Some(expected_limits) = expected_limits {
            if limits_default != expected_limits {
                self.loss(
                    "limits_default_ignored",
                    node,
                    "UnicodeMath large operator fixes limits placement",
                );
            }
            self.token(&symbol.to_string());
            return;
        }
        self.loss(
            "large_operator_as_name",
            node,
            "UnicodeMath has no large operator syntax for this symbol",
        );
        let name = us_symbol_name(symbol);
        self.token(&name);
    }

    fn write_fenced(
        &mut self,
        node: &IrNode,
        left: DelimiterSpec,
        body: &IrNode,
        right: DelimiterSpec,
        middle: &[mathwright_ir::FencedMiddle],
    ) {
        if let Some(size) = node.presentation.delimiter_size
            && size != DelimiterSize::Auto
        {
            self.loss(
                "fenced_delimiter_size_ignored",
                node,
                "UnicodeMath fences always stretch to the body",
            );
        }
        let body_is_row = matches!(body.kind, NodeKind::Row { .. });
        if !body_is_row {
            self.loss(
                "fenced_body_row",
                node,
                "UnicodeMath fence parser wraps the body in a row",
            );
        }
        let pair = matches!(
            (left.glyph, right.glyph),
            (Some('('), Some(')')) | (Some('['), Some(']')) | (Some('|'), Some('|'))
        );
        if pair && middle.is_empty() {
            if let Some(glyph) = left.glyph {
                self.raw_char(glyph);
            }
            self.write_sequence(body);
            if let Some(glyph) = right.glyph {
                self.raw_char(glyph);
            }
            return;
        }
        if pair {
            self.loss(
                "fenced_middle_as_operator",
                node,
                "UnicodeMath fences cannot contain middle delimiters and emit them as operators",
            );
            if let Some(glyph) = left.glyph {
                self.raw_char(glyph);
            }
            self.write_sequence(body);
            for part in middle {
                self.space();
                if let Some(glyph) = part.delimiter.glyph {
                    self.write_fallback_delimiter(node, glyph);
                } else {
                    self.loss(
                        "middle_delimiter_dropped",
                        node,
                        "invisible middle delimiter is dropped",
                    );
                }
                self.space();
                self.write_sequence(&part.body);
            }
            self.space();
            if let Some(glyph) = right.glyph {
                self.raw_char(glyph);
            }
            return;
        }
        if left.glyph.is_none() && right.glyph.is_none() {
            self.loss(
                "fenced_delimiters_dropped",
                node,
                "UnicodeMath cannot express invisible fences and emits the body only",
            );
            self.write_sequence(body);
            for part in middle {
                self.space();
                if let Some(glyph) = part.delimiter.glyph {
                    self.write_fallback_delimiter(node, glyph);
                    self.space();
                } else {
                    self.loss(
                        "middle_delimiter_dropped",
                        node,
                        "invisible middle delimiter is dropped",
                    );
                }
                self.write_sequence(&part.body);
            }
            return;
        }
        self.loss(
            "fenced_delimiter_approx",
            node,
            "UnicodeMath has no syntax for these fence delimiters and emits fallback tokens",
        );
        if let Some(glyph) = left.glyph {
            self.write_fallback_delimiter(node, glyph);
            self.space();
        }
        self.write_sequence(body);
        for part in middle {
            self.space();
            if let Some(glyph) = part.delimiter.glyph {
                self.write_fallback_delimiter(node, glyph);
                self.space();
            } else {
                self.loss(
                    "middle_delimiter_dropped",
                    node,
                    "invisible middle delimiter is dropped",
                );
            }
            self.write_sequence(&part.body);
        }
        if let Some(glyph) = right.glyph {
            self.space();
            self.write_fallback_delimiter(node, glyph);
        }
    }

    fn write_fallback_delimiter(&mut self, _node: &IrNode, glyph: char) {
        if is_operator_character(glyph) && !matches!(glyph, '(' | ')' | '[' | ']' | '|') {
            self.token(&glyph.to_string());
            return;
        }
        let token = us_delimiter_fallback(glyph);
        self.token(token);
    }

    fn write_radical(&mut self, node: &IrNode, radicand: &IrNode, degree: &Option<Box<IrNode>>) {
        if !matches!(radicand.kind, NodeKind::Row { .. }) {
            self.loss(
                "radical_row_wrapped",
                node,
                "UnicodeMath radical parser wraps its radicand in a row",
            );
        }
        if let Some(degree) = degree {
            if !matches!(degree.kind, NodeKind::Row { .. }) {
                self.loss(
                    "radical_degree_row",
                    node,
                    "UnicodeMath radical degree parser wraps its degree in a row",
                );
            }
            self.raw("√");
            self.raw("[");
            self.write_contents(degree);
            self.raw("]");
            self.raw("(");
            self.write_contents(radicand);
            self.raw(")");
        } else {
            self.raw("√(");
            self.write_contents(radicand);
            self.raw(")");
        }
    }

    fn write_scripts(
        &mut self,
        node: &IrNode,
        base: &IrNode,
        superscript: &Option<Box<IrNode>>,
        subscript: &Option<Box<IrNode>>,
        limits: LimitsPlacement,
    ) {
        if limits != LimitsPlacement::Auto {
            self.loss(
                "limits_ignored",
                node,
                format!("UnicodeMath has no {limits:?} limits placement syntax"),
            );
        }
        self.write_script_base(base);
        if let Some(subscript) = subscript {
            self.raw("_");
            self.write_script_argument(subscript);
        }
        if let Some(superscript) = superscript {
            self.raw("^");
            self.write_script_argument(superscript);
        }
    }

    fn write_script_base(&mut self, base: &IrNode) {
        match &base.kind {
            NodeKind::Row { .. } => self.write_atom(base),
            _ if us_is_single_atom(base) => self.write_atom(base),
            _ => {
                self.loss(
                    "script_base_grouped",
                    base,
                    "compound script base needs braces in UnicodeMath",
                );
                self.write_grouped(base);
            }
        }
    }

    fn write_script_argument(&mut self, argument: &IrNode) {
        match &argument.kind {
            NodeKind::Row { .. } => self.write_atom(argument),
            _ if us_is_single_atom(argument) => self.write_atom(argument),
            _ => {
                self.loss(
                    "script_argument_grouped",
                    argument,
                    "compound script argument needs braces in UnicodeMath",
                );
                self.write_grouped(argument);
            }
        }
    }

    fn write_fraction(&mut self, node: &IrNode, numerator: &IrNode, denominator: &IrNode) {
        let presentation = &node.presentation;
        if presentation.bar != Some(true) {
            self.loss(
                "fraction_bar_ignored",
                node,
                "UnicodeMath fractions always draw a bar",
            );
        }
        if presentation.display.is_some()
            || presentation.thickness.is_some()
            || presentation.align.is_some()
        {
            self.loss(
                "fraction_layout_ignored",
                node,
                "UnicodeMath fractions have no display, thickness or alignment options",
            );
        }
        if !matches!(numerator.kind, NodeKind::Row { .. })
            || !matches!(denominator.kind, NodeKind::Row { .. })
        {
            self.loss(
                "fraction_row_wrapped",
                node,
                "UnicodeMath fractions always store row numerator and denominator",
            );
        }
        self.write_grouped(numerator);
        self.raw("/");
        self.write_grouped(denominator);
    }

    fn write_grid(
        &mut self,
        node: &IrNode,
        kind: GridKind,
        columns: &[Alignment],
        rows: &[Vec<IrNode>],
        augment: Option<u32>,
    ) {
        if !columns.is_empty() {
            self.loss(
                "grid_columns_ignored",
                node,
                "UnicodeMath matrices do not store column alignments",
            );
        }
        if augment.is_some() {
            self.loss(
                "grid_augment_ignored",
                node,
                "UnicodeMath matrices do not store augmentation lines",
            );
        }
        if node.presentation.row_gap.is_some() || node.presentation.column_gap.is_some() {
            self.loss(
                "grid_gap_ignored",
                node,
                "UnicodeMath matrices do not store explicit gaps",
            );
        }
        if node.presentation.reverse == Some(true) {
            self.loss(
                "grid_reverse_ignored",
                node,
                "UnicodeMath matrices have no reversed cases",
            );
        }
        let exact_matrix = matches!(
            kind,
            GridKind::Matrix {
                left: Some('('),
                right: Some(')')
            }
        );
        if !exact_matrix {
            self.loss(
                "grid_kind_approx",
                node,
                format!("UnicodeMath emits grid kind {kind:?} as a parenthesized matrix"),
            );
        }
        if rows.last().is_some_and(Vec::is_empty) {
            self.loss(
                "grid_trailing_empty_row",
                node,
                "UnicodeMath matrix parser drops a trailing empty row",
            );
        }
        self.raw("■(");
        for (row_index, row) in rows.iter().enumerate() {
            if row_index > 0 {
                self.space();
                self.raw("@");
                self.space();
            }
            for (cell_index, cell) in row.iter().enumerate() {
                if cell_index > 0 {
                    self.space();
                    self.raw("&");
                    self.space();
                }
                if !matches!(cell.kind, NodeKind::Row { .. }) {
                    self.loss(
                        "grid_cell_row",
                        cell,
                        "UnicodeMath matrix parser wraps each cell in a row",
                    );
                }
                self.write_sequence(cell);
            }
        }
        self.raw(")");
    }

    fn write_accent(&mut self, node: &IrNode, base: &IrNode, accent: &AccentSpec) {
        let name = match accent {
            AccentSpec::Above('\u{0302}') => "hat",
            AccentSpec::Above('\u{0303}') => "tilde",
            AccentSpec::Above('\u{0301}') => "acute",
            AccentSpec::Above('\u{0300}') => "grave",
            AccentSpec::Above('\u{0306}') => "breve",
            AccentSpec::Above('\u{030C}') => "check",
            AccentSpec::Above('\u{030A}') => "mathring",
            AccentSpec::StretchAbove('\u{0302}') => "widehat",
            AccentSpec::StretchAbove('\u{0303}') => "widetilde",
            AccentSpec::StretchAbove('→') => "overrightarrow",
            AccentSpec::StretchAbove('←') => "overleftarrow",
            AccentSpec::StretchAbove('↔') => "overleftrightarrow",
            AccentSpec::Overline => "overline",
            AccentSpec::Underline => "underline",
            AccentSpec::Bar => "bar",
            AccentSpec::ArrowAbove => "vec",
            AccentSpec::Dots { count: 1 } => "dot",
            AccentSpec::Dots { count: 2 } => "ddot",
            AccentSpec::Dots { count: 3 } => "dddot",
            AccentSpec::Below(_) | AccentSpec::StretchBelow(_) => "underaccent",
            AccentSpec::Above(_) | AccentSpec::StretchAbove(_) | AccentSpec::Dots { .. } => {
                "accent"
            }
        };
        if node.presentation.accent_scale.is_some() {
            self.loss(
                "accent_scale_ignored",
                node,
                "UnicodeMath accent notation has no scale control",
            );
        }
        self.loss(
            "accent_as_notation",
            node,
            format!("UnicodeMath emits accent {accent:?} as {name}{{...}} notation"),
        );
        self.token(name);
        self.write_grouped(base);
    }

    fn write_brace(
        &mut self,
        node: &IrNode,
        body: &IrNode,
        annotation: &Option<Box<IrNode>>,
        over: bool,
    ) {
        self.loss(
            "brace_as_notation",
            node,
            "UnicodeMath emits braces as textual notation",
        );
        let name = if over { "overbrace" } else { "underbrace" };
        self.token(name);
        self.write_grouped(body);
        if let Some(annotation) = annotation {
            if over {
                self.raw("^");
            } else {
                self.raw("_");
            }
            self.write_script_argument(annotation);
        }
    }

    fn write_text(&mut self, node: &IrNode, text: &str) {
        let style = node.presentation.text_style;
        if let Some(style) = style {
            self.loss(
                "text_style_ignored",
                node,
                format!("UnicodeMath has no text style syntax for {style:?}"),
            );
        }
        self.loss(
            "text_flattened",
            node,
            "UnicodeMath has no text mode and flattens text into math tokens",
        );
        for ch in text.chars() {
            self.write_text_char(node, ch);
        }
    }

    fn write_text_char(&mut self, node: &IrNode, ch: char) {
        if ch.is_whitespace() {
            self.space();
            return;
        }
        if ch.is_alphanumeric()
            || (is_operator_character(ch) && !matches!(ch, '(' | ')' | '[' | ']' | '|'))
        {
            self.token(&ch.to_string());
            self.space();
        } else if matches!(ch, '(' | ')' | '[' | ']' | '|') {
            let token = us_delimiter_fallback(ch);
            self.token(token);
            self.space();
        } else {
            let token = us_text_symbol(ch);
            self.loss(
                "text_symbol_as_name",
                node,
                format!("text symbol {ch:?} becomes the name {token}"),
            );
            self.token(&token);
            self.space();
        }
    }

    fn write_arrow_token(&mut self, node: &IrNode, symbol: char) {
        if is_operator_character(symbol) && !matches!(symbol, '(' | ')' | '[' | ']' | '|') {
            self.token(&symbol.to_string());
        } else {
            self.loss(
                "symbol_as_name",
                node,
                "arrow glyph has no UnicodeMath operator spelling",
            );
            let name = us_symbol_name(symbol);
            self.token(&name);
        }
    }
}

fn matching_paren_pair(children: &[IrNode], open_index: usize) -> Option<usize> {
    let NodeKind::Operator { symbol, .. } = &children[open_index].kind else {
        return None;
    };
    let (open, close) = match symbol.as_str() {
        "(" => ("(", ")"),
        "[" => ("[", "]"),
        _ => return None,
    };
    let mut depth = 1usize;
    for (offset, child) in children.iter().enumerate().skip(open_index + 1) {
        let NodeKind::Operator { symbol, .. } = &child.kind else {
            continue;
        };
        if symbol == open {
            depth += 1;
        } else if symbol == close {
            depth -= 1;
            if depth == 0 {
                return Some(offset);
            }
        }
    }
    None
}

fn us_symbol_name(ch: char) -> String {
    if let Some(name) = symbol_command(ch)
        && name.chars().all(|ch| ch.is_ascii_alphabetic())
        && recognized_operator_word(name).is_none()
    {
        return name.to_string();
    }
    match ch {
        '.' => "dot".to_string(),
        ',' => "comma".to_string(),
        ';' => "semicolon".to_string(),
        ':' => "colon".to_string(),
        '!' => "bang".to_string(),
        '+' => "plus".to_string(),
        '*' => "ast".to_string(),
        '/' => "slash".to_string(),
        '\\' => "backslash".to_string(),
        '{' => "lbrace".to_string(),
        '}' => "rbrace".to_string(),
        '^' => "caret".to_string(),
        '_' => "underscore".to_string(),
        '&' => "ampersand".to_string(),
        '@' => "at".to_string(),
        '#' => "hash".to_string(),
        '$' => "dollar".to_string(),
        '%' => "percent".to_string(),
        '~' => "tilde".to_string(),
        _ => "symbol".to_string(),
    }
}

fn us_text_symbol(ch: char) -> String {
    match ch {
        '(' => "lparen".to_string(),
        ')' => "rparen".to_string(),
        '[' => "lbrack".to_string(),
        ']' => "rbrack".to_string(),
        '|' => "vert".to_string(),
        '.' => "dot".to_string(),
        '{' => "lbrace".to_string(),
        '}' => "rbrace".to_string(),
        '/' => "slash".to_string(),
        '^' => "caret".to_string(),
        '_' => "underscore".to_string(),
        '\\' => "backslash".to_string(),
        '&' => "ampersand".to_string(),
        '@' => "at".to_string(),
        '#' => "hash".to_string(),
        '$' => "dollar".to_string(),
        '%' => "percent".to_string(),
        other => us_symbol_name(other),
    }
}

fn us_delimiter_fallback(glyph: char) -> &'static str {
    match glyph {
        '(' => "lparen",
        ')' => "rparen",
        '[' => "lbrack",
        ']' => "rbrack",
        '|' => "∣",
        '‖' => "Vert",
        '⟨' => "<",
        '⟩' => ">",
        '⌊' => "lfloor",
        '⌋' => "rfloor",
        '⌈' => "lceil",
        '⌉' => "rceil",
        '{' => "lbrace",
        '}' => "rbrace",
        '/' => "slash",
        '\\' => "backslash",
        '∖' => "∖",
        '↑' => "↑",
        '↓' => "↓",
        '↕' => "updownarrow",
        '⇑' => "⇑",
        '⇓' => "⇓",
        _ => "symbol",
    }
}

fn operator_name_word(name: &str, limits_default: bool) -> Option<(String, bool)> {
    let word = match name {
        "lim sup" => "limsup",
        "lim inf" => "liminf",
        other => {
            let (canonical, limits) = recognized_operator_word(other)?;
            if canonical != other {
                return None;
            }
            return Some((other.to_string(), limits == limits_default));
        }
    };
    let (canonical, limits) = recognized_operator_word(word)?;
    (canonical == name).then(|| (word.to_string(), limits == limits_default))
}

fn strike_command(node: &IrNode, kind: StrikeKind) -> &'static str {
    let both = node.presentation.cross == Some(true) || matches!(kind, StrikeKind::Cross);
    let reverse = node.presentation.inverted == Some(true) || matches!(kind, StrikeKind::Reverse);
    if both {
        "xcancel"
    } else if reverse {
        "bcancel"
    } else {
        "cancel"
    }
}

fn us_is_single_atom(node: &IrNode) -> bool {
    match &node.kind {
        NodeKind::Row { .. } => true,
        NodeKind::Identifier { text, .. } => text.chars().count() <= 1,
        NodeKind::Number { text, .. } => text.chars().count() <= 1,
        NodeKind::Operator { symbol, .. } => symbol.chars().count() <= 1,
        NodeKind::Radical { .. } => true,
        NodeKind::LargeOperator { .. } => true,
        NodeKind::OperatorName {
            name,
            limits_default,
            ..
        } => operator_name_word(name, *limits_default).is_some(),
        NodeKind::Fenced {
            left,
            right,
            middle,
            ..
        } => {
            middle.is_empty()
                && matches!(
                    (left.glyph, right.glyph),
                    (Some('('), Some(')')) | (Some('['), Some(']')) | (Some('|'), Some('|'))
                )
        }
        NodeKind::Delimiter { .. } | NodeKind::Middle { .. } => true,
        _ => false,
    }
}
