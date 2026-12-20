//! Typst math input frontend.
//!
//! The frontend parses a practical, closed subset of Typst math mode directly
//! into the canonical Math IR without invoking the Typst compiler.

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, GridKind, IrNode, LimitsPlacement,
    MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, SourceMapEntry, SourceSpan, TextStyle,
};
use serde_json::{Value, json};

use crate::contract::{Frontend, FrontendCapabilities, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the supported Typst math subset.
pub const TYPST_MATH_INPUT_VERSION: &str = "typst-math-subset/1";

const SUPPORTED: &[&str] = &[
    "math mode identifiers, numbers, symbols and shorthands",
    "fractions with / and frac(), roots with sqrt() and root()",
    "scripts, primes, limits() and scripts() placement overrides",
    "matched delimiters, lr(), abs(), norm(), floor() and ceil()",
    "mat(), vec(), cases(), binom() and aligned equations with & and line breaks",
    "accents, overline and underline, underbrace and overbrace, cancel()",
    "class(), op(), display sizes and math styles",
    "quoted text runs and explicit thin, med, thick, quad and wide spaces",
];

const UNSUPPORTED: &[&str] = &[
    "Typst document markup and code expressions",
    "set rules, show rules, user functions and packages",
    "attach() corner attachments, stretch(), mid() and general accent()",
    "overbracket, underbracket, overparen, underparen, overshell and undershell",
    "round(), scr(), color, fill, stroke and layout functions",
    "layout-only options such as size, gap, augment, reverse and cramped",
    "array and dictionary option values outside delim pair literals",
];

const FUNCTIONS: &[&str] = &[
    "sqrt",
    "root",
    "frac",
    "binom",
    "mat",
    "vec",
    "cases",
    "lr",
    "abs",
    "norm",
    "floor",
    "ceil",
    "hat",
    "tilde",
    "grave",
    "acute",
    "macron",
    "breve",
    "caron",
    "diaer",
    "dot",
    "dot.double",
    "arrow",
    "underline",
    "overline",
    "underbrace",
    "overbrace",
    "cancel",
    "class",
    "op",
    "limits",
    "scripts",
    "display",
    "inline",
    "script",
    "sscript",
    "upright",
    "italic",
    "bold",
    "serif",
    "sans",
    "frak",
    "mono",
    "bb",
    "cal",
];

const GREEK: &[(&str, char)] = &[
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ϵ'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("omicron", 'ο'),
    ("pi", 'π'),
    ("rho", 'ρ'),
    ("sigma", 'σ'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("phi", 'ϕ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Theta", 'Θ'),
    ("Lambda", 'Λ'),
    ("Xi", 'Ξ'),
    ("Pi", 'Π'),
    ("Sigma", 'Σ'),
    ("Upsilon", 'Υ'),
    ("Phi", 'Φ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
    ("epsilon.alt", 'ε'),
    ("theta.alt", 'ϑ'),
    ("phi.alt", 'φ'),
    ("pi.alt", 'ϖ'),
];

const LARGE_OPERATORS: &[(&str, char, bool)] = &[
    ("sum", '∑', true),
    ("product", '∏', true),
    ("integral", '∫', false),
    ("integral.double", '∬', false),
    ("integral.triple", '∭', false),
    ("integral.cont", '∮', false),
    ("union.big", '⋃', true),
    ("inter.big", '⋂', true),
];

const OPERATOR_NAMES: &[(&str, bool)] = &[
    ("arccos", false),
    ("arcsin", false),
    ("arctan", false),
    ("arg", false),
    ("cos", false),
    ("cosh", false),
    ("cot", false),
    ("coth", false),
    ("csc", false),
    ("csch", false),
    ("ctg", false),
    ("deg", false),
    ("det", true),
    ("dim", false),
    ("exp", false),
    ("gcd", true),
    ("lcm", false),
    ("hom", false),
    ("id", false),
    ("im", false),
    ("inf", true),
    ("ker", false),
    ("lg", false),
    ("lim", true),
    ("liminf", true),
    ("limsup", true),
    ("ln", false),
    ("log", false),
    ("max", true),
    ("min", true),
    ("mod", false),
    ("Pr", true),
    ("sec", false),
    ("sech", false),
    ("sin", false),
    ("sinc", false),
    ("sinh", false),
    ("sup", true),
    ("tan", false),
    ("tanh", false),
    ("tg", false),
    ("tr", false),
];

const SYMBOLS: &[(&str, char, MathRole)] = &[
    ("approx", '≈', MathRole::Relation),
    ("equiv", '≡', MathRole::Relation),
    ("prec", '≺', MathRole::Relation),
    ("succ", '≻', MathRole::Relation),
    ("in", '∈', MathRole::Relation),
    ("in.not", '∉', MathRole::Relation),
    ("subset", '⊂', MathRole::Relation),
    ("subset.eq", '⊆', MathRole::Relation),
    ("supset", '⊃', MathRole::Relation),
    ("supset.eq", '⊇', MathRole::Relation),
    ("perp", '⊥', MathRole::Relation),
    ("parallel", '∥', MathRole::Relation),
    ("gt.eq", '≥', MathRole::Relation),
    ("lt.eq", '≤', MathRole::Relation),
    ("eq.not", '≠', MathRole::Relation),
    ("gt.eq.not", '≱', MathRole::Relation),
    ("lt.eq.not", '≰', MathRole::Relation),
    ("times", '×', MathRole::Binary),
    ("div", '÷', MathRole::Binary),
    ("dot", '·', MathRole::Binary),
    ("dot.c", '·', MathRole::Binary),
    ("ast", '∗', MathRole::Binary),
    ("star", '⋆', MathRole::Binary),
    ("circle", '∘', MathRole::Binary),
    ("bullet", '•', MathRole::Binary),
    ("plus.minus", '±', MathRole::Binary),
    ("minus.plus", '∓', MathRole::Binary),
    ("union", '∪', MathRole::Binary),
    ("inter", '∩', MathRole::Binary),
    ("arrow.r", '→', MathRole::Relation),
    ("arrow.l", '←', MathRole::Relation),
    ("arrow.t", '↑', MathRole::Relation),
    ("arrow.b", '↓', MathRole::Relation),
    ("arrow.r.double", '⇒', MathRole::Relation),
    ("arrow.l.r", '↔', MathRole::Relation),
    ("arrow.r.long", '⟶', MathRole::Relation),
    ("mapsto", '↦', MathRole::Relation),
    ("oo", '∞', MathRole::Ordinary),
    ("infinity", '∞', MathRole::Ordinary),
    ("emptyset", '∅', MathRole::Ordinary),
    ("NN", 'ℕ', MathRole::Ordinary),
    ("RR", 'ℝ', MathRole::Ordinary),
    ("ZZ", 'ℤ', MathRole::Ordinary),
    ("QQ", 'ℚ', MathRole::Ordinary),
    ("CC", 'ℂ', MathRole::Ordinary),
    ("forall", '∀', MathRole::Ordinary),
    ("exists", '∃', MathRole::Ordinary),
    ("partial", '∂', MathRole::Ordinary),
    ("nabla", '∇', MathRole::Ordinary),
    ("dots.h", '…', MathRole::Ordinary),
    ("dots.c", '⋯', MathRole::Ordinary),
    ("dots.v", '⋮', MathRole::Ordinary),
    ("dots.down", '⋱', MathRole::Ordinary),
    ("dots.h.c", '⋯', MathRole::Ordinary),
];

const SPACES: &[(&str, f64)] = &[
    ("thin", 1.0 / 6.0),
    ("med", 4.0 / 18.0),
    ("thick", 5.0 / 18.0),
    ("quad", 1.0),
    ("wide", 2.0),
];

const SHORTHANDS: &[(&str, char, MathRole)] = &[
    ("<=>", '⇔', MathRole::Relation),
    ("<->", '↔', MathRole::Relation),
    ("...", '…', MathRole::Ordinary),
    ("|->", '↦', MathRole::Relation),
    ("->", '→', MathRole::Relation),
    ("<-", '←', MathRole::Relation),
    ("=>", '⇒', MathRole::Relation),
    ("<=", '≤', MathRole::Relation),
    (">=", '≥', MathRole::Relation),
    ("!=", '≠', MathRole::Relation),
    ("+-", '±', MathRole::Binary),
    ("-+", '∓', MathRole::Binary),
];

/// Typst math subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct TypstMathFrontend;

/// Returns whether a name is a supported Typst math function.
pub(crate) fn is_supported_function_name(name: &str) -> bool {
    FUNCTIONS.contains(&name)
}

impl TypstMathFrontend {
    /// Parses Typst math text into canonical Math IR.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        limits
            .check_input_bytes(text.len())
            .map_err(|error| error.with_format(InputFormat::TypstMath))?;
        let (start, end, block_wrapper) = outer_bounds(text)?;
        let display = options.display || block_wrapper;
        let mut parser = Parser {
            source: text,
            pos: start,
            limit: end,
            next_id: 0,
            limits,
        };
        let expression = parser.parse_document()?;
        let full_span = SourceSpan {
            start: 0,
            end: text.len(),
        };
        let mut document = MathIrDocument::new(expression)
            .with_input_format(InputFormat::TypstMath.as_str())
            .with_display(display);
        document.source_map.push(SourceMapEntry {
            node_id: document.expression.id,
            span: full_span,
            input_format: Some(InputFormat::TypstMath.as_str().to_string()),
        });
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::TypstMath))?;
        document.validate().map_err(|error| {
            InputError::new("typst_ir_invalid", error.message())
                .with_format(InputFormat::TypstMath)
                .with_span(full_span)
                .with_details(json!({ "message": error.message() }))
        })?;
        Ok(ParsedInput::from_document(
            InputFormat::TypstMath,
            document,
            Vec::new(),
        ))
    }
}

impl Frontend for TypstMathFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::TypstMath
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::TypstMath,
            versions: &[TYPST_MATH_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown names, functions and options are errors with byte spans",
            loss_codes: &[],
            max_input_bytes: InputLimits::default().max_input_bytes,
            max_depth: InputLimits::default().max_depth,
        }
    }

    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        let text = std::str::from_utf8(input).map_err(|error| {
            InputError::new(
                "invalid_utf8",
                format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
            )
            .with_format(InputFormat::TypstMath)
        })?;
        Self::parse_text(text, options, limits)
    }
}

fn outer_bounds(text: &str) -> Result<(usize, usize, bool), InputError> {
    let start = text
        .char_indices()
        .find(|(_, ch)| !ch.is_whitespace())
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    let end = text
        .char_indices()
        .rev()
        .find(|(_, ch)| !ch.is_whitespace())
        .map(|(index, ch)| index + ch.len_utf8())
        .unwrap_or(0);
    if start >= end {
        return Ok((start, start, false));
    }
    let first_dollar = text[start..].starts_with('$');
    let last_dollar = text[..end].ends_with('$');
    if !first_dollar && !last_dollar {
        return Ok((start, end, false));
    }
    if !(first_dollar && last_dollar) || end - start < 2 {
        return Err(
            InputError::new("typst_unexpected_dollar", "unmatched '$' delimiter")
                .with_span(SourceSpan { start, end })
                .with_format(InputFormat::TypstMath)
                .with_details(json!({ "position": start })),
        );
    }
    let close = end - 1;
    if close <= start {
        return Err(
            InputError::new("typst_unexpected_dollar", "unmatched '$' delimiter")
                .with_span(SourceSpan { start, end })
                .with_format(InputFormat::TypstMath)
                .with_details(json!({ "position": start })),
        );
    }
    let inner_start = start + 1;
    let inner_end = close;
    let body = &text[inner_start..inner_end];
    let block = body.chars().next().is_some_and(|ch| ch.is_whitespace())
        && body.chars().last().is_some_and(|ch| ch.is_whitespace());
    Ok((inner_start, inner_end, block))
}

#[derive(Clone, Copy, Debug)]
enum SymbolSpec {
    Identifier(char),
    Operator(char, MathRole),
    OperatorName(&'static str, bool),
    LargeOperator(char, bool),
    Space(f64),
}

#[derive(Debug)]
enum ArgValue {
    Expr(IrNode),
    String(String),
    Bool(bool),
    None,
    Alignment(Alignment),
    StringPair(String, String),
}

#[derive(Debug)]
struct Argument {
    name: Option<String>,
    value: ArgValue,
    span: SourceSpan,
}

#[derive(Debug)]
struct Primary {
    node: IrNode,
    grouped: bool,
}

#[derive(Debug)]
struct Attached {
    node: IrNode,
    grouped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeqStop {
    End,
    Char(char),
    Amp,
    Linebreak,
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    limit: usize,
    next_id: NodeId,
    limits: &'a InputLimits,
}

impl<'a> Parser<'a> {
    fn tail(&self) -> &'a str {
        &self.source[self.pos..self.limit]
    }

    fn peek(&self) -> Option<char> {
        self.tail().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn error_span(
        &self,
        code: &str,
        message: impl Into<String>,
        start: usize,
        end: usize,
    ) -> InputError {
        InputError::new(code, message)
            .with_span(SourceSpan {
                start: start.min(self.source.len()),
                end: end.min(self.source.len()).max(start.min(self.source.len())),
            })
            .with_format(InputFormat::TypstMath)
    }

    fn unexpected_token(&self, pos: usize, token: impl Into<String>) -> InputError {
        let token = token.into();
        let end = pos + token.len();
        self.error_span(
            "typst_unexpected_token",
            format!("unexpected token {token:?}"),
            pos,
            end,
        )
        .with_details(json!({ "token": token }))
    }

    fn unsupported_construct(&self, construct: &str, span: SourceSpan) -> InputError {
        self.error_span(
            "typst_unsupported",
            format!("unsupported Typst construct: {construct}"),
            span.start,
            span.end,
        )
        .with_details(json!({ "construct": construct }))
    }

    fn missing_operand(&self, construct: &str, span: SourceSpan) -> InputError {
        self.error_span(
            "typst_missing_operand",
            format!("missing operand for {construct}"),
            span.start,
            span.end,
        )
        .with_details(json!({ "construct": construct }))
    }

    fn invalid_option(
        &self,
        function: &str,
        option: &str,
        start: usize,
        end: usize,
        value: Value,
    ) -> InputError {
        self.error_span(
            "typst_invalid_option",
            format!("invalid option '{option}' for '{function}'"),
            start,
            end,
        )
        .with_details(json!({
            "function": function,
            "option": option,
            "value": value,
        }))
    }

    fn unclosed_call(&self, open_pos: usize) -> InputError {
        self.error_span(
            "typst_unclosed",
            "unclosed function call",
            open_pos,
            self.limit,
        )
        .with_details(json!({ "delimiter": ")" }))
    }

    fn node(&mut self, kind: NodeKind, span: SourceSpan) -> IrNode {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut node = IrNode::new(id, kind);
        node.span = Some(span);
        node
    }

    fn row(&mut self, children: Vec<IrNode>, start: usize, end: usize) -> IrNode {
        self.node(NodeKind::Row { children }, SourceSpan { start, end })
    }

    fn collapse_row(&mut self, mut children: Vec<IrNode>, start: usize, end: usize) -> IrNode {
        match children.len() {
            0 => self.row(Vec::new(), start, end),
            1 => children
                .pop()
                .unwrap_or_else(|| self.row(Vec::new(), start, end)),
            _ => self.row(children, start, end),
        }
    }

    fn ensure_row(&mut self, node: IrNode, fallback: SourceSpan) -> IrNode {
        if matches!(&node.kind, NodeKind::Row { .. }) {
            node
        } else {
            let span = node.span.unwrap_or(fallback);
            self.node(
                NodeKind::Row {
                    children: vec![node],
                },
                span,
            )
        }
    }

    fn unwrap_group(node: IrNode) -> IrNode {
        let mut node = node;
        let kind = node.kind;
        match kind {
            NodeKind::Fenced {
                left, body, right, ..
            } if left.glyph == Some('(')
                && right.glyph == Some(')')
                && matches!(left.size, DelimiterSize::Auto)
                && matches!(right.size, DelimiterSize::Auto) =>
            {
                *body
            }
            other => {
                node.kind = other;
                node
            }
        }
    }

    fn starts_with(&self, pattern: &str) -> bool {
        self.tail().starts_with(pattern)
    }

    fn skip_trivia(&mut self) -> Result<(), InputError> {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.starts_with("//") {
                self.pos += 2;
                while let Some(ch) = self.bump() {
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }
            if self.starts_with("/*") {
                let start = self.pos;
                self.pos += 2;
                let mut closed = false;
                while self.pos < self.limit {
                    if self.starts_with("*/") {
                        self.pos += 2;
                        closed = true;
                        break;
                    }
                    self.bump();
                }
                if !closed {
                    return Err(self
                        .error_span(
                            "typst_unclosed",
                            "unclosed block comment",
                            start,
                            self.limit,
                        )
                        .with_details(json!({ "kind": "block comment" })));
                }
                continue;
            }
            break;
        }
        Ok(())
    }

    fn is_linebreak_here(&self) -> bool {
        let mut chars = self.tail().chars();
        if chars.next() != Some('\\') {
            return false;
        }
        match chars.next() {
            None => true,
            Some(ch) => ch.is_whitespace(),
        }
    }

    fn parse_document(&mut self) -> Result<IrNode, InputError> {
        let mut rows: Vec<Vec<IrNode>> = Vec::new();
        let mut current_row: Vec<IrNode> = Vec::new();
        let mut has_alignment = false;
        let mut has_linebreak = false;
        loop {
            let cell_start = self.pos;
            let (children, stop) = self.parse_sequence_until(&[], true, true, 0)?;
            let cell_end = self.pos;
            current_row.push(self.row(children, cell_start, cell_end));
            match stop {
                SeqStop::End => {
                    rows.push(current_row);
                    break;
                }
                SeqStop::Amp => {
                    has_alignment = true;
                    self.bump();
                }
                SeqStop::Linebreak => {
                    has_linebreak = true;
                    self.bump();
                    rows.push(std::mem::take(&mut current_row));
                    self.skip_trivia()?;
                    if self.pos >= self.limit {
                        break;
                    }
                }
                SeqStop::Char(ch) => {
                    return Err(self.unexpected_token(self.pos, ch.to_string()));
                }
            }
        }
        let full_span = SourceSpan {
            start: 0,
            end: self.source.len(),
        };
        if has_alignment || has_linebreak {
            let max_columns = rows.iter().map(Vec::len).max().unwrap_or(0);
            let columns = (0..max_columns)
                .map(|index| {
                    if index.is_multiple_of(2) {
                        Alignment::Right
                    } else {
                        Alignment::Left
                    }
                })
                .collect();
            Ok(self.node(
                NodeKind::Grid {
                    kind: GridKind::Aligned,
                    columns,
                    rows,
                },
                full_span,
            ))
        } else {
            let mut only_row = rows.pop().unwrap_or_default();
            let cell = only_row.pop();
            let children = match cell {
                Some(node) => match node.kind {
                    NodeKind::Row { children } => children,
                    other => {
                        let id = node.id;
                        let mut rebuilt = IrNode::new(id, other);
                        rebuilt.presentation = node.presentation;
                        rebuilt.span = node.span;
                        rebuilt.extensions = node.extensions;
                        vec![rebuilt]
                    }
                },
                None => Vec::new(),
            };
            Ok(self.row(children, full_span.start, full_span.end))
        }
    }

    fn parse_sequence_until(
        &mut self,
        stops: &[char],
        allow_amp: bool,
        allow_linebreak: bool,
        depth: u64,
    ) -> Result<(Vec<IrNode>, SeqStop), InputError> {
        if depth > self.limits.max_recursion_depth {
            return Err(InputError::limit(
                InputLimitKind::RecursionDepth,
                self.limits.max_recursion_depth,
            )
            .with_format(InputFormat::TypstMath));
        }
        let mut nodes = Vec::new();
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                return Ok((nodes, SeqStop::End));
            }
            let Some(ch) = self.peek() else {
                return Ok((nodes, SeqStop::End));
            };
            if stops.contains(&ch) {
                return Ok((nodes, SeqStop::Char(ch)));
            }
            if ch == '&' {
                if allow_amp {
                    return Ok((nodes, SeqStop::Amp));
                }
                return Err(self.unsupported_construct(
                    "alignment point inside nested expression",
                    SourceSpan {
                        start: self.pos,
                        end: self.pos + 1,
                    },
                ));
            }
            if ch == '\\' && self.is_linebreak_here() {
                if allow_linebreak {
                    return Ok((nodes, SeqStop::Linebreak));
                }
                return Err(self.unsupported_construct(
                    "line break inside nested expression",
                    SourceSpan {
                        start: self.pos,
                        end: self.pos + 1,
                    },
                ));
            }
            if matches!(ch, ')' | ']' | '}') {
                return Err(self.unexpected_token(self.pos, ch.to_string()));
            }
            nodes.push(self.parse_item(depth)?);
        }
    }

    fn parse_item(&mut self, depth: u64) -> Result<IrNode, InputError> {
        let start = self.pos;
        let initial = self.parse_attached(depth)?;
        let mut left = initial.node;
        let mut grouped = initial.grouped;
        let mut saw_fraction = false;
        loop {
            let save = self.pos;
            self.skip_trivia()?;
            if self.peek() != Some('/') {
                self.pos = save;
                break;
            }
            let slash = self.pos;
            self.bump();
            self.skip_trivia()?;
            let Some(next) = self.peek() else {
                return Err(self.missing_operand(
                    "fraction",
                    SourceSpan {
                        start: slash,
                        end: self.pos,
                    },
                ));
            };
            if matches!(
                next,
                ')' | ']' | '}' | ',' | ';' | '&' | '/' | '^' | '_' | '\''
            ) || (next == '\\' && self.is_linebreak_here())
            {
                return Err(self.missing_operand(
                    "fraction",
                    SourceSpan {
                        start: slash,
                        end: self.pos,
                    },
                ));
            }
            let right = self.parse_attached(depth)?;
            let left_span = left.span.unwrap_or(SourceSpan { start, end: start });
            let right_span = right.node.span.unwrap_or(SourceSpan {
                start: self.pos,
                end: self.pos,
            });
            let left_node = if !saw_fraction && grouped {
                Self::unwrap_group(left)
            } else {
                left
            };
            let right_node = if right.grouped {
                Self::unwrap_group(right.node)
            } else {
                right.node
            };
            let numerator = self.ensure_row(left_node, left_span);
            let denominator = self.ensure_row(right_node, right_span);
            let end = self.pos;
            left = self.node(
                NodeKind::Fraction {
                    numerator: Box::new(numerator),
                    denominator: Box::new(denominator),
                    bar: true,
                    thickness: None,
                    left: None,
                    right: None,
                    forced_display: None,
                },
                SourceSpan { start, end },
            );
            grouped = false;
            saw_fraction = true;
        }
        Ok(left)
    }

    fn parse_attached(&mut self, depth: u64) -> Result<Attached, InputError> {
        let start = self.pos;
        let base = self.parse_primary(depth)?;
        let mut base_node = base.node;
        let mut superscript: Option<Box<IrNode>> = None;
        let mut subscript: Option<Box<IrNode>> = None;
        let mut attached = false;
        loop {
            let save = self.pos;
            self.skip_trivia()?;
            let Some(ch) = self.peek() else {
                self.pos = save;
                break;
            };
            match ch {
                '^' => {
                    let marker = self.pos;
                    self.bump();
                    if superscript.is_some() {
                        return Err(self
                            .error_span(
                                "typst_duplicate_attachment",
                                "duplicate superscript attachment",
                                marker,
                                self.pos,
                            )
                            .with_details(json!({ "attachment": "^" })));
                    }
                    superscript = Some(Box::new(self.parse_attachment_operand(depth + 1)?));
                    attached = true;
                }
                '_' => {
                    let marker = self.pos;
                    self.bump();
                    if subscript.is_some() {
                        return Err(self
                            .error_span(
                                "typst_duplicate_attachment",
                                "duplicate subscript attachment",
                                marker,
                                self.pos,
                            )
                            .with_details(json!({ "attachment": "_" })));
                    }
                    subscript = Some(Box::new(self.parse_attachment_operand(depth + 1)?));
                    attached = true;
                }
                '\'' => {
                    let marker = self.pos;
                    if superscript.is_some() {
                        return Err(self
                            .error_span(
                                "typst_duplicate_attachment",
                                "duplicate superscript attachment",
                                marker,
                                self.pos + 1,
                            )
                            .with_details(json!({ "attachment": "'" })));
                    }
                    let mut primes = Vec::new();
                    while self.peek() == Some('\'') {
                        let prime_start = self.pos;
                        self.bump();
                        let prime_end = self.pos;
                        primes.push(self.node(
                            NodeKind::Operator {
                                symbol: "′".to_string(),
                                variant: MathVariant::Normal,
                                role: MathRole::Ordinary,
                            },
                            SourceSpan {
                                start: prime_start,
                                end: prime_end,
                            },
                        ));
                    }
                    let end = self.pos;
                    let sup = self.collapse_row(primes, marker, end);
                    superscript = Some(Box::new(sup));
                    attached = true;
                }
                _ => {
                    self.pos = save;
                    break;
                }
            }
        }
        if attached {
            let limits = base_node.presentation.limits.take().unwrap_or_default();
            let end = self.pos;
            Ok(Attached {
                node: self.node(
                    NodeKind::Scripts {
                        base: Box::new(base_node),
                        superscript,
                        subscript,
                        limits,
                    },
                    SourceSpan { start, end },
                ),
                grouped: false,
            })
        } else {
            Ok(Attached {
                node: base_node,
                grouped: base.grouped,
            })
        }
    }

    fn parse_attachment_operand(&mut self, depth: u64) -> Result<IrNode, InputError> {
        if depth > self.limits.max_recursion_depth {
            return Err(InputError::limit(
                InputLimitKind::RecursionDepth,
                self.limits.max_recursion_depth,
            )
            .with_format(InputFormat::TypstMath));
        }
        let start = self.pos;
        self.skip_trivia()?;
        let Some(ch) = self.peek() else {
            return Err(self.missing_operand(
                "attachment",
                SourceSpan {
                    start,
                    end: self.pos,
                },
            ));
        };
        if matches!(
            ch,
            ')' | ']' | '}' | ',' | ';' | '&' | '/' | '^' | '_' | '\''
        ) || (ch == '\\' && self.is_linebreak_here())
            || self.pos >= self.limit
        {
            return Err(self.missing_operand(
                "attachment",
                SourceSpan {
                    start,
                    end: self.pos,
                },
            ));
        }
        let primary = self.parse_primary(depth)?;
        if primary.grouped {
            Ok(Self::unwrap_group(primary.node))
        } else {
            Ok(primary.node)
        }
    }

    fn parse_primary(&mut self, depth: u64) -> Result<Primary, InputError> {
        if depth > self.limits.max_recursion_depth {
            return Err(InputError::limit(
                InputLimitKind::RecursionDepth,
                self.limits.max_recursion_depth,
            )
            .with_format(InputFormat::TypstMath));
        }
        self.skip_trivia()?;
        let start = self.pos;
        let Some(ch) = self.peek() else {
            return Err(self.missing_operand(
                "expression",
                SourceSpan {
                    start,
                    end: self.pos,
                },
            ));
        };
        match ch {
            '(' => self.parse_group('(', ')', true, depth),
            '[' => self.parse_group('[', ']', false, depth),
            '{' => self.parse_group('{', '}', false, depth),
            ')' | ']' | '}' => Err(self.unexpected_token(start, ch.to_string())),
            '\'' => Err(self.missing_operand(
                "prime",
                SourceSpan {
                    start,
                    end: start + 1,
                },
            )),
            '^' | '_' => Err(self.missing_operand(
                "attachment",
                SourceSpan {
                    start,
                    end: start + 1,
                },
            )),
            '/' => Err(self.missing_operand(
                "fraction",
                SourceSpan {
                    start,
                    end: start + 1,
                },
            )),
            '&' => Err(self.unexpected_token(start, "&")),
            '$' => Err(self
                .error_span(
                    "typst_unexpected_dollar",
                    "unexpected '$' inside a Typst math expression",
                    start,
                    start + 1,
                )
                .with_details(json!({ "position": start }))),
            '#' => Err(self.unsupported_construct(
                "code expression",
                SourceSpan {
                    start,
                    end: start + 1,
                },
            )),
            '"' => {
                let (text, span) = self.parse_string_literal()?;
                Ok(Primary {
                    node: self.node(
                        NodeKind::Text {
                            text,
                            style: TextStyle::NORMAL,
                        },
                        span,
                    ),
                    grouped: false,
                })
            }
            '\\' => self.parse_escape().map(|node| Primary {
                node,
                grouped: false,
            }),
            '0'..='9' => self.parse_number(),
            _ if ch.is_ascii_alphabetic() => self.parse_name_or_call(depth),
            _ if ch.is_alphabetic() => self.parse_unicode_letter(),
            _ => self.parse_operator_token(),
        }
    }

    fn parse_group(
        &mut self,
        open: char,
        close: char,
        grouped: bool,
        depth: u64,
    ) -> Result<Primary, InputError> {
        let start = self.pos;
        self.bump();
        let (children, stop) = self.parse_sequence_until(&[close], false, false, depth + 1)?;
        match stop {
            SeqStop::Char(found) if found == close => {
                self.bump();
                let end = self.pos;
                let body_start = start + open.len_utf8();
                let body_end = end - close.len_utf8();
                let body = self.collapse_row(children, body_start, body_end);
                Ok(Primary {
                    node: self.node(
                        NodeKind::Fenced {
                            left: DelimiterSpec::auto(Some(open)),
                            body: Box::new(body),
                            right: DelimiterSpec::auto(Some(close)),
                            middle: Vec::new(),
                        },
                        SourceSpan { start, end },
                    ),
                    grouped,
                })
            }
            SeqStop::End => Err(self
                .error_span(
                    "typst_unclosed",
                    format!("unclosed {open:?}"),
                    start,
                    self.limit,
                )
                .with_details(json!({ "delimiter": open.to_string() }))),
            SeqStop::Amp | SeqStop::Linebreak | SeqStop::Char(_) => {
                Err(self.unexpected_token(self.pos, close.to_string()))
            }
        }
    }

    fn parse_number(&mut self) -> Result<Primary, InputError> {
        let start = self.pos;
        let mut text = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                text.push(ch);
                self.bump();
            } else {
                break;
            }
        }
        if self.peek() == Some('.') {
            let dot = self.pos;
            self.bump();
            if self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                text.push('.');
                while let Some(ch) = self.peek() {
                    if ch.is_ascii_digit() {
                        text.push(ch);
                        self.bump();
                    } else {
                        break;
                    }
                }
            } else {
                self.pos = dot;
            }
        }
        let end = self.pos;
        Ok(Primary {
            node: self.node(
                NodeKind::Number {
                    text,
                    variant: MathVariant::Normal,
                    role: MathRole::Ordinary,
                },
                SourceSpan { start, end },
            ),
            grouped: false,
        })
    }

    fn parse_unicode_letter(&mut self) -> Result<Primary, InputError> {
        let start = self.pos;
        let Some(first) = self.bump() else {
            return Err(self.missing_operand("expression", SourceSpan { start, end: start }));
        };
        let mut text = String::new();
        text.push(first);
        while let Some(ch) = self.peek() {
            if ch.is_alphabetic() {
                text.push(ch);
                self.bump();
            } else {
                break;
            }
        }
        let end = self.pos;
        if text.chars().count() == 1 {
            Ok(Primary {
                node: self.node(
                    NodeKind::Identifier {
                        text,
                        variant: MathVariant::Italic,
                        role: MathRole::Ordinary,
                    },
                    SourceSpan { start, end },
                ),
                grouped: false,
            })
        } else {
            Err(self
                .error_span(
                    "typst_unknown_name",
                    format!("unknown name {text:?}"),
                    start,
                    end,
                )
                .with_details(json!({ "name": text })))
        }
    }

    fn scan_qualified_name(&mut self) -> String {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if !ch.is_ascii_alphabetic() {
                break;
            }
            self.bump();
            while let Some(next) = self.peek() {
                if next.is_ascii_alphanumeric() {
                    self.bump();
                } else {
                    break;
                }
            }
            if self.peek() == Some('.') {
                let dot = self.pos;
                self.bump();
                if self.peek().is_some_and(|next| next.is_ascii_alphabetic()) {
                    continue;
                }
                self.pos = dot;
            }
            break;
        }
        self.source[start..self.pos].to_string()
    }

    fn parse_name_or_call(&mut self, depth: u64) -> Result<Primary, InputError> {
        let start = self.pos;
        let name = self.scan_qualified_name();
        let name_end = self.pos;
        self.skip_trivia()?;
        let has_call = self.peek() == Some('(');
        if has_call && is_supported_function_name(&name) {
            let open_pos = self.pos;
            self.bump();
            let node = self.parse_call(&name, start, open_pos, depth)?;
            return Ok(Primary {
                node,
                grouped: false,
            });
        }
        if is_supported_function_name(&name) && name != "dot" {
            return Err(self
                .missing_operand(
                    &name,
                    SourceSpan {
                        start,
                        end: self.pos,
                    },
                )
                .with_details(json!({ "construct": name })));
        }
        if let Some(spec) = resolve_name(&name) {
            let node = self.spec_node(
                spec,
                SourceSpan {
                    start,
                    end: name_end,
                },
            );
            return Ok(Primary {
                node,
                grouped: false,
            });
        }
        if name.chars().count() == 1 && !name.contains('.') {
            let node = self.node(
                NodeKind::Identifier {
                    text: name,
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
                SourceSpan {
                    start,
                    end: name_end,
                },
            );
            return Ok(Primary {
                node,
                grouped: false,
            });
        }
        Err(self
            .error_span(
                "typst_unknown_name",
                format!("unknown name {name:?}"),
                start,
                name_end,
            )
            .with_details(json!({ "name": name })))
    }

    fn spec_node(&mut self, spec: SymbolSpec, span: SourceSpan) -> IrNode {
        match spec {
            SymbolSpec::Identifier(ch) => self.node(
                NodeKind::Identifier {
                    text: ch.to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
                span,
            ),
            SymbolSpec::Operator(ch, role) => self.node(
                NodeKind::Operator {
                    symbol: ch.to_string(),
                    variant: MathVariant::Normal,
                    role,
                },
                span,
            ),
            SymbolSpec::OperatorName(name, limits_default) => self.node(
                NodeKind::OperatorName {
                    name: name.to_string(),
                    limits_default,
                    role: MathRole::Operator,
                },
                span,
            ),
            SymbolSpec::LargeOperator(symbol, limits_default) => self.node(
                NodeKind::LargeOperator {
                    symbol,
                    limits_default,
                },
                span,
            ),
            SymbolSpec::Space(em) => self.node(NodeKind::Space { em }, span),
        }
    }

    fn parse_escape(&mut self) -> Result<IrNode, InputError> {
        let start = self.pos;
        self.bump();
        let Some(ch) = self.peek() else {
            return Err(self
                .error_span(
                    "typst_syntax",
                    "incomplete escape sequence",
                    start,
                    self.pos,
                )
                .with_details(json!({ "construct": "escape" })));
        };
        if !ch.is_ascii_punctuation() {
            let end = self.pos + ch.len_utf8();
            return Err(self
                .error_span(
                    "typst_syntax",
                    format!("unknown escape sequence \\{ch}"),
                    start,
                    end,
                )
                .with_details(json!({ "construct": "escape" })));
        }
        self.bump();
        let end = self.pos;
        let role = delimiter_role(ch).unwrap_or(if matches!(ch, ',' | ';' | ':') {
            MathRole::Punctuation
        } else {
            MathRole::Ordinary
        });
        Ok(self.node(
            NodeKind::Operator {
                symbol: ch.to_string(),
                variant: MathVariant::Normal,
                role,
            },
            SourceSpan { start, end },
        ))
    }

    fn parse_operator_token(&mut self) -> Result<Primary, InputError> {
        let start = self.pos;
        let tail = self.tail();
        for (pattern, symbol, role) in SHORTHANDS {
            if tail.starts_with(pattern) {
                self.pos += pattern.len();
                let end = self.pos;
                return Ok(Primary {
                    node: self.node(
                        NodeKind::Operator {
                            symbol: symbol.to_string(),
                            variant: MathVariant::Normal,
                            role: *role,
                        },
                        SourceSpan { start, end },
                    ),
                    grouped: false,
                });
            }
        }
        let Some(ch) = self.bump() else {
            return Err(self.missing_operand("operator", SourceSpan { start, end: start }));
        };
        let end = self.pos;
        let (symbol, role) = match ch {
            '+' => ('+', MathRole::Binary),
            '-' => ('−', MathRole::Binary),
            '=' => ('=', MathRole::Relation),
            '<' => ('<', MathRole::Relation),
            '>' => ('>', MathRole::Relation),
            '*' => ('∗', MathRole::Binary),
            ',' | ';' | ':' | '!' | '.' => (ch, MathRole::Punctuation),
            '|' => ('|', MathRole::Fence),
            _ => {
                if let Some(spec) = resolve_unicode_symbol(ch) {
                    return Ok(Primary {
                        node: self.spec_node(spec, SourceSpan { start, end }),
                        grouped: false,
                    });
                }
                return Err(self
                    .error_span(
                        "typst_unknown_symbol",
                        format!("unknown symbol {ch:?}"),
                        start,
                        end,
                    )
                    .with_details(json!({ "symbol": ch.to_string() })));
            }
        };
        Ok(Primary {
            node: self.node(
                NodeKind::Operator {
                    symbol: symbol.to_string(),
                    variant: MathVariant::Normal,
                    role,
                },
                SourceSpan { start, end },
            ),
            grouped: false,
        })
    }

    fn parse_string_literal(&mut self) -> Result<(String, SourceSpan), InputError> {
        let start = self.pos;
        if self.peek() != Some('"') {
            return Err(self
                .error_span("typst_syntax", "expected string literal", start, start)
                .with_details(json!({ "construct": "string" })));
        }
        self.bump();
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err(self
                    .error_span(
                        "typst_unclosed",
                        "unclosed string literal",
                        start,
                        self.limit,
                    )
                    .with_details(json!({ "kind": "string" })));
            };
            match ch {
                '"' => {
                    self.bump();
                    let end = self.pos;
                    return Ok((text, SourceSpan { start, end }));
                }
                '\\' => {
                    let escape_start = self.pos;
                    self.bump();
                    let Some(escaped) = self.peek() else {
                        return Err(self
                            .error_span(
                                "typst_unclosed",
                                "unclosed string literal",
                                start,
                                self.limit,
                            )
                            .with_details(json!({ "kind": "string" })));
                    };
                    match escaped {
                        '\\' => {
                            text.push('\\');
                            self.bump();
                        }
                        '"' => {
                            text.push('"');
                            self.bump();
                        }
                        'n' => {
                            text.push('\n');
                            self.bump();
                        }
                        'r' => {
                            text.push('\r');
                            self.bump();
                        }
                        't' => {
                            text.push('\t');
                            self.bump();
                        }
                        'u' => {
                            self.bump();
                            if self.peek() != Some('{') {
                                return Err(self
                                    .error_span(
                                        "typst_syntax",
                                        "expected '{' after \\u",
                                        escape_start,
                                        self.pos,
                                    )
                                    .with_details(json!({ "construct": "unicode escape" })));
                            }
                            self.bump();
                            let digits_start = self.pos;
                            while let Some(hex) = self.peek() {
                                if hex.is_ascii_hexdigit() {
                                    self.bump();
                                } else {
                                    break;
                                }
                            }
                            let digits_end = self.pos;
                            if digits_end == digits_start || self.peek() != Some('}') {
                                return Err(self
                                    .error_span(
                                        "typst_syntax",
                                        "invalid unicode escape",
                                        escape_start,
                                        self.pos,
                                    )
                                    .with_details(json!({ "construct": "unicode escape" })));
                            }
                            let digits = &self.source[digits_start..digits_end];
                            let value = u32::from_str_radix(digits, 16).map_err(|_| {
                                self.error_span(
                                    "typst_syntax",
                                    "invalid unicode escape",
                                    escape_start,
                                    self.pos,
                                )
                                .with_details(json!({ "construct": "unicode escape" }))
                            })?;
                            let Some(decoded) = char::from_u32(value) else {
                                return Err(self
                                    .error_span(
                                        "typst_syntax",
                                        "invalid unicode scalar value",
                                        escape_start,
                                        self.pos,
                                    )
                                    .with_details(json!({ "construct": "unicode escape" })));
                            };
                            self.bump();
                            text.push(decoded);
                        }
                        other => {
                            let end = self.pos + other.len_utf8();
                            return Err(self
                                .error_span(
                                    "typst_syntax",
                                    format!("unknown string escape \\{other}"),
                                    escape_start,
                                    end,
                                )
                                .with_details(json!({ "construct": "escape" })));
                        }
                    }
                }
                _ => {
                    text.push(ch);
                    self.bump();
                }
            }
        }
    }

    fn try_named_arg_head(&mut self) -> Result<Option<(String, usize, usize)>, InputError> {
        let start = self.pos;
        let Some(first) = self.peek() else {
            return Ok(None);
        };
        if !first.is_ascii_alphabetic() {
            return Ok(None);
        }
        let mut scan = self.pos;
        while let Some(ch) = self
            .source
            .get(scan..self.limit)
            .and_then(|s| s.chars().next())
        {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
                scan += ch.len_utf8();
            } else {
                break;
            }
        }
        let name = self.source[start..scan].to_string();
        let mut colon = scan;
        while let Some(ch) = self
            .source
            .get(colon..self.limit)
            .and_then(|s| s.chars().next())
        {
            if ch.is_whitespace() {
                colon += ch.len_utf8();
            } else {
                break;
            }
        }
        if self
            .source
            .get(colon..self.limit)
            .is_some_and(|s| s.starts_with(':'))
        {
            self.pos = colon + 1;
            Ok(Some((name, start, self.pos)))
        } else {
            Ok(None)
        }
    }

    fn parse_option_value(
        &mut self,
        function: &str,
        option: &str,
        value_start: usize,
    ) -> Result<ArgValue, InputError> {
        self.skip_trivia()?;
        match self.peek() {
            Some('"') => {
                let (text, _) = self.parse_string_literal()?;
                Ok(ArgValue::String(text))
            }
            Some('#') => self.parse_hash_value(Some((function, option))),
            _ => Err(self.invalid_option(function, option, value_start, self.pos, Value::Null)),
        }
    }

    fn parse_hash_value(
        &mut self,
        option_context: Option<(&str, &str)>,
    ) -> Result<ArgValue, InputError> {
        let start = self.pos;
        self.bump();
        self.skip_trivia()?;
        if self.peek() == Some('(') {
            self.bump();
            self.skip_trivia()?;
            let (left, _) = self.parse_string_literal()?;
            self.skip_trivia()?;
            if self.peek() != Some(',') {
                return Err(self
                    .error_span(
                        "typst_syntax",
                        "expected ',' in delimiter pair",
                        self.pos,
                        self.pos,
                    )
                    .with_details(json!({ "construct": "delimiter pair" })));
            }
            self.bump();
            self.skip_trivia()?;
            let (right, _) = self.parse_string_literal()?;
            self.skip_trivia()?;
            if self.peek() != Some(')') {
                return Err(self
                    .error_span(
                        "typst_unclosed",
                        "expected ')' in delimiter pair",
                        start,
                        self.limit,
                    )
                    .with_details(json!({ "delimiter": ")" })));
            }
            self.bump();
            return Ok(ArgValue::StringPair(left, right));
        }
        let literal_start = self.pos;
        if !self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            return Err(self.hash_value_error(option_context, start, self.pos, Value::Null));
        }
        while self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            self.bump();
        }
        let word = self.source[literal_start..self.pos].to_string();
        match word.as_str() {
            "true" => Ok(ArgValue::Bool(true)),
            "false" => Ok(ArgValue::Bool(false)),
            "none" => Ok(ArgValue::None),
            "left" => Ok(ArgValue::Alignment(Alignment::Left)),
            "center" => Ok(ArgValue::Alignment(Alignment::Center)),
            "right" => Ok(ArgValue::Alignment(Alignment::Right)),
            _ => Err(self.hash_value_error(
                option_context,
                start,
                self.pos,
                json!(format!("#{word}")),
            )),
        }
    }

    fn hash_value_error(
        &self,
        option_context: Option<(&str, &str)>,
        start: usize,
        end: usize,
        value: Value,
    ) -> InputError {
        if let Some((function, option)) = option_context {
            self.invalid_option(function, option, start, end, value)
        } else {
            self.unsupported_construct("code expression", SourceSpan { start, end })
        }
    }

    fn parse_call(
        &mut self,
        name: &str,
        start: usize,
        open_pos: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        match name {
            "mat" | "vec" | "cases" => self.parse_grid_call(name, start, open_pos, depth),
            _ => {
                let allowed: &[&str] = match name {
                    "frac" => &["style"],
                    "op" => &["limits"],
                    _ => &[],
                };
                let args = self.parse_call_args(name, open_pos, allowed, depth)?;
                let call_span = SourceSpan {
                    start,
                    end: self.pos,
                };
                self.build_call(name, args, call_span)
            }
        }
    }

    fn parse_call_args(
        &mut self,
        function: &str,
        open_pos: usize,
        allowed_options: &[&str],
        depth: u64,
    ) -> Result<Vec<Argument>, InputError> {
        let mut args = Vec::new();
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                return Err(self.unclosed_call(open_pos));
            }
            if self.peek() == Some(')') {
                self.bump();
                break;
            }
            if let Some((name, name_start, after_colon)) = self.try_named_arg_head()? {
                if !allowed_options.contains(&name.as_str()) {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        Value::Null,
                    ));
                }
                self.skip_trivia()?;
                let value_start = self.pos;
                let value = self.parse_option_value(function, &name, value_start)?;
                let span = SourceSpan {
                    start: name_start,
                    end: self.pos,
                };
                args.push(Argument {
                    name: Some(name),
                    value,
                    span,
                });
            } else {
                let start = self.pos;
                let value = match self.peek() {
                    Some('"') => {
                        let (text, _) = self.parse_string_literal()?;
                        ArgValue::String(text)
                    }
                    Some('#') => self.parse_hash_value(None)?,
                    _ => {
                        let (children, _) =
                            self.parse_sequence_until(&[',', ')'], false, false, depth + 1)?;
                        let end = self.pos;
                        let node = self.collapse_row(children, start, end);
                        ArgValue::Expr(node)
                    }
                };
                let span = SourceSpan {
                    start,
                    end: self.pos,
                };
                args.push(Argument {
                    name: None,
                    value,
                    span,
                });
            }
            self.skip_trivia()?;
            if self.pos >= self.limit {
                return Err(self.unclosed_call(open_pos));
            }
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(')') => {
                    self.bump();
                    break;
                }
                Some(ch) => return Err(self.unexpected_token(self.pos, ch.to_string())),
                None => return Err(self.unclosed_call(open_pos)),
            }
        }
        Ok(args)
    }

    fn parse_grid_call(
        &mut self,
        function: &str,
        start: usize,
        open_pos: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let mut rows: Vec<Vec<IrNode>> = Vec::new();
        let mut row: Vec<IrNode> = Vec::new();
        let mut delimiter_left = Some('(');
        let mut delimiter_right = Some(')');
        if function == "cases" {
            delimiter_left = Some('{');
            delimiter_right = None;
        }
        let mut align = Alignment::Center;
        let mut align_explicit = false;
        let mut delimiter_seen = false;
        let mut align_seen = false;
        let mut positional_seen = false;
        let mut after_alignment = false;
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                return Err(self.unclosed_call(open_pos));
            }
            if self.peek() == Some(')') {
                self.bump();
                if function != "vec" && !row.is_empty() {
                    rows.push(row);
                }
                break;
            }
            if let Some((name, name_start, after_colon)) = self.try_named_arg_head()? {
                let allowed =
                    matches!(function, "mat" | "vec") && matches!(name.as_str(), "delim" | "align");
                if !allowed {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        Value::Null,
                    ));
                }
                if (name == "delim" && delimiter_seen) || (name == "align" && align_seen) {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        json!("duplicate"),
                    ));
                }
                self.skip_trivia()?;
                let value_start = self.pos;
                let value = self.parse_option_value(function, &name, value_start)?;
                let value_end = self.pos;
                match (name.as_str(), value) {
                    ("delim", ArgValue::None) => {
                        delimiter_left = None;
                        delimiter_right = None;
                        delimiter_seen = true;
                    }
                    ("delim", ArgValue::String(text)) => {
                        let chars: Vec<char> = text.chars().collect();
                        if chars.len() != 1 {
                            return Err(self.invalid_option(
                                function,
                                "delim",
                                name_start,
                                value_end,
                                json!(text),
                            ));
                        }
                        let left = chars[0];
                        let Some(right) = infer_right_delimiter(left) else {
                            return Err(self.invalid_option(
                                function,
                                "delim",
                                name_start,
                                value_end,
                                json!(text),
                            ));
                        };
                        delimiter_left = Some(left);
                        delimiter_right = Some(right);
                        delimiter_seen = true;
                    }
                    ("delim", ArgValue::StringPair(left, right)) => {
                        let Some(left) = parse_delimiter_part(&left) else {
                            return Err(self.invalid_option(
                                function,
                                "delim",
                                name_start,
                                value_end,
                                json!([left, right]),
                            ));
                        };
                        let Some(right) = parse_delimiter_part(&right) else {
                            return Err(self.invalid_option(
                                function,
                                "delim",
                                name_start,
                                value_end,
                                json!([left, right]),
                            ));
                        };
                        delimiter_left = left;
                        delimiter_right = right;
                        delimiter_seen = true;
                    }
                    ("align", ArgValue::Alignment(value)) => {
                        align = value;
                        align_explicit = true;
                        align_seen = true;
                    }
                    (_, other) => {
                        return Err(self.invalid_option(
                            function,
                            &name,
                            name_start,
                            value_end,
                            arg_value_label(&other),
                        ));
                    }
                }
                self.skip_trivia()?;
                match self.peek() {
                    Some(',') => {
                        self.bump();
                    }
                    Some(')') => {
                        self.bump();
                        if function != "vec" && !row.is_empty() {
                            rows.push(row);
                        }
                        break;
                    }
                    Some(ch) => return Err(self.unexpected_token(self.pos, ch.to_string())),
                    None => return Err(self.unclosed_call(open_pos)),
                }
                continue;
            }
            if self.peek() == Some('#') {
                return Err(self.unsupported_construct(
                    "code expression in grid arguments",
                    SourceSpan {
                        start: self.pos,
                        end: self.pos + 1,
                    },
                ));
            }
            let stops: &[char] = if function == "mat" {
                &[',', ';', ')']
            } else {
                &[',', ')']
            };
            let cell_start = self.pos;
            let (children, stop) =
                self.parse_sequence_until(stops, function == "cases", false, depth + 1)?;
            let cell_end = self.pos;
            if function == "cases" && after_alignment && children.is_empty() {
                return Err(self.missing_operand(
                    "cases cell",
                    SourceSpan {
                        start: cell_start,
                        end: cell_end,
                    },
                ));
            }
            after_alignment = false;
            positional_seen = true;
            let cell = self.collapse_row(children, cell_start, cell_end);
            if function == "vec" {
                rows.push(vec![cell]);
            } else {
                row.push(cell);
            }
            match stop {
                SeqStop::Char(',') => {
                    self.bump();
                    if function == "cases" {
                        rows.push(std::mem::take(&mut row));
                    }
                }
                SeqStop::Char(';') if function == "mat" => {
                    self.bump();
                    rows.push(std::mem::take(&mut row));
                }
                SeqStop::Char(')') => {
                    self.bump();
                    if function != "vec" && !row.is_empty() {
                        rows.push(row);
                    }
                    break;
                }
                SeqStop::Amp if function == "cases" => {
                    self.bump();
                    after_alignment = true;
                }
                SeqStop::End => return Err(self.unclosed_call(open_pos)),
                SeqStop::Amp | SeqStop::Char(_) | SeqStop::Linebreak => {
                    return Err(self.unexpected_token(
                        self.pos,
                        self.tail().chars().next().unwrap_or('?').to_string(),
                    ));
                }
            }
        }
        if !positional_seen || rows.is_empty() || rows.iter().all(Vec::is_empty) {
            return Err(self.missing_operand(
                function,
                SourceSpan {
                    start,
                    end: self.pos,
                },
            ));
        }
        let row_count = rows.len() as u64;
        if row_count > self.limits.max_grid_rows {
            return Err(InputError::limit_actual(
                InputLimitKind::GridRows,
                self.limits.max_grid_rows,
                row_count,
            )
            .with_format(InputFormat::TypstMath));
        }
        let max_columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let column_count = max_columns as u64;
        if column_count > self.limits.max_grid_columns {
            return Err(InputError::limit_actual(
                InputLimitKind::GridColumns,
                self.limits.max_grid_columns,
                column_count,
            )
            .with_format(InputFormat::TypstMath));
        }
        for row_cells in &mut rows {
            while row_cells.len() < max_columns {
                let empty = self.row(Vec::new(), self.pos, self.pos);
                row_cells.push(empty);
            }
        }
        let kind = if function == "cases" {
            GridKind::Cases { display: false }
        } else {
            GridKind::Matrix {
                left: delimiter_left,
                right: delimiter_right,
            }
        };
        let columns = if function != "cases" && align_explicit && align != Alignment::Center {
            vec![align; max_columns]
        } else {
            Vec::new()
        };
        let end = self.pos;
        Ok(self.node(
            NodeKind::Grid {
                kind,
                columns,
                rows,
            },
            SourceSpan { start, end },
        ))
    }

    fn build_call(
        &mut self,
        function: &str,
        args: Vec<Argument>,
        call_span: SourceSpan,
    ) -> Result<IrNode, InputError> {
        let mut positional: Vec<(ArgValue, SourceSpan)> = Vec::new();
        let mut named: Vec<(String, ArgValue, SourceSpan)> = Vec::new();
        for arg in args {
            if let Some(name) = arg.name {
                named.push((name, arg.value, arg.span));
            } else {
                positional.push((arg.value, arg.span));
            }
        }
        if named.len() > 1 {
            let (_, _, span) = named
                .get(1)
                .map(|(_, _, span)| ("", "", *span))
                .unwrap_or(("", "", call_span));
            return Err(self.invalid_option(
                function,
                "duplicate",
                span.start,
                span.end,
                json!("duplicate"),
            ));
        }
        match function {
            "sqrt" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let radicand = self.take_expr(value, span, function)?;
                Ok(self.node(
                    NodeKind::Radical {
                        radicand: Box::new(radicand),
                        degree: None,
                    },
                    call_span,
                ))
            }
            "root" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (degree_value, degree_span) = self.next_arg(&mut iter, function, call_span)?;
                let (radicand_value, radicand_span) =
                    self.next_arg(&mut iter, function, call_span)?;
                let degree = self.take_expr(degree_value, degree_span, function)?;
                let radicand = self.take_expr(radicand_value, radicand_span, function)?;
                Ok(self.node(
                    NodeKind::Radical {
                        radicand: Box::new(radicand),
                        degree: Some(Box::new(degree)),
                    },
                    call_span,
                ))
            }
            "frac" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                if let Some((_, value, span)) = named.first() {
                    match value {
                        ArgValue::String(style) if style == "vertical" => {}
                        other => {
                            return Err(self.invalid_option(
                                function,
                                "style",
                                span.start,
                                span.end,
                                arg_value_label(other),
                            ));
                        }
                    }
                }
                let mut iter = positional.into_iter();
                let (numerator_value, numerator_span) =
                    self.next_arg(&mut iter, function, call_span)?;
                let (denominator_value, denominator_span) =
                    self.next_arg(&mut iter, function, call_span)?;
                let numerator = self.take_expr(numerator_value, numerator_span, function)?;
                let denominator = self.take_expr(denominator_value, denominator_span, function)?;
                Ok(self.node(
                    NodeKind::Fraction {
                        numerator: Box::new(numerator),
                        denominator: Box::new(denominator),
                        bar: true,
                        thickness: None,
                        left: None,
                        right: None,
                        forced_display: None,
                    },
                    call_span,
                ))
            }
            "binom" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (upper_value, upper_span) = self.next_arg(&mut iter, function, call_span)?;
                let (lower_value, lower_span) = self.next_arg(&mut iter, function, call_span)?;
                let numerator = self.take_expr(upper_value, upper_span, function)?;
                let denominator = self.take_expr(lower_value, lower_span, function)?;
                Ok(self.node(
                    NodeKind::Fraction {
                        numerator: Box::new(numerator),
                        denominator: Box::new(denominator),
                        bar: false,
                        thickness: None,
                        left: Some('('),
                        right: Some(')'),
                        forced_display: None,
                    },
                    call_span,
                ))
            }
            "lr" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let arg = self.take_expr(value, span, function)?;
                self.build_lr(arg, call_span)
            }
            "abs" | "norm" | "floor" | "ceil" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(value, span, function)?;
                let (left, right) = match function {
                    "abs" => ('|', '|'),
                    "norm" => ('‖', '‖'),
                    "floor" => ('⌊', '⌋'),
                    _ => ('⌈', '⌉'),
                };
                Ok(self.node(
                    NodeKind::Fenced {
                        left: DelimiterSpec::auto(Some(left)),
                        body: Box::new(body),
                        right: DelimiterSpec::auto(Some(right)),
                        middle: Vec::new(),
                    },
                    call_span,
                ))
            }
            "hat" | "tilde" | "grave" | "acute" | "macron" | "breve" | "caron" | "diaer"
            | "dot" | "dot.double" | "arrow" | "underline" | "overline" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let base = self.take_expr(value, span, function)?;
                let accent = match function {
                    "hat" => AccentSpec::Above('\u{0302}'),
                    "tilde" => AccentSpec::Above('\u{0303}'),
                    "grave" => AccentSpec::Above('\u{0300}'),
                    "acute" => AccentSpec::Above('\u{0301}'),
                    "macron" => AccentSpec::Above('\u{0304}'),
                    "breve" => AccentSpec::Above('\u{0306}'),
                    "caron" => AccentSpec::Above('\u{030C}'),
                    "diaer" => AccentSpec::Above('\u{0308}'),
                    "dot" => AccentSpec::Dots { count: 1 },
                    "dot.double" => AccentSpec::Dots { count: 2 },
                    "arrow" => AccentSpec::ArrowAbove,
                    "underline" => AccentSpec::Underline,
                    _ => AccentSpec::Overline,
                };
                Ok(self.node(
                    NodeKind::Accent {
                        base: Box::new(base),
                        accent,
                    },
                    call_span,
                ))
            }
            "underbrace" | "overbrace" => {
                self.require_args(function, &positional, 1, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (body_value, body_span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(body_value, body_span, function)?;
                let annotation = match iter.next() {
                    None => None,
                    Some((ArgValue::None, _)) => None,
                    Some((value, span)) => Some(Box::new(self.take_expr(value, span, function)?)),
                };
                Ok(self.node(
                    NodeKind::Brace {
                        body: Box::new(body),
                        annotation,
                        over: function == "overbrace",
                    },
                    call_span,
                ))
            }
            "cancel" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(value, span, function)?;
                Ok(self.node(
                    NodeKind::Strike {
                        body: Box::new(body),
                        kind: mathwright_ir::StrikeKind::Single,
                    },
                    call_span,
                ))
            }
            "class" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (role_value, role_span) = self.next_arg(&mut iter, function, call_span)?;
                let role = match role_value {
                    ArgValue::String(text) => text,
                    other => {
                        return Err(self.invalid_option(
                            function,
                            "role",
                            role_span.start,
                            role_span.end,
                            arg_value_label(&other),
                        ));
                    }
                };
                let mapped = match role.as_str() {
                    "normal" => MathRole::Ordinary,
                    "punctuation" => MathRole::Punctuation,
                    "opening" => MathRole::Opening,
                    "closing" => MathRole::Closing,
                    "fence" => MathRole::Fence,
                    "relation" => MathRole::Relation,
                    "binary" => MathRole::Binary,
                    _ => {
                        return Err(self.unsupported_construct(
                            "class role",
                            SourceSpan {
                                start: call_span.start,
                                end: role_span.end,
                            },
                        ));
                    }
                };
                let (body_value, body_span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(body_value, body_span, function)?;
                Ok(self.node(
                    NodeKind::RoleOverride {
                        role: mapped,
                        body: Box::new(body),
                    },
                    call_span,
                ))
            }
            "op" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut limits_default = false;
                if let Some((_, value, span)) = named.first() {
                    match value {
                        ArgValue::Bool(value) => limits_default = *value,
                        other => {
                            return Err(self.invalid_option(
                                function,
                                "limits",
                                span.start,
                                span.end,
                                arg_value_label(other),
                            ));
                        }
                    }
                }
                let mut iter = positional.into_iter();
                let (name_value, name_span) = self.next_arg(&mut iter, function, call_span)?;
                let name = match name_value {
                    ArgValue::String(text) => text,
                    _ => {
                        return Err(
                            self.unsupported_construct("op with non-string content", name_span)
                        );
                    }
                };
                Ok(self.node(
                    NodeKind::OperatorName {
                        name,
                        limits_default,
                        role: MathRole::Operator,
                    },
                    call_span,
                ))
            }
            "limits" | "scripts" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let mut node = self.take_expr(value, span, function)?;
                if node.presentation.limits.is_some() {
                    return Err(self.invalid_option(
                        function,
                        "limits",
                        call_span.start,
                        call_span.end,
                        json!("conflicting limits override"),
                    ));
                }
                node.presentation.limits = Some(if function == "limits" {
                    LimitsPlacement::Forced
                } else {
                    LimitsPlacement::Suppressed
                });
                node.span = Some(call_span);
                Ok(node)
            }
            "display" | "inline" | "script" | "sscript" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(value, span, function)?;
                let (display, script_level) = match function {
                    "display" => (true, 0),
                    "inline" => (false, 0),
                    "script" => (false, 1),
                    _ => (false, 2),
                };
                Ok(self.node(
                    NodeKind::SizeMode {
                        body: Box::new(body),
                        display,
                        script_level,
                    },
                    call_span,
                ))
            }
            "upright" | "italic" | "bold" | "serif" | "sans" | "frak" | "mono" | "bb" | "cal" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(value, span, function)?;
                let variant = match function {
                    "upright" | "serif" => MathVariant::Normal,
                    "italic" => MathVariant::Italic,
                    "bold" => MathVariant::Bold,
                    "sans" => MathVariant::SansSerif,
                    "frak" => MathVariant::Fraktur,
                    "mono" => MathVariant::Monospace,
                    "bb" => MathVariant::DoubleStruck,
                    _ => MathVariant::Script,
                };
                Ok(self.node(
                    NodeKind::Style {
                        body: Box::new(body),
                        variant,
                    },
                    call_span,
                ))
            }
            _ => Err(self.unknown_function(function, call_span)),
        }
    }

    fn build_lr(&mut self, node: IrNode, call_span: SourceSpan) -> Result<IrNode, InputError> {
        let span = node.span.unwrap_or(call_span);
        match node.kind {
            NodeKind::Fenced {
                left, body, right, ..
            } if left.glyph.is_some()
                && right.glyph.is_some()
                && matches!(left.size, DelimiterSize::Auto)
                && matches!(right.size, DelimiterSize::Auto) =>
            {
                Ok(self.node(
                    NodeKind::Fenced {
                        left,
                        body,
                        right,
                        middle: Vec::new(),
                    },
                    call_span,
                ))
            }
            NodeKind::Row { mut children } => {
                let bars = children.len() >= 2
                    && matches!(
                        children.first().map(|item| &item.kind),
                        Some(NodeKind::Operator {
                            symbol,
                            role: MathRole::Fence,
                            ..
                        }) if symbol == "|"
                    )
                    && matches!(
                        children.last().map(|item| &item.kind),
                        Some(NodeKind::Operator {
                            symbol,
                            role: MathRole::Fence,
                            ..
                        }) if symbol == "|"
                    );
                if !bars {
                    return Err(
                        self.unsupported_construct("lr without matched delimiter pair", span)
                    );
                }
                let _ = children.remove(0);
                let Some(_) = children.pop() else {
                    return Err(
                        self.unsupported_construct("lr without matched delimiter pair", span)
                    );
                };
                let body_start = children
                    .first()
                    .and_then(|item| item.span.map(|span| span.start))
                    .unwrap_or(span.start);
                let body_end = children
                    .last()
                    .and_then(|item| item.span.map(|span| span.end))
                    .unwrap_or(span.end);
                let body = self.collapse_row(children, body_start, body_end);
                Ok(self.node(
                    NodeKind::Fenced {
                        left: DelimiterSpec::auto(Some('|')),
                        body: Box::new(body),
                        right: DelimiterSpec::auto(Some('|')),
                        middle: Vec::new(),
                    },
                    call_span,
                ))
            }
            _ => Err(self.unsupported_construct("lr without matched delimiter pair", span)),
        }
    }

    fn require_args(
        &self,
        function: &str,
        args: &[(ArgValue, SourceSpan)],
        min: usize,
        max: usize,
        call_span: SourceSpan,
    ) -> Result<(), InputError> {
        if args.len() < min {
            return Err(self.missing_operand(function, call_span));
        }
        if args.len() > max {
            return Err(self
                .error_span(
                    "typst_syntax",
                    format!("too many arguments for '{function}'"),
                    call_span.start,
                    call_span.end,
                )
                .with_details(json!({ "construct": function })));
        }
        Ok(())
    }

    fn next_arg(
        &self,
        iter: &mut std::vec::IntoIter<(ArgValue, SourceSpan)>,
        function: &str,
        call_span: SourceSpan,
    ) -> Result<(ArgValue, SourceSpan), InputError> {
        match iter.next() {
            Some(found) => Ok(found),
            None => Err(self.missing_operand(function, call_span)),
        }
    }

    fn take_expr(
        &mut self,
        value: ArgValue,
        span: SourceSpan,
        function: &str,
    ) -> Result<IrNode, InputError> {
        match value {
            ArgValue::Expr(node) => Ok(node),
            ArgValue::String(text) => Ok(self.node(
                NodeKind::Text {
                    text,
                    style: TextStyle::NORMAL,
                },
                span,
            )),
            ArgValue::None => Err(self.unsupported_construct("bare #none", span)),
            ArgValue::Bool(_) | ArgValue::Alignment(_) | ArgValue::StringPair(..) => Err(self
                .error_span(
                    "typst_unexpected_token",
                    format!("option literal is not a valid expression in '{function}'"),
                    span.start,
                    span.end,
                )
                .with_details(json!({ "construct": function }))),
        }
    }

    fn unknown_function(&self, function: &str, span: SourceSpan) -> InputError {
        self.error_span(
            "typst_unknown_name",
            format!("unknown function {function:?}"),
            span.start,
            span.end,
        )
        .with_details(json!({ "name": function }))
    }
}

fn resolve_name(name: &str) -> Option<SymbolSpec> {
    if let Some((_, em)) = SPACES.iter().find(|(candidate, _)| *candidate == name) {
        return Some(SymbolSpec::Space(*em));
    }
    if let Some((_, symbol, limits_default)) = LARGE_OPERATORS
        .iter()
        .find(|(candidate, _, _)| *candidate == name)
    {
        return Some(SymbolSpec::LargeOperator(*symbol, *limits_default));
    }
    if let Some((_, limits_default)) = OPERATOR_NAMES
        .iter()
        .find(|(candidate, _)| *candidate == name)
    {
        return Some(SymbolSpec::OperatorName(
            name_static(name)?,
            *limits_default,
        ));
    }
    if let Some((_, ch)) = GREEK.iter().find(|(candidate, _)| *candidate == name) {
        return Some(SymbolSpec::Identifier(*ch));
    }
    if let Some((_, ch, role)) = SYMBOLS.iter().find(|(candidate, _, _)| *candidate == name) {
        return Some(SymbolSpec::Operator(*ch, *role));
    }
    None
}

fn name_static(name: &str) -> Option<&'static str> {
    OPERATOR_NAMES
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(candidate, _)| *candidate)
}

fn resolve_unicode_symbol(ch: char) -> Option<SymbolSpec> {
    if let Some((_, symbol, limits_default)) = LARGE_OPERATORS
        .iter()
        .find(|(_, candidate, _)| *candidate == ch)
    {
        return Some(SymbolSpec::LargeOperator(*symbol, *limits_default));
    }
    if let Some((_, _, role)) = SYMBOLS.iter().find(|(_, candidate, _)| *candidate == ch) {
        return Some(SymbolSpec::Operator(ch, *role));
    }
    None
}

fn delimiter_role(ch: char) -> Option<MathRole> {
    match ch {
        '(' | '[' | '{' => Some(MathRole::Opening),
        ')' | ']' | '}' => Some(MathRole::Closing),
        '|' => Some(MathRole::Fence),
        _ => None,
    }
}

fn infer_right_delimiter(left: char) -> Option<char> {
    match left {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '|' => Some('|'),
        _ => None,
    }
}

fn parse_delimiter_part(text: &str) -> Option<Option<char>> {
    let mut chars = text.chars();
    match chars.next() {
        None => Some(None),
        Some(first) => {
            if chars.next().is_some() {
                None
            } else {
                Some(Some(first))
            }
        }
    }
}

fn arg_value_label(value: &ArgValue) -> Value {
    match value {
        ArgValue::Expr(_) => json!("expression"),
        ArgValue::String(text) => json!(text),
        ArgValue::Bool(value) => json!(value),
        ArgValue::None => json!("none"),
        ArgValue::Alignment(value) => json!(match value {
            Alignment::Left => "left",
            Alignment::Center => "center",
            Alignment::Right => "right",
        }),
        ArgValue::StringPair(left, right) => json!([left, right]),
    }
}
