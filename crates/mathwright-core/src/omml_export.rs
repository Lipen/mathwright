//! Deterministic export of canonical Math IR to Office Math Markup Language (OMML).
//!
//! The writer traverses a [`MathIrDocument`] directly, emits a standalone OMML XML fragment in the OOXML Math namespace and records every approximation as a [`TextExportLoss`].

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, GridKind, IrColor, IrNode, LimitsPlacement,
    MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, PhantomMode, Presentation, TextStyle,
};

use crate::text_export::{TextExport, TextExportFormat, TextExportLoss, TextExportOptions};

/// OOXML Math namespace URI.
const OMML_NAMESPACE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

/// WordprocessingML namespace URI used for run colors.
const WORD_NAMESPACE: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const H_BAR: u32 = 1 << 0;
const H_DELIMITER_SIZE: u32 = 1 << 1;
const H_STRETCH: u32 = 1 << 2;
const H_TEXT_STYLE: u32 = 1 << 3;
const H_GRID: u32 = 1 << 4;
const H_STRIKE: u32 = 1 << 5;

/// Exports canonical Math IR to a standalone OMML XML fragment.
pub fn to_omml_document(document: &MathIrDocument, options: &TextExportOptions) -> TextExport {
    let display = options.display || document.metadata.display;
    let mut writer = OmmlWriter::new();
    writer.write_document(document, display);
    let text = writer.finish();
    TextExport {
        text,
        format: TextExportFormat::Omml,
        losses: writer.losses,
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Context {
    variant: Option<MathVariant>,
    color: Option<IrColor>,
}

struct OmmlWriter {
    out: String,
    losses: Vec<TextExportLoss>,
}

impl OmmlWriter {
    fn new() -> Self {
        Self {
            out: String::new(),
            losses: Vec::new(),
        }
    }

    fn finish(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    fn loss(&mut self, code: &str, node: &IrNode, message: impl Into<String>) {
        self.loss_id(code, node.id, message);
    }

    fn loss_id(&mut self, code: &str, node_id: NodeId, message: impl Into<String>) {
        self.losses.push(TextExportLoss {
            code: code.to_string(),
            node_id,
            message: message.into(),
        });
    }

    fn open(&mut self, _depth: usize, tag: &str) {
        self.open_attrs(0, tag, "");
    }

    fn open_attrs(&mut self, _depth: usize, tag: &str, attrs: &str) {
        self.out.push('<');
        self.out.push_str(tag);
        if !attrs.is_empty() {
            self.out.push(' ');
            self.out.push_str(attrs);
        }
        self.out.push('>');
    }

    fn close(&mut self, _depth: usize, tag: &str) {
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push('>');
    }

    fn empty(&mut self, _depth: usize, tag: &str) {
        self.empty_attrs(0, tag, "");
    }

    fn empty_attrs(&mut self, _depth: usize, tag: &str, attrs: &str) {
        self.out.push('<');
        self.out.push_str(tag);
        if !attrs.is_empty() {
            self.out.push(' ');
            self.out.push_str(attrs);
        }
        self.out.push_str("/>");
    }

    fn text_element(&mut self, _depth: usize, tag: &str, attrs: &str, text: &str) {
        self.out.push('<');
        self.out.push_str(tag);
        if !attrs.is_empty() {
            self.out.push(' ');
            self.out.push_str(attrs);
        }
        self.out.push('>');
        self.out.push_str(text);
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push('>');
    }

    fn write_document(&mut self, document: &MathIrDocument, display: bool) {
        if !document.extensions.is_empty() {
            self.loss_id(
                "extensions_ignored",
                document.expression.id,
                "document extensions are not represented in OMML",
            );
        }
        let attrs = format!("xmlns:m=\"{OMML_NAMESPACE}\" xmlns:w=\"{WORD_NAMESPACE}\"");
        if display {
            self.open_attrs(0, "m:oMathPara", &attrs);
            self.open(1, "m:oMath");
            self.write_node(&document.expression, Context::default(), 2);
            self.close(1, "m:oMath");
            self.close(0, "m:oMathPara");
        } else {
            self.open_attrs(0, "m:oMath", &attrs);
            self.write_node(&document.expression, Context::default(), 1);
            self.close(0, "m:oMath");
        }
    }

    fn write_argument(&mut self, tag: &str, node: &IrNode, ctx: Context, depth: usize) {
        let qualified = format!("m:{tag}");
        self.open(depth, &qualified);
        self.write_node(node, ctx, depth + 1);
        self.close(depth, &qualified);
    }

    fn write_empty_argument(&mut self, tag: &str, depth: usize) {
        let qualified = format!("m:{tag}");
        self.empty(depth, &qualified);
    }

    fn report_hints(&mut self, node: &IrNode, handled: u32) {
        let p = &node.presentation;
        if handled & H_BAR == 0
            && let Some(bar) = p.bar
        {
            self.loss(
                "bar_hint_ignored",
                node,
                format!("OMML has no per-node fraction bar hint for bar={bar}"),
            );
        }
        if handled & H_DELIMITER_SIZE == 0
            && let Some(size) = p.delimiter_size
        {
            self.loss(
                "delimiter_size_ignored",
                node,
                format!("delimiter size {size:?} is not represented on this node"),
            );
        }
        if handled & H_STRETCH == 0
            && let Some(stretch) = p.stretch
        {
            self.loss(
                "stretch_hint_ignored",
                node,
                format!("OMML has no explicit stretch hint for stretch={stretch}"),
            );
        }
        if p.break_before.is_some() {
            self.loss(
                "break_hint_ignored",
                node,
                "OMML has no explicit line-break control",
            );
        }
        if handled & H_TEXT_STYLE == 0
            && let Some(style) = p.text_style
        {
            self.loss(
                "text_style_ignored",
                node,
                format!("text style {style:?} is only supported on Text nodes"),
            );
        }
        if handled & H_GRID == 0 && (p.row_gap.is_some() || p.column_gap.is_some()) {
            self.loss(
                "grid_gap_ignored",
                node,
                "row and column gaps are not represented on this node",
            );
        }
        if handled & H_GRID == 0
            && let Some(reverse) = p.reverse
        {
            self.loss(
                "grid_reverse_ignored",
                node,
                format!("grid reverse hint {reverse} is not represented on this node"),
            );
        }
        if handled & H_STRIKE == 0 && strike_geometry_present(p) {
            self.loss(
                "strike_geometry_ignored",
                node,
                "strike geometry is only supported on Strike nodes",
            );
        }
        if let Some(display) = p.display {
            self.loss(
                "display_hint_ignored",
                node,
                format!("OMML has no explicit per-node display hint for display={display}"),
            );
        }
        if let Some(script_level) = p.script_level {
            self.loss(
                "script_level_ignored",
                node,
                format!("OMML has no explicit script level hint for script_level={script_level}"),
            );
        }
        if let Some(size) = p.size {
            self.loss(
                "size_hint_ignored",
                node,
                format!("OMML has no explicit scale hint for size={size}"),
            );
        }
        if let Some(limits) = p.limits {
            self.loss(
                "limits_hint_ignored",
                node,
                format!("OMML has no separate limits hint for limits={limits:?}"),
            );
        }
        if let Some(align) = p.align {
            self.loss(
                "align_hint_ignored",
                node,
                format!("OMML has no alignment hint for align={align:?}"),
            );
        }
        if p.cramped == Some(true) {
            self.loss("cramped_ignored", node, "OMML has no cramped math style");
        }
        if let Some(thickness) = p.thickness {
            self.loss(
                "thickness_hint_ignored",
                node,
                format!("OMML has no fraction thickness hint for thickness={thickness}"),
            );
        }
        if let Some(horizontal) = p.horizontal {
            self.loss(
                "delimiter_horizontal_ignored",
                node,
                format!("OMML has no horizontal delimiter flag for horizontal={horizontal}"),
            );
        }
        if let Some(scale) = p.accent_scale {
            self.loss(
                "accent_scale_ignored",
                node,
                format!("OMML has no accent scale hint for scale={scale}"),
            );
        }
    }

    fn write_node(&mut self, node: &IrNode, ctx: Context, depth: usize) {
        if !node.extensions.is_empty() {
            self.loss(
                "extensions_ignored",
                node,
                "node extensions are not represented in OMML",
            );
        }
        let mut local = ctx;
        if let Some(variant) = node.presentation.variant {
            local.variant = Some(variant);
        }
        if let Some(color) = node.presentation.color {
            if color.a != 255 {
                self.loss(
                    "color_alpha_ignored",
                    node,
                    format!("OMML run color drops alpha channel {}", color.a),
                );
            }
            local.color = Some(color);
        }
        let handled = match &node.kind {
            NodeKind::Fraction { .. } => H_BAR,
            NodeKind::Fenced { .. } => H_DELIMITER_SIZE | H_STRETCH,
            NodeKind::Text { .. } => H_TEXT_STYLE,
            NodeKind::Grid { .. } => H_GRID,
            NodeKind::Strike { .. } => H_STRIKE,
            _ => 0,
        };
        self.report_hints(node, handled);
        match &node.kind {
            NodeKind::Row { children } => {
                for child in children {
                    self.write_node(child, local, depth);
                }
            }
            NodeKind::Identifier {
                text,
                variant,
                role,
            } => {
                if *role != MathRole::Ordinary {
                    self.loss(
                        "role_ignored",
                        node,
                        format!("OMML identifiers always carry ordinary role, dropped {role:?}"),
                    );
                }
                self.write_identifier(
                    node,
                    text,
                    local.variant.unwrap_or(*variant),
                    local.color,
                    depth,
                );
            }
            NodeKind::Number {
                text,
                variant,
                role,
            } => {
                if *role != MathRole::Ordinary {
                    self.loss(
                        "role_ignored",
                        node,
                        format!("OMML numbers always carry ordinary role, dropped {role:?}"),
                    );
                }
                self.write_number(
                    node,
                    text,
                    local.variant.unwrap_or(*variant),
                    local.color,
                    depth,
                );
            }
            NodeKind::Operator {
                symbol,
                variant,
                role,
            } => {
                self.write_operator(
                    node,
                    symbol,
                    local.variant.unwrap_or(*variant),
                    *role,
                    local.color,
                    depth,
                );
            }
            NodeKind::Fraction {
                numerator,
                denominator,
            } => {
                self.open(depth, "m:f");
                if node.presentation.bar == Some(false) {
                    self.open(depth + 1, "m:fPr");
                    self.empty_attrs(depth + 2, "m:type", "m:val=\"noBar\"");
                    self.close(depth + 1, "m:fPr");
                }
                self.write_argument("num", numerator, local, depth + 1);
                self.write_argument("den", denominator, local, depth + 1);
                self.close(depth, "m:f");
            }
            NodeKind::Radical { radicand, degree } => {
                self.open(depth, "m:rad");
                match degree {
                    None => {
                        self.open(depth + 1, "m:radPr");
                        self.empty_attrs(depth + 2, "m:degHide", "m:val=\"1\"");
                        self.close(depth + 1, "m:radPr");
                        self.write_empty_argument("deg", depth + 1);
                    }
                    Some(degree) => {
                        if is_empty_row(degree) {
                            self.loss(
                                "empty_degree_approx",
                                node,
                                "empty explicit radical degree is omitted in OMML",
                            );
                        }
                        self.write_argument("deg", degree, local, depth + 1);
                    }
                }
                self.write_argument("e", radicand, local, depth + 1);
                self.close(depth, "m:rad");
            }
            NodeKind::Scripts {
                base,
                superscript,
                subscript,
                limits,
            } => {
                self.write_scripts(
                    node,
                    ScriptParts {
                        base,
                        superscript: superscript.as_deref(),
                        subscript: subscript.as_deref(),
                    },
                    *limits,
                    local,
                    depth,
                );
            }
            NodeKind::LargeOperator {
                symbol,
                limits_default,
            } => {
                let text = symbol.to_string();
                if is_large_operator_char(*symbol) {
                    let parsed_default = limits_default_for_symbol(*symbol);
                    if *limits_default != parsed_default {
                        self.loss(
                            "limits_default_ignored",
                            node,
                            format!(
                                "OMML derives limits_default={parsed_default} for U+{:04X}",
                                u32::from(*symbol)
                            ),
                        );
                    }
                } else {
                    self.loss(
                        "large_operator_approx",
                        node,
                        format!(
                            "U+{:04X} is not an OMML large operator and parses as an operator",
                            u32::from(*symbol)
                        ),
                    );
                }
                let variant = local.variant.unwrap_or(MathVariant::Normal);
                if variant != MathVariant::Normal {
                    self.loss(
                        "variant_approx",
                        node,
                        format!(
                            "large operator run style {variant:?} is not preserved by OMML import"
                        ),
                    );
                }
                if text.is_empty() {
                    return;
                }
                if all_token_chars(&text) {
                    self.write_token_run(node, &text, variant, local.color, depth);
                } else {
                    self.loss(
                        "literal_as_text",
                        node,
                        "large operator glyph is emitted as a literal text run",
                    );
                    self.write_literal_run(
                        node,
                        &text,
                        variant_text_style(variant),
                        local.color,
                        depth,
                    );
                }
            }
            NodeKind::OperatorName {
                name,
                limits_default,
                role,
            } => {
                if *role != MathRole::Operator {
                    self.loss(
                        "role_ignored",
                        node,
                        format!("OMML operator names carry operator role, dropped {role:?}"),
                    );
                }
                let parsed_default = is_limit_operator_name(name);
                if *limits_default != parsed_default {
                    self.loss(
                        "limits_default_ignored",
                        node,
                        format!(
                            "OMML derives limits_default={parsed_default} for operator name {name:?}"
                        ),
                    );
                }
                if name.is_empty() {
                    self.loss(
                        "operator_name_approx",
                        node,
                        "empty operator name is dropped",
                    );
                } else if !all_token_chars(name) {
                    self.loss(
                        "literal_as_text",
                        node,
                        "operator name with unsupported glyphs is emitted as literal text",
                    );
                    self.write_literal_run(node, name, TextStyle::NORMAL, local.color, depth);
                } else {
                    if name.chars().count() < 2 || !name.chars().all(char::is_alphabetic) {
                        self.loss(
                            "operator_name_approx",
                            node,
                            "operator name does not parse back as a named operator",
                        );
                    }
                    self.write_token_run(node, name, MathVariant::Normal, local.color, depth);
                }
            }
            NodeKind::Fenced { .. } => {
                self.write_fenced(node, local, depth);
            }
            NodeKind::Delimiter { glyph, role } => {
                self.loss(
                    "delimiter_as_operator",
                    node,
                    "standalone delimiter is emitted as an OMML run",
                );
                let text = glyph.to_string();
                let variant = local.variant.unwrap_or(MathVariant::Normal);
                if all_token_chars(&text) {
                    self.write_token_run(node, &text, variant, local.color, depth);
                } else {
                    self.loss(
                        "literal_as_text",
                        node,
                        "delimiter glyph is emitted as a literal text run",
                    );
                    self.write_literal_run(
                        node,
                        &text,
                        variant_text_style(variant),
                        local.color,
                        depth,
                    );
                }
                if *role != role_for_char(*glyph) {
                    self.loss(
                        "delimiter_role_ignored",
                        node,
                        format!(
                            "OMML derives role {:?} for delimiter",
                            role_for_char(*glyph)
                        ),
                    );
                }
            }
            NodeKind::Middle { glyph } => {
                self.loss(
                    "middle_delimiter_as_operator",
                    node,
                    "standalone middle delimiter is emitted as an OMML run",
                );
                let text = glyph.to_string();
                let variant = local.variant.unwrap_or(MathVariant::Normal);
                if all_token_chars(&text) {
                    self.write_token_run(node, &text, variant, local.color, depth);
                } else {
                    self.loss(
                        "literal_as_text",
                        node,
                        "middle delimiter is emitted as a literal text run",
                    );
                    self.write_literal_run(
                        node,
                        &text,
                        variant_text_style(variant),
                        local.color,
                        depth,
                    );
                }
            }
            NodeKind::Accent { base, accent } => {
                self.write_accent(node, base, accent, local, depth);
            }
            NodeKind::Brace {
                body,
                annotation,
                over,
            } => {
                self.write_brace(node, body, annotation.as_deref(), *over, local, depth);
            }
            NodeKind::Text { text } => {
                if text.is_empty() {
                    self.loss("empty_text_ignored", node, "empty text node is dropped");
                } else {
                    let style = node.presentation.text_style.unwrap_or(TextStyle::NORMAL);
                    self.write_literal_run(node, text, style, local.color, depth);
                }
            }
            NodeKind::Style { body, variant } => {
                let mut child_ctx = local;
                child_ctx.variant = Some(*variant);
                self.write_node(body, child_ctx, depth);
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
                        "OMML has no display/script/cramped style switch for display={display}, script_level={script_level}, cramped={cramped}"
                    ),
                );
                self.write_node(body, local, depth);
            }
            NodeKind::Space { em } => {
                self.loss(
                    "space_approx",
                    node,
                    format!("OMML has no explicit math space node for {em}em"),
                );
                if em.is_finite() && *em > 0.0 {
                    let count = ((em * 4.0).round() as usize).clamp(1, 16);
                    let spaces = " ".repeat(count);
                    self.write_literal_run(node, &spaces, TextStyle::NORMAL, local.color, depth);
                }
            }
            NodeKind::Grid { .. } => {
                self.write_grid(node, local, depth);
            }
            NodeKind::Over {
                annotation,
                base,
                role,
            } => {
                if *role != base.role() {
                    self.loss(
                        "role_ignored",
                        node,
                        format!("OMML derives over role {:?}", base.role()),
                    );
                }
                if limit_base_is_operator(base) {
                    self.loss(
                        "over_as_limit",
                        node,
                        "over annotation on an operator base parses back as a superscript limit",
                    );
                }
                self.write_limit_wrapper("m:limUpp", base, annotation, local, depth);
            }
            NodeKind::Under {
                annotation,
                base,
                role,
            } => {
                if *role != base.role() {
                    self.loss(
                        "role_ignored",
                        node,
                        format!("OMML derives under role {:?}", base.role()),
                    );
                }
                if limit_base_is_operator(base) {
                    self.loss(
                        "under_as_limit",
                        node,
                        "under annotation on an operator base parses back as a subscript limit",
                    );
                }
                self.write_limit_wrapper("m:limLow", base, annotation, local, depth);
            }
            NodeKind::Frame {
                body,
                background,
                padding,
                border,
            } => {
                if background.is_some() || padding.is_some() || !*border {
                    self.loss(
                        "frame_style_ignored",
                        node,
                        "OMML borderBox keeps a plain border and drops background, padding or disabled border",
                    );
                }
                self.open(depth, "m:borderBox");
                if !*border {
                    self.open(depth + 1, "m:borderBoxPr");
                    self.empty_attrs(depth + 2, "m:hideTop", "m:val=\"1\"");
                    self.empty_attrs(depth + 2, "m:hideBot", "m:val=\"1\"");
                    self.empty_attrs(depth + 2, "m:hideLeft", "m:val=\"1\"");
                    self.empty_attrs(depth + 2, "m:hideRight", "m:val=\"1\"");
                    self.close(depth + 1, "m:borderBoxPr");
                }
                self.write_argument("e", body, local, depth + 1);
                self.close(depth, "m:borderBox");
            }
            NodeKind::Strike { body, kind } => {
                if strike_geometry_present(&node.presentation) {
                    self.loss(
                        "strike_geometry_ignored",
                        node,
                        "OMML has no strike geometry properties",
                    );
                }
                self.loss(
                    "strike_ignored",
                    node,
                    format!("OMML has no diagonal strike for {kind:?}; body is emitted plain"),
                );
                self.write_node(body, local, depth);
            }
            NodeKind::Phantom { body, mode } => {
                self.open(depth, "m:phant");
                self.open(depth + 1, "m:phantPr");
                self.empty_attrs(depth + 2, "m:show", "m:val=\"0\"");
                match mode {
                    PhantomMode::Full => {}
                    PhantomMode::Vertical => {
                        self.empty_attrs(depth + 2, "m:zeroWid", "m:val=\"1\"");
                    }
                    PhantomMode::Horizontal => {
                        self.empty_attrs(depth + 2, "m:zeroAsc", "m:val=\"1\"");
                        self.empty_attrs(depth + 2, "m:zeroDesc", "m:val=\"1\"");
                    }
                }
                self.close(depth + 1, "m:phantPr");
                self.write_argument("e", body, local, depth + 1);
                self.close(depth, "m:phant");
            }
            NodeKind::Smash { body, mode } => {
                self.loss(
                    "smash_ignored",
                    node,
                    format!("OMML has no smash node for mode {mode:?}; body is emitted plain"),
                );
                self.write_node(body, local, depth);
            }
            NodeKind::Lap { body, align } => {
                self.loss(
                    "lap_ignored",
                    node,
                    format!(
                        "OMML has no zero-width lap for alignment {align:?}; body is emitted plain"
                    ),
                );
                self.write_node(body, local, depth);
            }
            NodeKind::StretchyArrow {
                symbol,
                above,
                below,
            } => {
                self.loss(
                    "stretchy_arrow_approx",
                    node,
                    "OMML has no annotated stretchy arrow; labels use limit wrappers",
                );
                self.write_stretchy_arrow(node, *symbol, above, below.as_deref(), local, depth);
            }
            NodeKind::Color { color, body } => {
                if color.a != 255 {
                    self.loss(
                        "color_alpha_ignored",
                        node,
                        format!("OMML run color drops alpha channel {}", color.a),
                    );
                }
                let mut child_ctx = local;
                child_ctx.color = Some(*color);
                self.write_node(body, child_ctx, depth);
            }
            NodeKind::Attach { .. } => {
                self.write_attach(node, local, depth);
            }
            NodeKind::RoleOverride { role, body } => {
                if *role != body.role() {
                    self.loss(
                        "role_override_ignored",
                        node,
                        format!(
                            "OMML derives role {:?} for body, dropped override {role:?}",
                            body.role()
                        ),
                    );
                }
                self.write_node(body, local, depth);
            }
            NodeKind::Group { body } => {
                self.loss(
                    "group_flattened",
                    node,
                    "OMML has no semantic grouping node",
                );
                self.write_node(body, local, depth);
            }
        }
    }

    fn write_identifier(
        &mut self,
        node: &IrNode,
        text: &str,
        variant: MathVariant,
        color: Option<IrColor>,
        depth: usize,
    ) {
        if text.is_empty() {
            self.loss("identifier_approx", node, "empty identifier is dropped");
            return;
        }
        if !all_token_chars(text) {
            self.loss(
                "literal_as_text",
                node,
                "identifier with unsupported glyphs is emitted as a literal text run",
            );
            self.write_literal_run(node, text, variant_text_style(variant), color, depth);
            return;
        }
        if variant == MathVariant::Normal && has_multi_letter_run(text) {
            self.loss(
                "identifier_split",
                node,
                "multi-letter normal identifier splits into separate OMML runs",
            );
            for ch in text.chars() {
                self.write_token_run(node, &ch.to_string(), variant, color, depth);
            }
            return;
        }
        if !text.chars().all(char::is_alphabetic) {
            self.loss(
                "identifier_approx",
                node,
                "identifier text does not parse back as a single identifier",
            );
        }
        self.write_token_run(node, text, variant, color, depth);
    }

    fn write_number(
        &mut self,
        node: &IrNode,
        text: &str,
        variant: MathVariant,
        color: Option<IrColor>,
        depth: usize,
    ) {
        if text.is_empty() {
            self.loss("number_approx", node, "empty number is dropped");
            return;
        }
        if !all_token_chars(text) {
            self.loss(
                "literal_as_text",
                node,
                "number with unsupported glyphs is emitted as a literal text run",
            );
            self.write_literal_run(node, text, variant_text_style(variant), color, depth);
            return;
        }
        if !is_number_literal(text) {
            self.loss(
                "number_approx",
                node,
                "number text does not parse back as a numeric literal",
            );
        }
        self.write_token_run(node, text, variant, color, depth);
    }

    fn write_operator(
        &mut self,
        node: &IrNode,
        symbol: &str,
        variant: MathVariant,
        role: MathRole,
        color: Option<IrColor>,
        depth: usize,
    ) {
        if symbol.is_empty() {
            self.loss("operator_approx", node, "empty operator is dropped");
            return;
        }
        if !all_token_chars(symbol) {
            self.loss(
                "literal_as_text",
                node,
                "operator with unsupported glyphs is emitted as a literal text run",
            );
            self.write_literal_run(node, symbol, variant_text_style(variant), color, depth);
            return;
        }
        let chars: Vec<char> = symbol.chars().collect();
        if chars.len() > 1 {
            self.loss(
                "operator_split",
                node,
                "multi-character operator is tokenized into several nodes by OMML import",
            );
        } else if let Some(ch) = chars.first().copied() {
            if ch.is_alphabetic() || ch.is_ascii_digit() || is_large_operator_char(ch) {
                self.loss(
                    "operator_approx",
                    node,
                    format!(
                        "OMML parses U+{:04X} as a non-operator token",
                        u32::from(ch)
                    ),
                );
            } else {
                let derived = role_for_char(ch);
                if role != derived {
                    self.loss(
                        "operator_role_ignored",
                        node,
                        format!("OMML derives role {derived:?} for operator {ch:?}"),
                    );
                }
            }
        }
        self.write_token_run(node, symbol, variant, color, depth);
    }

    fn write_scripts(
        &mut self,
        node: &IrNode,
        parts: ScriptParts<'_>,
        limits: LimitsPlacement,
        ctx: Context,
        depth: usize,
    ) {
        let ScriptParts {
            base,
            superscript,
            subscript,
        } = parts;
        if superscript.is_none() && subscript.is_none() {
            self.loss(
                "empty_scripts_ignored",
                node,
                "scripts node without sub/superscript is flattened to its base",
            );
            self.write_node(base, ctx, depth);
            return;
        }
        if let Some((symbol, limits_default)) = plain_large_operator(base) {
            let lim_loc = match limits {
                LimitsPlacement::Forced => Some("undOvr"),
                LimitsPlacement::Suppressed => Some("subSup"),
                LimitsPlacement::Auto if limits_default => None,
                LimitsPlacement::Auto => {
                    self.loss(
                        "limits_mode_approx",
                        node,
                        "OMML integral uses explicit side limits and parses back as suppressed limits",
                    );
                    Some("subSup")
                }
            };
            let parser_default = !matches!(lim_loc, Some("subSup"));
            if limits_default != parser_default {
                self.loss(
                    "limits_default_ignored",
                    node,
                    format!(
                        "OMML n-ary operator derives limits_default={parser_default} for {symbol}"
                    ),
                );
            }
            if ctx.variant.is_some_and(|v| v != MathVariant::Normal) {
                self.loss(
                    "variant_approx",
                    node,
                    "n-ary operator run style is not preserved by OMML import",
                );
            }
            self.write_nary(symbol, lim_loc, subscript, superscript, ctx, depth);
            return;
        }
        if limits == LimitsPlacement::Forced {
            if limit_base_is_operator(base) && (superscript.is_some() ^ subscript.is_some()) {
                if let Some(sup) = superscript {
                    self.write_limit_wrapper("m:limUpp", base, sup, ctx, depth);
                } else if let Some(sub) = subscript {
                    self.write_limit_wrapper("m:limLow", base, sub, ctx, depth);
                }
                return;
            }
            self.loss(
                "limits_forced_approx",
                node,
                "OMML nested forced limits are approximated as side scripts",
            );
        } else if limits == LimitsPlacement::Suppressed && !limit_base_is_operator(base) {
            self.loss(
                "limits_suppressed_ignored",
                node,
                "OMML cannot preserve explicit suppressed limits on this base",
            );
        }
        match (superscript, subscript) {
            (Some(sup), Some(sub)) => {
                self.open(depth, "m:sSubSup");
                self.write_argument("e", base, ctx, depth + 1);
                self.write_argument("sub", sub, ctx, depth + 1);
                self.write_argument("sup", sup, ctx, depth + 1);
                self.close(depth, "m:sSubSup");
            }
            (Some(sup), None) => {
                self.open(depth, "m:sSup");
                self.write_argument("e", base, ctx, depth + 1);
                self.write_argument("sup", sup, ctx, depth + 1);
                self.close(depth, "m:sSup");
            }
            (None, Some(sub)) => {
                self.open(depth, "m:sSub");
                self.write_argument("e", base, ctx, depth + 1);
                self.write_argument("sub", sub, ctx, depth + 1);
                self.close(depth, "m:sSub");
            }
            (None, None) => {}
        }
    }

    fn write_nary(
        &mut self,
        symbol: char,
        lim_loc: Option<&str>,
        subscript: Option<&IrNode>,
        superscript: Option<&IrNode>,
        ctx: Context,
        depth: usize,
    ) {
        self.open(depth, "m:nary");
        self.open(depth + 1, "m:naryPr");
        let escaped_symbol = escape_xml_attr(&sanitize_xml_chars(&symbol.to_string()));
        self.empty_attrs(depth + 2, "m:chr", &format!("m:val=\"{escaped_symbol}\""));
        if let Some(lim_loc) = lim_loc {
            self.empty_attrs(depth + 2, "m:limLoc", &format!("m:val=\"{lim_loc}\""));
        }
        if subscript.is_none() {
            self.empty_attrs(depth + 2, "m:subHide", "m:val=\"1\"");
        }
        if superscript.is_none() {
            self.empty_attrs(depth + 2, "m:supHide", "m:val=\"1\"");
        }
        if let Some(color) = ctx.color {
            self.open(depth + 2, "m:ctrlPr");
            self.write_color_rpr(depth + 3, color);
            self.close(depth + 2, "m:ctrlPr");
        }
        self.close(depth + 1, "m:naryPr");
        match subscript {
            Some(sub) => self.write_argument("sub", sub, ctx, depth + 1),
            None => self.write_empty_argument("sub", depth + 1),
        }
        match superscript {
            Some(sup) => self.write_argument("sup", sup, ctx, depth + 1),
            None => self.write_empty_argument("sup", depth + 1),
        }
        self.write_empty_argument("e", depth + 1);
        self.close(depth, "m:nary");
    }

    fn write_fenced(&mut self, node: &IrNode, ctx: Context, depth: usize) {
        let NodeKind::Fenced {
            left,
            body,
            right,
            middle,
        } = &node.kind
        else {
            return;
        };
        let mut grow: Option<bool> = None;
        match node.presentation.delimiter_size {
            None | Some(DelimiterSize::Auto) => {}
            Some(DelimiterSize::Fixed(scale)) => {
                grow = Some(false);
                if (scale - 1.0).abs() > 1e-9 {
                    self.loss(
                        "fenced_delimiter_size_approx",
                        node,
                        format!("OMML fixed delimiter growth approximates scale {scale} as 1"),
                    );
                }
            }
            Some(DelimiterSize::Relative(scale)) => {
                self.loss(
                    "fenced_delimiter_size_approx",
                    node,
                    format!("OMML has no relative delimiter scale for {scale}"),
                );
            }
        }
        if node.presentation.stretch == Some(false) {
            grow = Some(false);
        }
        let mut sep_glyph: Option<Option<char>> = None;
        if !middle.is_empty() {
            self.loss(
                "middle_delimiter_approx",
                node,
                "OMML represents middle delimiters as one separator character between arguments",
            );
            let first = middle.first().map(|part| part.delimiter.glyph);
            let uniform = middle
                .iter()
                .all(|part| part.delimiter.glyph == first.flatten());
            if !uniform {
                self.loss(
                    "middle_delimiter_approx",
                    node,
                    "distinct middle delimiters collapse to one OMML separator",
                );
            }
            sep_glyph = Some(first.flatten());
        }
        self.open(depth, "m:d");
        self.open(depth + 1, "m:dPr");
        let left_value = left.glyph.map(|ch| ch.to_string()).unwrap_or_default();
        let right_value = right.glyph.map(|ch| ch.to_string()).unwrap_or_default();
        let escaped_left = escape_xml_attr(&sanitize_xml_chars(&left_value));
        let escaped_right = escape_xml_attr(&sanitize_xml_chars(&right_value));
        self.empty_attrs(depth + 2, "m:begChr", &format!("m:val=\"{escaped_left}\""));
        self.empty_attrs(depth + 2, "m:endChr", &format!("m:val=\"{escaped_right}\""));
        if let Some(Some(glyph)) = sep_glyph {
            let escaped_sep = escape_xml_attr(&sanitize_xml_chars(&glyph.to_string()));
            self.empty_attrs(depth + 2, "m:sepChr", &format!("m:val=\"{escaped_sep}\""));
        } else if middle.iter().any(|part| part.delimiter.glyph.is_none()) {
            self.empty_attrs(depth + 2, "m:sepChr", "m:val=\"\"");
        }
        if grow == Some(false) {
            self.empty_attrs(depth + 2, "m:grow", "m:val=\"0\"");
        }
        self.close(depth + 1, "m:dPr");
        self.write_argument("e", body, ctx, depth + 1);
        for part in middle {
            self.write_argument("e", &part.body, ctx, depth + 1);
        }
        self.close(depth, "m:d");
    }

    fn write_accent(
        &mut self,
        node: &IrNode,
        base: &IrNode,
        accent: &AccentSpec,
        ctx: Context,
        depth: usize,
    ) {
        match accent {
            AccentSpec::Overline => self.write_bar(base, true, ctx, depth),
            AccentSpec::Underline => self.write_bar(base, false, ctx, depth),
            AccentSpec::Bar => {
                self.loss(
                    "accent_approx",
                    node,
                    "OMML has no short overline bar; emits a full overline",
                );
                self.write_bar(base, true, ctx, depth);
            }
            AccentSpec::ArrowAbove => self.write_acc(base, '\u{20D7}', ctx, depth),
            AccentSpec::Dots { count } => {
                let ch = match count {
                    1 => '\u{0307}',
                    2 => '\u{0308}',
                    3 => '\u{20DB}',
                    _ => {
                        self.loss(
                            "accent_approx",
                            node,
                            format!("OMML has no accent with {count} dots"),
                        );
                        '\u{0307}'
                    }
                };
                self.write_acc(base, ch, ctx, depth);
            }
            AccentSpec::Above(ch) => {
                if accent_spec_from_char(*ch) != *accent {
                    self.loss(
                        "accent_approx",
                        node,
                        format!("OMML accent {ch:?} maps to a canonical combining glyph on import"),
                    );
                }
                self.write_acc(base, *ch, ctx, depth);
            }
            AccentSpec::Below(ch) | AccentSpec::StretchBelow(ch) => {
                if matches!(accent, AccentSpec::StretchBelow(_)) && is_group_chr(*ch) {
                    if is_brace_group_chr(*ch) {
                        self.loss(
                            "accent_approx",
                            node,
                            "brace group character parses back as a Brace node",
                        );
                    }
                    self.write_group_chr(base, *ch, false, ctx, depth);
                } else {
                    self.loss(
                        "accent_approx",
                        node,
                        "OMML accents above do not preserve below accent placement",
                    );
                    self.write_acc(base, *ch, ctx, depth);
                }
            }
            AccentSpec::StretchAbove(ch) => {
                if is_group_chr(*ch) {
                    if is_brace_group_chr(*ch) {
                        self.loss(
                            "accent_approx",
                            node,
                            "brace group character parses back as a Brace node",
                        );
                    } else if !is_stretch_group_chr(*ch) {
                        self.loss(
                            "accent_approx",
                            node,
                            "group character is approximated by a non-stretchy OMML accent",
                        );
                        self.write_acc(base, *ch, ctx, depth);
                        return;
                    }
                    self.write_group_chr(base, *ch, true, ctx, depth);
                } else {
                    self.loss(
                        "accent_approx",
                        node,
                        "stretch accent is approximated by a non-stretchy OMML accent",
                    );
                    let chr = if matches!(*ch, '→' | '\u{20D7}') {
                        '\u{20D7}'
                    } else {
                        *ch
                    };
                    self.write_acc(base, chr, ctx, depth);
                }
            }
        }
    }

    fn write_bar(&mut self, base: &IrNode, top: bool, ctx: Context, depth: usize) {
        self.open(depth, "m:bar");
        self.open(depth + 1, "m:barPr");
        let pos = if top { "top" } else { "bot" };
        self.empty_attrs(depth + 2, "m:pos", &format!("m:val=\"{pos}\""));
        self.close(depth + 1, "m:barPr");
        self.write_argument("e", base, ctx, depth + 1);
        self.close(depth, "m:bar");
    }

    fn write_acc(&mut self, base: &IrNode, chr: char, ctx: Context, depth: usize) {
        self.open(depth, "m:acc");
        self.open(depth + 1, "m:accPr");
        let escaped = escape_xml_attr(&sanitize_xml_chars(&chr.to_string()));
        self.empty_attrs(depth + 2, "m:chr", &format!("m:val=\"{escaped}\""));
        self.close(depth + 1, "m:accPr");
        self.write_argument("e", base, ctx, depth + 1);
        self.close(depth, "m:acc");
    }

    fn write_group_chr(&mut self, base: &IrNode, chr: char, top: bool, ctx: Context, depth: usize) {
        self.open(depth, "m:groupChr");
        self.open(depth + 1, "m:groupChrPr");
        let escaped = escape_xml_attr(&sanitize_xml_chars(&chr.to_string()));
        self.empty_attrs(depth + 2, "m:chr", &format!("m:val=\"{escaped}\""));
        let pos = if top { "top" } else { "bot" };
        self.empty_attrs(depth + 2, "m:pos", &format!("m:val=\"{pos}\""));
        self.close(depth + 1, "m:groupChrPr");
        self.write_argument("e", base, ctx, depth + 1);
        self.close(depth, "m:groupChr");
    }

    fn write_brace(
        &mut self,
        node: &IrNode,
        body: &IrNode,
        annotation: Option<&IrNode>,
        over: bool,
        ctx: Context,
        depth: usize,
    ) {
        let chr = if over { '\u{23DE}' } else { '\u{23DF}' };
        if let Some(annotation) = annotation {
            self.loss(
                "brace_annotation_approx",
                node,
                "OMML brace annotation becomes an over/under limit wrapper",
            );
            let wrapper = if over { "m:limUpp" } else { "m:limLow" };
            self.open(depth, wrapper);
            self.open(depth + 1, "m:e");
            self.write_group_chr(body, chr, over, ctx, depth + 2);
            self.close(depth + 1, "m:e");
            self.write_argument("lim", annotation, ctx, depth + 1);
            self.close(depth, wrapper);
        } else {
            self.write_group_chr(body, chr, over, ctx, depth);
        }
    }

    fn write_limit_wrapper(
        &mut self,
        tag: &str,
        base: &IrNode,
        limit: &IrNode,
        ctx: Context,
        depth: usize,
    ) {
        self.open(depth, tag);
        self.write_argument("e", base, ctx, depth + 1);
        self.write_argument("lim", limit, ctx, depth + 1);
        self.close(depth, tag);
    }

    fn write_stretchy_arrow(
        &mut self,
        node: &IrNode,
        symbol: char,
        above: &IrNode,
        below: Option<&IrNode>,
        ctx: Context,
        depth: usize,
    ) {
        let has_above = !is_empty_row(above);
        let has_below = below.is_some_and(|node| !is_empty_row(node));
        if !has_above && !has_below {
            self.write_symbol_run(node, symbol, ctx, depth);
            return;
        }
        if has_below {
            self.open(depth, "m:limLow");
            self.open(depth + 1, "m:e");
            if has_above {
                self.open(depth + 2, "m:limUpp");
                self.open(depth + 3, "m:e");
                self.write_symbol_run(node, symbol, ctx, depth + 4);
                self.close(depth + 3, "m:e");
                self.write_argument("lim", above, ctx, depth + 3);
                self.close(depth + 2, "m:limUpp");
            } else {
                self.write_symbol_run(node, symbol, ctx, depth + 2);
            }
            self.close(depth + 1, "m:e");
            if let Some(below) = below {
                self.write_argument("lim", below, ctx, depth + 1);
            }
            self.close(depth, "m:limLow");
        } else {
            self.open(depth, "m:limUpp");
            self.open(depth + 1, "m:e");
            self.write_symbol_run(node, symbol, ctx, depth + 2);
            self.close(depth + 1, "m:e");
            self.write_argument("lim", above, ctx, depth + 1);
            self.close(depth, "m:limUpp");
        }
    }

    fn write_symbol_run(&mut self, node: &IrNode, symbol: char, ctx: Context, depth: usize) {
        let text = symbol.to_string();
        let variant = ctx.variant.unwrap_or(MathVariant::Normal);
        if all_token_chars(&text) {
            self.write_token_run(node, &text, variant, ctx.color, depth);
        } else {
            self.loss(
                "literal_as_text",
                node,
                "symbol is emitted as a literal text run",
            );
            self.write_literal_run(node, &text, variant_text_style(variant), ctx.color, depth);
        }
    }

    fn write_attach(&mut self, node: &IrNode, ctx: Context, depth: usize) {
        let NodeKind::Attach {
            base,
            top,
            bottom,
            top_left,
            bottom_left,
            top_right,
            bottom_right,
        } = &node.kind
        else {
            return;
        };
        let top = top.as_deref();
        let bottom = bottom.as_deref();
        let top_left = top_left.as_deref();
        let bottom_left = bottom_left.as_deref();
        let top_right = top_right.as_deref();
        let bottom_right = bottom_right.as_deref();
        let has_any = top.is_some()
            || bottom.is_some()
            || top_left.is_some()
            || bottom_left.is_some()
            || top_right.is_some()
            || bottom_right.is_some();
        if !has_any {
            self.write_node(base, ctx, depth);
            return;
        }
        self.loss(
            "attach_approx",
            node,
            "OMML has no exact corner/limit attachments; uses limit and pre/post script wrappers",
        );
        let mut layers = Vec::new();
        if let Some(annotation) = top {
            layers.push(AttachLayer::Above(annotation));
        }
        if let Some(annotation) = bottom {
            layers.push(AttachLayer::Below(annotation));
        }
        if top_right.is_some() || bottom_right.is_some() {
            layers.push(AttachLayer::Post {
                sup: top_right,
                sub: bottom_right,
            });
        }
        if top_left.is_some() || bottom_left.is_some() {
            layers.push(AttachLayer::Pre {
                sup: top_left,
                sub: bottom_left,
            });
        }
        self.write_attach_layers(base, &layers, ctx, depth);
    }

    fn write_attach_layers(
        &mut self,
        base: &IrNode,
        layers: &[AttachLayer<'_>],
        ctx: Context,
        depth: usize,
    ) {
        let Some((first, rest)) = layers.split_first() else {
            self.write_node(base, ctx, depth);
            return;
        };
        match first {
            AttachLayer::Pre { sup, sub } => {
                self.open(depth, "m:sPre");
                match sub {
                    Some(sub) => self.write_argument("sub", sub, ctx, depth + 1),
                    None => self.write_empty_argument("sub", depth + 1),
                }
                match sup {
                    Some(sup) => self.write_argument("sup", sup, ctx, depth + 1),
                    None => self.write_empty_argument("sup", depth + 1),
                }
                self.open(depth + 1, "m:e");
                self.write_attach_layers(base, rest, ctx, depth + 2);
                self.close(depth + 1, "m:e");
                self.close(depth, "m:sPre");
            }
            AttachLayer::Post { sup, sub } => {
                self.open(depth, "m:sSubSup");
                self.open(depth + 1, "m:e");
                self.write_attach_layers(base, rest, ctx, depth + 2);
                self.close(depth + 1, "m:e");
                match sub {
                    Some(sub) => self.write_argument("sub", sub, ctx, depth + 1),
                    None => self.write_empty_argument("sub", depth + 1),
                }
                match sup {
                    Some(sup) => self.write_argument("sup", sup, ctx, depth + 1),
                    None => self.write_empty_argument("sup", depth + 1),
                }
                self.close(depth, "m:sSubSup");
            }
            AttachLayer::Above(annotation) => {
                self.open(depth, "m:limUpp");
                self.open(depth + 1, "m:e");
                self.write_attach_layers(base, rest, ctx, depth + 2);
                self.close(depth + 1, "m:e");
                self.write_argument("lim", annotation, ctx, depth + 1);
                self.close(depth, "m:limUpp");
            }
            AttachLayer::Below(annotation) => {
                self.open(depth, "m:limLow");
                self.open(depth + 1, "m:e");
                self.write_attach_layers(base, rest, ctx, depth + 2);
                self.close(depth + 1, "m:e");
                self.write_argument("lim", annotation, ctx, depth + 1);
                self.close(depth, "m:limLow");
            }
        }
    }

    fn write_grid(&mut self, node: &IrNode, ctx: Context, depth: usize) {
        let NodeKind::Grid {
            kind,
            columns,
            rows,
            augment,
        } = &node.kind
        else {
            return;
        };
        let kind = *kind;
        let columns = columns.as_slice();
        let rows = rows.as_slice();
        let augment = *augment;
        if augment.is_some() {
            self.loss(
                "grid_augment_ignored",
                node,
                "OMML has no augmentation line in a matrix",
            );
        }
        if node.presentation.row_gap.is_some() || node.presentation.column_gap.is_some() {
            self.loss(
                "grid_gap_ignored",
                node,
                "OMML has no explicit matrix row or column gaps in this subset",
            );
        }
        let reverse = node.presentation.reverse.unwrap_or(false);
        if reverse && !matches!(kind, GridKind::Cases { .. }) {
            self.loss(
                "grid_reverse_ignored",
                node,
                "grid reverse hint is only supported for cases",
            );
        }
        if rows.is_empty() || rows.iter().any(|row| row.is_empty()) {
            self.loss(
                "grid_empty_approx",
                node,
                "empty grid rows are emitted as a single empty cell",
            );
        }
        match kind {
            GridKind::Matrix { left, right } => {
                if left.is_some() || right.is_some() {
                    self.open(depth, "m:d");
                    self.open(depth + 1, "m:dPr");
                    let left_value = left.map(|ch| ch.to_string()).unwrap_or_default();
                    let right_value = right.map(|ch| ch.to_string()).unwrap_or_default();
                    let escaped_left = escape_xml_attr(&sanitize_xml_chars(&left_value));
                    let escaped_right = escape_xml_attr(&sanitize_xml_chars(&right_value));
                    self.empty_attrs(depth + 2, "m:begChr", &format!("m:val=\"{escaped_left}\""));
                    self.empty_attrs(depth + 2, "m:endChr", &format!("m:val=\"{escaped_right}\""));
                    self.close(depth + 1, "m:dPr");
                    self.open(depth + 1, "m:e");
                    self.write_m_matrix(node, columns, rows, ctx, depth + 2);
                    self.close(depth + 1, "m:e");
                    self.close(depth, "m:d");
                } else {
                    self.write_m_matrix(node, columns, rows, ctx, depth);
                }
            }
            GridKind::Array => {
                self.loss(
                    "grid_kind_approx",
                    node,
                    "OMML array maps to a plain matrix and parses back as Matrix",
                );
                self.write_m_matrix(node, columns, rows, ctx, depth);
            }
            GridKind::Cases { display } => {
                if display && node.presentation.display != Some(true) {
                    self.loss(
                        "display_hint_ignored",
                        node,
                        "cases display hint is not represented in OMML",
                    );
                }
                self.loss(
                    "grid_kind_approx",
                    node,
                    "OMML cases maps to a delimited matrix and parses back as Matrix",
                );
                self.open(depth, "m:d");
                self.open(depth + 1, "m:dPr");
                let (left_value, right_value) = if reverse {
                    (String::new(), "{".to_string())
                } else {
                    ("{".to_string(), String::new())
                };
                self.empty_attrs(depth + 2, "m:begChr", &format!("m:val=\"{left_value}\""));
                self.empty_attrs(depth + 2, "m:endChr", &format!("m:val=\"{right_value}\""));
                self.close(depth + 1, "m:dPr");
                self.open(depth + 1, "m:e");
                self.write_m_matrix(node, columns, rows, ctx, depth + 2);
                self.close(depth + 1, "m:e");
                self.close(depth, "m:d");
            }
            GridKind::Aligned
            | GridKind::AlignedAt { .. }
            | GridKind::Gathered
            | GridKind::Substack => {
                if !matches!(kind, GridKind::Aligned) {
                    self.loss(
                        "grid_kind_approx",
                        node,
                        format!("OMML equation array approximates grid kind {kind:?}"),
                    );
                }
                if !columns.is_empty() || rows.iter().any(|row| row.len() > 1) {
                    self.loss(
                        "grid_columns_ignored",
                        node,
                        "OMML equation array stores each row as one cell",
                    );
                }
                self.write_eq_array(node, rows, ctx, depth);
            }
        }
    }

    fn write_m_matrix(
        &mut self,
        _node: &IrNode,
        columns: &[Alignment],
        rows: &[Vec<IrNode>],
        ctx: Context,
        depth: usize,
    ) {
        self.open(depth, "m:m");
        if !columns.is_empty() {
            self.open(depth + 1, "m:mPr");
            self.open(depth + 2, "m:mcs");
            let mut index = 0usize;
            while index < columns.len() {
                let alignment = columns[index];
                let mut count = 1usize;
                while index + count < columns.len() && columns[index + count] == alignment {
                    count += 1;
                }
                self.open(depth + 3, "m:mc");
                self.open(depth + 4, "m:mcPr");
                self.empty_attrs(depth + 5, "m:count", &format!("m:val=\"{count}\""));
                let jc = match alignment {
                    Alignment::Left => "left",
                    Alignment::Center => "center",
                    Alignment::Right => "right",
                };
                self.empty_attrs(depth + 5, "m:mcJc", &format!("m:val=\"{jc}\""));
                self.close(depth + 4, "m:mcPr");
                self.close(depth + 3, "m:mc");
                index += count;
            }
            self.close(depth + 2, "m:mcs");
            self.close(depth + 1, "m:mPr");
        }
        if rows.is_empty() {
            self.open(depth + 1, "m:mr");
            self.write_empty_argument("e", depth + 2);
            self.close(depth + 1, "m:mr");
        } else {
            for row in rows {
                self.open(depth + 1, "m:mr");
                if row.is_empty() {
                    self.write_empty_argument("e", depth + 2);
                } else {
                    for cell in row {
                        self.write_argument("e", cell, ctx, depth + 2);
                    }
                }
                self.close(depth + 1, "m:mr");
            }
        }
        self.close(depth, "m:m");
    }

    fn write_eq_array(&mut self, _node: &IrNode, rows: &[Vec<IrNode>], ctx: Context, depth: usize) {
        self.open(depth, "m:eqArr");
        if rows.is_empty() {
            self.write_empty_argument("e", depth + 1);
        } else {
            for row in rows {
                if row.is_empty() {
                    self.write_empty_argument("e", depth + 1);
                } else if row.len() == 1 {
                    if let Some(cell) = row.first() {
                        self.write_argument("e", cell, ctx, depth + 1);
                    }
                } else {
                    self.open(depth + 1, "m:e");
                    for cell in row {
                        self.write_node(cell, ctx, depth + 2);
                    }
                    self.close(depth + 1, "m:e");
                }
            }
        }
        self.close(depth, "m:eqArr");
    }

    fn write_color_rpr(&mut self, depth: usize, color: IrColor) {
        self.open(depth, "w:rPr");
        let hex = format!("{:02X}{:02X}{:02X}", color.r, color.g, color.b);
        self.empty_attrs(depth + 1, "w:color", &format!("w:val=\"{hex}\""));
        self.close(depth, "w:rPr");
    }

    fn sanitized_text(&mut self, node: &IrNode, text: &str) -> String {
        let sanitized = sanitize_xml_chars(text);
        if sanitized != text {
            self.loss(
                "invalid_char_replaced",
                node,
                "invalid XML characters in text are replaced with U+FFFD",
            );
        }
        sanitized
    }

    fn write_token_run(
        &mut self,
        node: &IrNode,
        text: &str,
        variant: MathVariant,
        color: Option<IrColor>,
        depth: usize,
    ) {
        let (script, style, approx) = math_variant_run_style(variant);
        if approx {
            self.loss(
                "variant_approx",
                node,
                format!("OMML approximates math variant {variant:?} as script"),
            );
        }
        let sanitized = self.sanitized_text(node, text);
        let escaped = escape_xml_text(&sanitized);
        self.open(depth, "m:r");
        self.open(depth + 1, "m:rPr");
        if let Some(script) = script {
            self.empty_attrs(depth + 2, "m:scr", &format!("m:val=\"{script}\""));
        }
        self.empty_attrs(depth + 2, "m:sty", &format!("m:val=\"{style}\""));
        self.close(depth + 1, "m:rPr");
        if let Some(color) = color {
            self.write_color_rpr(depth + 1, color);
        }
        self.text_element(depth + 1, "m:t", "", &escaped);
        self.close(depth, "m:r");
    }

    fn write_literal_run(
        &mut self,
        node: &IrNode,
        text: &str,
        style: TextStyle,
        color: Option<IrColor>,
        depth: usize,
    ) {
        let sanitized = self.sanitized_text(node, text);
        let escaped = escape_xml_text(&sanitized);
        self.open(depth, "m:r");
        self.open(depth + 1, "m:rPr");
        self.empty(depth + 2, "m:nor");
        if style.mono {
            self.empty_attrs(depth + 2, "m:scr", "m:val=\"monospace\"");
        }
        let style_value = match (style.bold, style.italic) {
            (false, false) => None,
            (true, false) => Some("b"),
            (false, true) => Some("i"),
            (true, true) => Some("bi"),
        };
        if let Some(style_value) = style_value {
            self.empty_attrs(depth + 2, "m:sty", &format!("m:val=\"{style_value}\""));
        }
        self.close(depth + 1, "m:rPr");
        if let Some(color) = color {
            self.write_color_rpr(depth + 1, color);
        }
        self.text_element(depth + 1, "m:t", "xml:space=\"preserve\"", &escaped);
        self.close(depth, "m:r");
    }
}

struct ScriptParts<'a> {
    base: &'a IrNode,
    superscript: Option<&'a IrNode>,
    subscript: Option<&'a IrNode>,
}

enum AttachLayer<'a> {
    Pre {
        sup: Option<&'a IrNode>,
        sub: Option<&'a IrNode>,
    },
    Post {
        sup: Option<&'a IrNode>,
        sub: Option<&'a IrNode>,
    },
    Above(&'a IrNode),
    Below(&'a IrNode),
}

fn strike_geometry_present(presentation: &Presentation) -> bool {
    presentation.length_percent.is_some()
        || presentation.length_em.is_some()
        || presentation.inverted.is_some()
        || presentation.cross.is_some()
        || presentation.angle.is_some()
        || presentation.stroke_width.is_some()
        || presentation.stroke_color.is_some()
}

fn is_empty_row(node: &IrNode) -> bool {
    matches!(&node.kind, NodeKind::Row { children } if children.is_empty())
}

fn plain_large_operator(node: &IrNode) -> Option<(char, bool)> {
    if node.extensions.is_empty()
        && node.presentation == Presentation::default()
        && let NodeKind::LargeOperator {
            symbol,
            limits_default,
        } = &node.kind
    {
        return Some((*symbol, *limits_default));
    }
    None
}

fn limit_base_is_operator(node: &IrNode) -> bool {
    match &node.kind {
        NodeKind::LargeOperator { .. } | NodeKind::OperatorName { .. } => true,
        NodeKind::Row { children } if children.len() == 1 => {
            children.first().is_some_and(limit_base_is_operator)
        }
        NodeKind::Style { body, .. }
        | NodeKind::SizeMode { body, .. }
        | NodeKind::RoleOverride { body, .. }
        | NodeKind::Group { body } => limit_base_is_operator(body),
        _ => false,
    }
}

fn is_limit_operator_name(name: &str) -> bool {
    matches!(
        name,
        "lim" | "limsup" | "liminf" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "ker" | "Pr"
    )
}

fn is_large_operator_char(ch: char) -> bool {
    matches!(
        ch,
        '∑' | '∏'
            | '∐'
            | '⋃'
            | '⋂'
            | '⨁'
            | '⨂'
            | '⨀'
            | '⨄'
            | '⨆'
            | '⋁'
            | '⋀'
            | '∫'
            | '∬'
            | '∭'
            | '∮'
            | '∯'
            | '∰'
    )
}

fn limits_default_for_symbol(symbol: char) -> bool {
    !matches!(symbol, '∫' | '∬' | '∭' | '∮' | '∯' | '∰')
}

fn role_for_char(ch: char) -> MathRole {
    const REL: &str = "=<>≤≥≈≠≡∼≃≅∝≪≫→←↔⇒⇐⇔⟶⟵⟷⟸⟹⟺↦∈∉∋⊂⊆⊃⊇⊊⊋∣∥⊥⊢⊨";
    match ch {
        '+' | '-' | '−' | '±' | '∓' | '×' | '÷' | '·' | '∗' | '⋆' | '∘' | '∪' | '∩' | '∧' | '∨'
        | '⊕' | '⊗' | '∖' => MathRole::Binary,
        ',' | ';' | ':' => MathRole::Punctuation,
        '(' | '[' | '{' | '⟨' | '⌊' | '⌈' => MathRole::Opening,
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' => MathRole::Closing,
        _ if REL.contains(ch) => MathRole::Relation,
        _ => MathRole::Ordinary,
    }
}

fn accent_spec_from_char(chr: char) -> AccentSpec {
    match chr {
        '^' | '\u{0302}' => AccentSpec::Above('\u{0302}'),
        '~' | '\u{0303}' => AccentSpec::Above('\u{0303}'),
        '´' | '\u{0301}' => AccentSpec::Above('\u{0301}'),
        '`' | '\u{0300}' => AccentSpec::Above('\u{0300}'),
        '˘' | '\u{0306}' => AccentSpec::Above('\u{0306}'),
        'ˇ' | '\u{030C}' => AccentSpec::Above('\u{030C}'),
        '°' | '\u{030A}' => AccentSpec::Above('\u{030A}'),
        '→' | '\u{20D7}' => AccentSpec::ArrowAbove,
        '¯' | '\u{203E}' => AccentSpec::Overline,
        '_' | '\u{0332}' => AccentSpec::Underline,
        '˙' | '\u{0307}' => AccentSpec::Dots { count: 1 },
        '¨' | '\u{0308}' => AccentSpec::Dots { count: 2 },
        '\u{20DB}' => AccentSpec::Dots { count: 3 },
        other => AccentSpec::Above(other),
    }
}

fn is_brace_group_chr(ch: char) -> bool {
    matches!(
        ch,
        '{' | '}' | '\u{23DE}' | '\u{23DF}' | '\u{FE37}' | '\u{FE38}'
    )
}

fn is_stretch_group_chr(ch: char) -> bool {
    matches!(
        ch,
        '(' | ')'
            | '['
            | ']'
            | '|'
            | '‖'
            | '⟨'
            | '⟩'
            | '\u{23B4}'
            | '\u{23B5}'
            | '\u{2322}'
            | '\u{2323}'
    )
}

fn is_group_chr(ch: char) -> bool {
    is_brace_group_chr(ch) || is_stretch_group_chr(ch)
}

fn is_known_math_char(ch: char) -> bool {
    if ch.is_alphanumeric() || ch.is_whitespace() {
        return true;
    }
    if ch.is_ascii_punctuation() {
        return true;
    }
    matches!(
        ch,
        '\u{00A0}'..='\u{00FF}'
            | '\u{0300}'..='\u{036F}'
            | '\u{2000}'..='\u{206F}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{2100}'..='\u{214F}'
            | '\u{2190}'..='\u{21FF}'
            | '\u{2200}'..='\u{22FF}'
            | '\u{2300}'..='\u{23FF}'
            | '\u{2500}'..='\u{257F}'
            | '\u{27C0}'..='\u{27EF}'
            | '\u{27F0}'..='\u{27FF}'
            | '\u{2980}'..='\u{29FF}'
            | '\u{2A00}'..='\u{2AFF}'
            | '\u{3008}'..='\u{3011}'
    )
}

fn all_token_chars(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| !ch.is_whitespace() && is_known_math_char(ch))
}

fn has_multi_letter_run(text: &str) -> bool {
    let mut previous_alphabetic = false;
    for ch in text.chars() {
        if ch.is_alphabetic() {
            if previous_alphabetic {
                return true;
            }
            previous_alphabetic = true;
        } else {
            previous_alphabetic = false;
        }
    }
    false
}

fn is_number_literal(text: &str) -> bool {
    let mut has_digit = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            has_digit = true;
        } else if ch != '.' {
            return false;
        }
    }
    has_digit
}

fn variant_text_style(variant: MathVariant) -> TextStyle {
    TextStyle {
        bold: matches!(
            variant,
            MathVariant::Bold
                | MathVariant::BoldItalic
                | MathVariant::BoldScript
                | MathVariant::BoldFraktur
                | MathVariant::SansSerifBold
        ),
        italic: matches!(
            variant,
            MathVariant::Italic
                | MathVariant::BoldItalic
                | MathVariant::Script
                | MathVariant::BoldScript
                | MathVariant::Calligraphic
        ),
        mono: matches!(variant, MathVariant::Monospace),
    }
}

fn math_variant_run_style(variant: MathVariant) -> (Option<&'static str>, &'static str, bool) {
    match variant {
        MathVariant::Normal => (None, "p", false),
        MathVariant::Italic => (None, "i", false),
        MathVariant::Bold => (None, "b", false),
        MathVariant::BoldItalic => (None, "bi", false),
        MathVariant::Calligraphic => (Some("script"), "p", true),
        MathVariant::Script => (Some("script"), "p", false),
        MathVariant::BoldScript => (Some("script"), "b", false),
        MathVariant::Fraktur => (Some("fraktur"), "p", false),
        MathVariant::BoldFraktur => (Some("fraktur"), "b", false),
        MathVariant::DoubleStruck => (Some("double-struck"), "p", false),
        MathVariant::SansSerif => (Some("sans-serif"), "p", false),
        MathVariant::SansSerifBold => (Some("sans-serif"), "b", false),
        MathVariant::Monospace => (Some("monospace"), "p", false),
    }
}

fn sanitize_xml_chars(text: &str) -> String {
    text.chars()
        .map(|ch| if is_xml_char(ch) { ch } else { '\u{FFFD}' })
        .collect()
}

fn is_xml_char(ch: char) -> bool {
    matches!(ch, '\u{9}' | '\u{A}' | '\u{D}')
        || ('\u{20}'..='\u{D7FF}').contains(&ch)
        || ('\u{E000}'..='\u{FFFD}').contains(&ch)
        || ('\u{10000}'..='\u{10FFFF}').contains(&ch)
}

fn escape_xml_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_xml_attr(text: &str) -> String {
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
