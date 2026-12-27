//! Typst math input frontend.
//!
//! The frontend parses a practical, closed subset of Typst math mode directly into the canonical Math IR without invoking the Typst compiler.

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, GridKind, IrColor, IrNode,
    LimitsPlacement, MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, SourceSpan,
};
use serde_json::{Value, json};

use crate::contract::{Frontend, FrontendCapabilities, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::extension::{ExtensionRegistry, ExtensionTarget, builtin_registry};
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};
use crate::partial::IncompletePart;

/// Version of the supported Typst math subset.
pub use mathwright_contract::TYPST_MATH_INPUT_VERSION;

const SUPPORTED: &[&str] = &[
    "math mode identifiers, numbers, symbols and shorthands",
    "extension relation symbols ≔, ≕ and ∷ from the built-in mathtools battery",
    "fractions with / and frac(), roots with sqrt() and root()",
    "scripts, primes, limits() and scripts() placement overrides",
    "matched delimiters, lr(), abs(), norm(), floor() and ceil() with relative size",
    "mat(), vec(), cases(), binom() and aligned equations with & and line breaks",
    "grid options delim, align, augment, gap, row-gap, column-gap and cases reverse",
    "accents, overline and underline, overbrace and underbrace, brackets, parentheses and shells",
    "general accent() with supported accent names and explicit size",
    "attach() with top, bottom and corner attachments",
    "stretch() for stretchable horizontal and vertical glyphs and mid() middle delimiters",
    "cancel() options length, inverted, cross, angle and stroke color or width",
    "class(), op(), display sizes, cramped mode and math styles including cal() and scr()",
    "closed #text(fill: ...) color wrapper mapped to Math IR Color",
    "quoted text runs and explicit thin, med, thick, quad and wide spaces",
];

const UNSUPPORTED: &[&str] = &[
    "Typst document markup and code expressions",
    "set rules, show rules, user functions and packages",
    "frac styles other than vertical, round(), fill() and stroke() options",
    "layout functions such as box, hide, pad, place, move, scale and rotate",
    "arbitrary arrays, dictionaries, gradients and stroke or fill operations outside cancel",
    "nested alignment points or line breaks inside cells and function arguments",
    "op with non-string content and arbitrary composite arguments",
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
    "dot.triple",
    "arrow",
    "arrow.l",
    "arrow.l.r",
    "underline",
    "overline",
    "underbrace",
    "overbrace",
    "overbracket",
    "underbracket",
    "overparen",
    "underparen",
    "overshell",
    "undershell",
    "accent",
    "attach",
    "stretch",
    "mid",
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
    "scr",
];

const UNSUPPORTED_FUNCTIONS: &[&str] = &[
    "box", "hide", "pad", "place", "move", "scale", "rotate", "round", "fill", "stroke",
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

const HASH_WORDS: &[&str] = &[
    "true",
    "false",
    "none",
    "left",
    "center",
    "right",
    "black",
    "white",
    "red",
    "green",
    "blue",
    "cyan",
    "magenta",
    "yellow",
    "gray",
    "grey",
    "darkgray",
    "lightgray",
    "orange",
    "purple",
    "brown",
    "lime",
    "olive",
    "navy",
    "teal",
    "maroon",
    "pink",
    "violet",
    "indigo",
    "gold",
    "silver",
    "aqua",
    "fuchsia",
];

fn is_hash_word_prefix(prefix: &str) -> bool {
    HASH_WORDS
        .iter()
        .any(|word| word.starts_with(prefix) && *word != prefix)
}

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
        Self::parse_text_with_registry(text, options, limits, builtin_registry())
    }

    /// Parses Typst math text using an explicit extension registry snapshot.
    fn parse_text_with_registry(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        registry: &ExtensionRegistry,
    ) -> Result<ParsedInput, InputError> {
        let (parsed, _) = Self::parse_text_inner(text, options, limits, registry, false)?;
        Ok(parsed)
    }

    fn parse_text_inner(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        registry: &ExtensionRegistry,
        partial: bool,
    ) -> Result<(ParsedInput, Vec<IncompletePart>), InputError> {
        limits
            .check_input_bytes(text.len())
            .map_err(|error| error.with_format(InputFormat::TypstMath))?;
        let (start, end, block_wrapper, outer_incomplete) = outer_bounds_inner(text, partial)?;
        let display = options.display || block_wrapper;
        let mut parser = Parser {
            source: text,
            pos: start,
            limit: end,
            next_id: 0,
            limits,
            registry,
            partial,
            incomplete: Vec::new(),
        };
        let expression = parser.parse_document()?;
        let full_span = SourceSpan {
            start: 0,
            end: text.len(),
        };
        let mut document = MathIrDocument::new(expression)
            .with_format(InputFormat::TypstMath.as_str())
            .with_display(display);
        crate::contract::populate_source_map(&mut document, InputFormat::TypstMath);
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::TypstMath))?;
        document.validate().map_err(|error| {
            InputError::new("typst_ir_invalid", error.message())
                .with_format(InputFormat::TypstMath)
                .with_span(full_span)
                .with_details(json!({ "message": error.message() }))
        })?;
        let mut incomplete = parser.incomplete;
        if let Some(part) = outer_incomplete {
            incomplete.insert(0, part);
        }
        Ok((
            ParsedInput::from_document(InputFormat::TypstMath, document, Vec::new()),
            incomplete,
        ))
    }
}

pub(crate) fn parse_partial_text(
    input: &[u8],
    options: &ParseOptions,
    limits: &InputLimits,
) -> Result<(ParsedInput, Vec<IncompletePart>), InputError> {
    let text = std::str::from_utf8(input).map_err(|error| {
        InputError::new(
            "invalid_utf8",
            format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
        )
        .with_format(InputFormat::TypstMath)
    })?;
    TypstMathFrontend::parse_text_inner(text, options, limits, builtin_registry(), true)
}

impl Frontend for TypstMathFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::TypstMath
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::TypstMath,
            profile: "Typst math subset",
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

fn outer_bounds_inner(
    text: &str,
    partial: bool,
) -> Result<(usize, usize, bool, Option<IncompletePart>), InputError> {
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
        return Ok((start, start, false, None));
    }
    let first_dollar = text[start..].starts_with('$');
    let last_dollar = text[..end].ends_with('$');
    if !first_dollar && !last_dollar {
        return Ok((start, end, false, None));
    }
    if first_dollar && !last_dollar {
        if partial {
            let inner_start = start + 1;
            let span = SourceSpan { start, end };
            let block = text[inner_start..end]
                .chars()
                .next()
                .is_some_and(char::is_whitespace);
            return Ok((
                inner_start,
                end,
                block,
                Some(IncompletePart::new(
                    "unclosed_dollar",
                    "unclosed '$' before end of input",
                    Some(span),
                )),
            ));
        }
        return Err(
            InputError::new("typst_unexpected_dollar", "unmatched '$' delimiter")
                .with_span(SourceSpan { start, end })
                .with_format(InputFormat::TypstMath)
                .with_details(json!({ "position": start })),
        );
    }
    if first_dollar && last_dollar && end - start == 1 && partial {
        return Ok((
            end,
            end,
            false,
            Some(IncompletePart::new(
                "unclosed_dollar",
                "unclosed '$' before end of input",
                Some(SourceSpan { start, end }),
            )),
        ));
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
    Ok((inner_start, inner_end, block, None))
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
#[allow(clippy::large_enum_variant)]
enum ArgValue {
    Expr(IrNode),
    String(String),
    StringPrefix(String),
    Bool(bool),
    None,
    Alignment(Alignment),
    StringPair(String, String),
    Integer(i64),
    Relative { percent: f64, em: f64 },
    Angle(f64),
    Color(IrColor),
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
    registry: &'a ExtensionRegistry,
    partial: bool,
    incomplete: Vec<IncompletePart>,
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

    fn mark(&mut self, code: &str, message: impl Into<String>, start: usize, end: usize) {
        let start = start.min(self.source.len());
        let end = end.max(start).min(self.source.len());
        let part = IncompletePart::new(code, message, Some(SourceSpan { start, end }));
        if !self.incomplete.iter().any(|existing| {
            existing.code == part.code
                && existing.message == part.message
                && existing.span == part.span
        }) {
            self.incomplete.push(part);
        }
    }

    fn empty_row(&mut self) -> IrNode {
        self.row(Vec::new(), self.pos, self.pos)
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
        let auto_size = matches!(
            node.presentation
                .delimiter_size
                .unwrap_or(DelimiterSize::Auto),
            DelimiterSize::Auto
        );
        let kind = node.kind;
        match kind {
            NodeKind::Fenced {
                left, body, right, ..
            } if left.glyph == Some('(') && right.glyph == Some(')') && auto_size => *body,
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
                    if self.partial {
                        self.mark(
                            "unclosed_comment",
                            "unclosed block comment before end of input",
                            start,
                            self.limit,
                        );
                        continue;
                    }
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
                    augment: None,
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
            let next = self.peek();
            let right_node = if next.is_none() && self.partial {
                self.mark(
                    "missing_operand",
                    "missing operand for fraction before end of input",
                    slash,
                    self.pos,
                );
                self.empty_row()
            } else {
                let Some(next) = next else {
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
                if right.grouped {
                    Self::unwrap_group(right.node)
                } else {
                    right.node
                }
            };
            let left_span = left.span.unwrap_or(SourceSpan { start, end: start });
            let right_span = right_node.span.unwrap_or(SourceSpan {
                start: self.pos,
                end: self.pos,
            });
            let left_node = if !saw_fraction && grouped {
                Self::unwrap_group(left)
            } else {
                left
            };
            let numerator = self.ensure_row(left_node, left_span);
            let denominator = self.ensure_row(right_node, right_span);
            let end = self.pos;
            let mut fraction = self.node(
                NodeKind::Fraction {
                    numerator: Box::new(numerator),
                    denominator: Box::new(denominator),
                },
                SourceSpan { start, end },
            );
            fraction.presentation.bar = Some(true);
            left = fraction;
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
            if self.partial {
                self.mark(
                    "missing_operand",
                    "missing operand for attachment before end of input",
                    start,
                    self.pos,
                );
                return Ok(self.empty_row());
            }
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
            if self.partial {
                self.mark(
                    "missing_operand",
                    "missing operand for expression before end of input",
                    start,
                    self.pos,
                );
                return Ok(Primary {
                    node: self.empty_row(),
                    grouped: false,
                });
            }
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
            '#' if self.is_text_call() => self.parse_text_color(depth),
            '#' if self.partial && self.is_incomplete_text_call() => {
                let end = self.limit;
                self.pos = end;
                self.mark(
                    "incomplete_name",
                    "incomplete #text expression before end of input",
                    start,
                    end,
                );
                Ok(Primary {
                    node: self.empty_row(),
                    grouped: false,
                })
            }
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
                    node: self.node(NodeKind::Text { text }, span),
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

    fn is_text_call(&self) -> bool {
        let rest = &self.source[self.pos..self.limit];
        if !rest.starts_with("#text") {
            return false;
        }
        self.source[self.pos + "#text".len()..self.limit]
            .chars()
            .next()
            .is_none_or(|ch| !(ch.is_alphanumeric() || matches!(ch, '_' | '.')))
    }

    fn is_incomplete_text_call(&self) -> bool {
        let rest = self.source[self.pos..self.limit].trim_end();
        rest.len() < "#text".len() && "#text".starts_with(rest)
    }

    fn parse_text_color(&mut self, depth: u64) -> Result<Primary, InputError> {
        let start = self.pos;
        let marks_before = self.incomplete.len();
        self.pos += "#text".len();
        self.skip_trivia()?;
        let mut fill: Option<IrColor> = None;
        let mut positional: Vec<(ArgValue, SourceSpan)> = Vec::new();
        let mut call_end = None;
        let mut call_closed = true;
        if self.peek() == Some('(') {
            let open_pos = self.pos;
            self.bump();
            let (args, closed) = self.parse_call_args("text", open_pos, &["fill"], depth + 1)?;
            call_closed = closed;
            call_end = Some(self.pos);
            for arg in args {
                match (arg.name, arg.value) {
                    (Some(name), value) if name == "fill" => {
                        fill = Some(self.color_from_value(value, "text", "fill", arg.span)?);
                    }
                    (None, value) => positional.push((value, arg.span)),
                    (Some(name), value) => {
                        return Err(self.invalid_option(
                            "text",
                            &name,
                            arg.span.start,
                            arg.span.end,
                            arg_value_label(&value),
                        ));
                    }
                }
            }
        }
        if positional.len() > 1 {
            return Err(self
                .error_span(
                    "typst_syntax",
                    "too many arguments for '#text'",
                    start,
                    self.pos,
                )
                .with_details(json!({ "construct": "text" })));
        }
        self.skip_trivia()?;
        let (body, end) = if let Some((value, span)) = positional.into_iter().next() {
            let body = self.take_expr(value, span, "text")?;
            (body, call_end.unwrap_or(self.pos))
        } else if self.peek() == Some('[') {
            let bracket_start = self.pos;
            self.bump();
            let body_start = self.pos;
            let (children, stop) = self.parse_sequence_until(&[']'], false, false, depth + 1)?;
            match stop {
                SeqStop::Char(']') => {
                    self.bump();
                    let end = self.pos;
                    let body_end = end - ']'.len_utf8();
                    (self.collapse_row(children, body_start, body_end), end)
                }
                SeqStop::End if self.partial => {
                    let end = self.pos;
                    self.mark(
                        "unclosed_group",
                        "unclosed '[' in #text color wrapper before end of input",
                        bracket_start,
                        end,
                    );
                    (self.collapse_row(children, body_start, end), end)
                }
                SeqStop::End => {
                    return Err(self
                        .error_span(
                            "typst_unclosed",
                            "unclosed '[' in #text color wrapper",
                            bracket_start,
                            self.limit,
                        )
                        .with_details(json!({ "delimiter": "[" })));
                }
                _ => {
                    return Err(self.unexpected_token(self.pos, "]"));
                }
            }
        } else if self.partial && (!call_closed || self.pos >= self.limit) {
            if call_closed && self.pos >= self.limit {
                self.mark(
                    "missing_argument",
                    "missing body for #text before end of input",
                    start,
                    self.pos,
                );
            }
            (self.empty_row(), self.pos)
        } else {
            return Err(self.missing_operand(
                "text",
                SourceSpan {
                    start,
                    end: self.pos,
                },
            ));
        };
        let Some(color) = fill else {
            if self.partial {
                if self.incomplete.len() == marks_before {
                    self.mark(
                        "missing_argument",
                        "missing fill color for #text before end of input",
                        start,
                        self.pos,
                    );
                }
                return Ok(Primary {
                    node: self.empty_row(),
                    grouped: false,
                });
            }
            return Err(self.unsupported_construct("#text without fill", SourceSpan { start, end }));
        };
        let span = SourceSpan { start, end };
        Ok(Primary {
            node: self.node(
                NodeKind::Color {
                    color,
                    body: Box::new(body),
                },
                span,
            ),
            grouped: false,
        })
    }

    fn color_from_value(
        &self,
        value: ArgValue,
        function: &str,
        option: &str,
        span: SourceSpan,
    ) -> Result<IrColor, InputError> {
        match value {
            ArgValue::Color(color) => Ok(color),
            ArgValue::String(text) => parse_color_literal(&text).ok_or_else(|| {
                self.invalid_option(function, option, span.start, span.end, json!(text))
            }),
            other => Err(self.invalid_option(
                function,
                option,
                span.start,
                span.end,
                arg_value_label(&other),
            )),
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
                            left: DelimiterSpec::new(Some(open)),
                            body: Box::new(body),
                            right: DelimiterSpec::new(Some(close)),
                            middle: Vec::new(),
                        },
                        SourceSpan { start, end },
                    ),
                    grouped,
                })
            }
            SeqStop::End if self.partial => {
                let end = self.pos;
                let body_start = start + open.len_utf8();
                let body = self.collapse_row(children, body_start, end);
                self.mark(
                    "unclosed_group",
                    format!("unclosed {open:?} before end of input"),
                    start,
                    end,
                );
                Ok(Primary {
                    node: self.node(
                        NodeKind::Fenced {
                            left: DelimiterSpec::new(Some(open)),
                            body: Box::new(body),
                            right: DelimiterSpec::new(None),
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
        if self.partial && self.peek() == Some('.') {
            let tail = self.source[self.pos..self.limit].trim_end();
            if tail == "." && (is_supported_function_name(&name) || is_known_name_prefix(&name)) {
                let end = self.limit;
                self.pos = end;
                self.mark(
                    "incomplete_name",
                    format!("incomplete qualified name {name:?} before end of input"),
                    start,
                    end,
                );
                return Ok(Primary {
                    node: self.empty_row(),
                    grouped: false,
                });
            }
        }
        self.skip_trivia()?;
        let has_call = self.peek() == Some('(');
        if UNSUPPORTED_FUNCTIONS.contains(&name.as_str()) {
            return Err(self.unsupported_construct(
                &name,
                SourceSpan {
                    start,
                    end: name_end,
                },
            ));
        }
        let template_binding = self
            .registry
            .resolve_binding(InputFormat::TypstMath, &name)
            .is_some_and(|resolved| matches!(resolved.target, ExtensionTarget::Template { .. }));
        if has_call && (template_binding || is_supported_function_name(&name)) {
            let open_pos = self.pos;
            self.bump();
            let node = self.parse_call(&name, start, open_pos, depth)?;
            return Ok(Primary {
                node,
                grouped: false,
            });
        }
        if (template_binding && name != "dot")
            || (is_supported_function_name(&name) && name != "dot")
        {
            if self.partial && self.pos >= self.limit {
                self.mark(
                    "missing_operand",
                    format!("missing operand for {name} before end of input"),
                    start,
                    self.pos,
                );
                if name == "accent" {
                    return Ok(Primary {
                        node: self.empty_row(),
                        grouped: false,
                    });
                }
                let call_span = SourceSpan {
                    start,
                    end: self.pos,
                };
                let node = self.build_call(&name, Vec::new(), call_span, true)?;
                return Ok(Primary {
                    node,
                    grouped: false,
                });
            }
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
        if self.partial && name_end >= self.limit && is_known_name_prefix(&name) {
            self.mark(
                "incomplete_name",
                format!("incomplete name {name:?} before end of input"),
                start,
                name_end,
            );
            return Ok(Primary {
                node: self.empty_row(),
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
                let mut symbol_name = [0u8; 4];
                if let Some(symbol) = self
                    .registry
                    .resolve_symbol(InputFormat::TypstMath, ch.encode_utf8(&mut symbol_name))
                {
                    return Ok(Primary {
                        node: self.node(
                            NodeKind::Operator {
                                symbol: symbol.glyph.to_string(),
                                variant: MathVariant::Normal,
                                role: symbol.role,
                            },
                            SourceSpan { start, end },
                        ),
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
                if self.partial {
                    let end = self.limit;
                    self.mark(
                        "unclosed_string",
                        "unclosed string literal before end of input",
                        start,
                        end,
                    );
                    return Ok((text, SourceSpan { start, end }));
                }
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
                        if self.partial {
                            let end = self.limit;
                            self.mark(
                                "unclosed_string",
                                "unclosed string literal before end of input",
                                start,
                                end,
                            );
                            return Ok((text, SourceSpan { start, end }));
                        }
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

    fn incomplete_option_token(&self, allowed: &[&str], allow_single: bool) -> Option<String> {
        if !self.partial || self.pos >= self.limit {
            return None;
        }
        let tail = self.source[self.pos..self.limit].trim_end();
        if tail.is_empty()
            || tail.len() > 32
            || !tail
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphabetic())
            || !tail
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        {
            return None;
        }
        let matched = allowed
            .iter()
            .any(|option| *option == tail || option.starts_with(tail));
        if !matched {
            return None;
        }
        if tail.chars().count() == 1 && !allowed.contains(&tail) && !allow_single {
            return None;
        }
        Some(tail.to_string())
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
    ) -> Result<(ArgValue, bool), InputError> {
        self.skip_trivia()?;
        if self.partial && self.hash_option_value_incomplete(option, self.pos) {
            let end = self.limit;
            self.pos = end;
            self.mark(
                "missing_argument",
                format!("incomplete value for option {option:?} before end of input"),
                value_start,
                end,
            );
            return Ok((ArgValue::None, false));
        }
        match self.peek() {
            Some('"') => {
                let before = self.incomplete.len();
                let (text, _) = self.parse_string_literal()?;
                let closed = self.incomplete.len() == before;
                Ok((ArgValue::String(text), closed))
            }
            Some('#') => {
                let value = self.parse_hash_value(Some((function, option)))?;
                Ok((value, true))
            }
            None if self.partial => {
                self.mark(
                    "missing_argument",
                    format!("missing value for option {option:?} before end of input"),
                    value_start,
                    self.pos,
                );
                Ok((ArgValue::None, false))
            }
            _ => Err(self.invalid_option(function, option, value_start, self.pos, Value::Null)),
        }
    }

    fn hash_option_value_incomplete(&self, option: &str, value_start: usize) -> bool {
        let raw = self.source[value_start..self.limit].trim_end();
        let Some(body) = raw.strip_prefix('#') else {
            return false;
        };
        if body.is_empty() {
            return true;
        }
        if body.starts_with('(') {
            return !body.ends_with(')');
        }
        let word_prefix = is_hash_word_prefix(body);
        if word_prefix {
            return true;
        }
        let color_option = matches!(option, "fill" | "stroke");
        let hex_prefix = body.chars().all(|ch| ch.is_ascii_hexdigit())
            && matches!(body.len(), 1 | 2 | 5 | 7)
            && (color_option || body.len() > 2);
        if hex_prefix {
            return true;
        }
        let (number, unit) = split_relative_number(body);
        if number.is_empty()
            || number == "."
            || !number
                .chars()
                .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+'))
        {
            return false;
        }
        let expects_relative = matches!(
            option,
            "size" | "gap" | "row-gap" | "column-gap" | "length" | "stroke"
        );
        let expects_angle = option == "angle";
        if unit.is_empty() {
            return expects_relative || expects_angle;
        }
        if unit == "%" || unit == "em" || unit == "deg" || unit == "°" {
            return false;
        }
        let valid_chars = unit
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '%' || ch == '°');
        valid_chars
            && ((expects_relative && ("%".starts_with(unit) || "em".starts_with(unit)))
                || (expects_angle && "deg".starts_with(unit)))
    }

    fn parse_hash_value(
        &mut self,
        option_context: Option<(&str, &str)>,
    ) -> Result<ArgValue, InputError> {
        let start = self.pos;
        self.bump();
        self.skip_trivia()?;
        if self.partial && self.pos >= self.limit {
            self.mark(
                "missing_argument",
                "missing hash expression before end of input",
                start,
                self.pos,
            );
            return Ok(ArgValue::None);
        }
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
        let token_len = self
            .tail()
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric())
            .map(char::len_utf8)
            .sum::<usize>();
        if token_len > 0 {
            let token = &self.source[self.pos..self.pos + token_len];
            let color_context =
                option_context.is_some_and(|(_, option)| matches!(option, "fill" | "stroke"));
            let is_hex_color = matches!(token.len(), 3 | 4 | 6 | 8)
                && token.chars().all(|ch| ch.is_ascii_hexdigit())
                && (color_context
                    || (token.chars().any(|ch| ch.is_ascii_alphabetic())
                        && token.chars().any(|ch| ch.is_ascii_digit())))
                && self.source[self.pos + token_len..self.limit]
                    .chars()
                    .next()
                    .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
            if is_hex_color && let Some(color) = IrColor::parse_hex(token) {
                self.pos += token_len;
                return Ok(ArgValue::Color(color));
            }
        }
        if self.peek().is_some_and(|ch| {
            ch.is_ascii_digit()
                || matches!(ch, '-' | '+')
                || (ch == '.'
                    && self.tail()[1..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_digit()))
        }) {
            let mut negative = false;
            if matches!(self.peek(), Some('-' | '+')) {
                negative = self.peek() == Some('-');
                self.bump();
            }
            let digits_start = self.pos;
            let mut saw_dot = false;
            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    self.bump();
                } else if ch == '.' && !saw_dot {
                    saw_dot = true;
                    self.bump();
                } else {
                    break;
                }
            }
            let number_text = &self.source[digits_start..self.pos];
            if number_text.is_empty() || number_text == "." {
                return Err(self.hash_value_error(
                    option_context,
                    start,
                    self.pos,
                    json!(format!("#{}", &self.source[literal_start..self.pos])),
                ));
            }
            let value: f64 = number_text.parse().map_err(|_| {
                self.hash_value_error(
                    option_context,
                    start,
                    self.pos,
                    json!(format!("#{}", &self.source[literal_start..self.pos])),
                )
            })?;
            let value = if negative { -value } else { value };
            if self.peek() == Some('%') {
                self.bump();
                return Ok(ArgValue::Relative {
                    percent: value,
                    em: 0.0,
                });
            }
            if self.tail().starts_with("em") {
                self.pos += 2;
                return Ok(ArgValue::Relative {
                    percent: 0.0,
                    em: value,
                });
            }
            if self.tail().starts_with("deg") {
                self.pos += 3;
                return Ok(ArgValue::Angle(value));
            }
            if self.peek() == Some('°') {
                self.bump();
                return Ok(ArgValue::Angle(value));
            }
            if !saw_dot && value.fract() == 0.0 {
                return Ok(ArgValue::Integer(value as i64));
            }
            return Err(self.hash_value_error(
                option_context,
                start,
                self.pos,
                json!(format!("#{}", &self.source[literal_start..self.pos])),
            ));
        }
        if !self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            return Err(self.hash_value_error(option_context, start, self.pos, Value::Null));
        }
        while self.peek().is_some_and(|ch| ch.is_ascii_alphanumeric()) {
            self.bump();
        }
        let word = self.source[literal_start..self.pos].to_string();
        if self.partial && self.pos >= self.limit && is_hash_word_prefix(&word) {
            self.mark(
                "missing_argument",
                format!("incomplete hash expression #{word} before end of input"),
                start,
                self.pos,
            );
            return Ok(ArgValue::None);
        }
        match word.as_str() {
            "true" => Ok(ArgValue::Bool(true)),
            "false" => Ok(ArgValue::Bool(false)),
            "none" => Ok(ArgValue::None),
            "left" => Ok(ArgValue::Alignment(Alignment::Left)),
            "center" => Ok(ArgValue::Alignment(Alignment::Center)),
            "right" => Ok(ArgValue::Alignment(Alignment::Right)),
            _ => {
                if let Some(color) = parse_color_literal(&word) {
                    return Ok(ArgValue::Color(color));
                }
                Err(self.hash_value_error(
                    option_context,
                    start,
                    self.pos,
                    json!(format!("#{word}")),
                ))
            }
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
            "accent" => self.parse_accent_call(start, open_pos, depth),
            _ => {
                let allowed: &[&str] = match name {
                    "frac" => &["style"],
                    "op" => &["limits"],
                    "cancel" => &["length", "inverted", "cross", "angle", "stroke"],
                    "display" | "inline" | "script" | "sscript" => &["cramped"],
                    "lr" | "abs" | "norm" | "floor" | "ceil" | "stretch" => &["size"],
                    "hat" | "tilde" | "grave" | "acute" | "macron" | "breve" | "caron"
                    | "diaer" | "dot" | "dot.double" | "dot.triple" | "arrow" | "arrow.l"
                    | "arrow.l.r" | "underline" | "overline" | "overbracket" | "underbracket"
                    | "overparen" | "underparen" | "overshell" | "undershell" => {
                        &["size", "dotless"]
                    }
                    "attach" => &["t", "b", "tl", "bl", "tr", "br"],
                    _ => &[],
                };
                let (args, closed) = self.parse_call_args(name, open_pos, allowed, depth)?;
                let call_span = SourceSpan {
                    start,
                    end: self.pos,
                };
                self.build_call(name, args, call_span, !closed)
            }
        }
    }

    fn parse_accent_call(
        &mut self,
        start: usize,
        open_pos: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let mut base: Option<(IrNode, SourceSpan)> = None;
        let mut accent: Option<(ArgValue, SourceSpan)> = None;
        let mut named: Vec<Argument> = Vec::new();
        let mut closed = true;
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                if self.partial {
                    self.mark(
                        "unclosed_call",
                        "unclosed function call \"accent\" before end of input",
                        open_pos,
                        self.limit,
                    );
                    closed = false;
                    break;
                }
                return Err(self.unclosed_call(open_pos));
            }
            if self.peek() == Some(')') {
                self.bump();
                break;
            }
            if let Some((name, name_start, after_colon)) = self.try_named_arg_head()? {
                if !matches!(name.as_str(), "size" | "dotless") {
                    return Err(self.invalid_option(
                        "accent",
                        &name,
                        name_start,
                        after_colon,
                        Value::Null,
                    ));
                }
                if named
                    .iter()
                    .any(|arg| arg.name.as_deref() == Some(name.as_str()))
                {
                    return Err(self.invalid_option(
                        "accent",
                        &name,
                        name_start,
                        after_colon,
                        json!("duplicate"),
                    ));
                }
                self.skip_trivia()?;
                let value_start = self.pos;
                let (value, complete) = self.parse_option_value("accent", &name, value_start)?;
                if !complete {
                    closed = false;
                    break;
                }
                named.push(Argument {
                    name: Some(name),
                    value,
                    span: SourceSpan {
                        start: name_start,
                        end: self.pos,
                    },
                });
            } else if base.is_none() {
                let arg_start = self.pos;
                let (children, _) =
                    self.parse_sequence_until(&[',', ')'], false, false, depth + 1)?;
                let arg_end = self.pos;
                let node = self.collapse_row(children, arg_start, arg_end);
                base = Some((
                    node,
                    SourceSpan {
                        start: arg_start,
                        end: arg_end,
                    },
                ));
            } else if accent.is_none() {
                let arg_start = self.pos;
                let value = if self.peek() == Some('"') {
                    let before = self.incomplete.len();
                    let (text, _) = self.parse_string_literal()?;
                    if self.incomplete.len() > before {
                        ArgValue::StringPrefix(text)
                    } else {
                        ArgValue::String(text)
                    }
                } else if self.peek() == Some('`') {
                    self.bump();
                    ArgValue::String("`".to_string())
                } else if self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
                    let name = self.scan_qualified_name();
                    if self.peek() == Some('(') {
                        let (children, _) =
                            self.parse_sequence_until(&[',', ')'], false, false, depth + 1)?;
                        let end = self.pos;
                        ArgValue::Expr(self.collapse_row(children, arg_start, end))
                    } else if name.is_empty() {
                        return Err(self.invalid_option(
                            "accent",
                            "accent",
                            arg_start,
                            self.pos,
                            Value::Null,
                        ));
                    } else {
                        ArgValue::String(name)
                    }
                } else {
                    let (children, _) =
                        self.parse_sequence_until(&[',', ')'], false, false, depth + 1)?;
                    let arg_end = self.pos;
                    ArgValue::Expr(self.collapse_row(children, arg_start, arg_end))
                };
                accent = Some((
                    value,
                    SourceSpan {
                        start: arg_start,
                        end: self.pos,
                    },
                ));
            } else {
                if self.partial
                    && let Some(option) = self.incomplete_option_token(&["size", "dotless"], true)
                {
                    let option_start = self.pos;
                    let option_len = option.len();
                    self.pos = self.limit;
                    self.mark(
                        "incomplete_name",
                        "incomplete named argument for \"accent\" before end of input",
                        option_start,
                        option_start + option_len,
                    );
                    closed = false;
                    break;
                }
                return Err(self
                    .error_span(
                        "typst_syntax",
                        "too many arguments for 'accent'",
                        start,
                        self.pos,
                    )
                    .with_details(json!({ "construct": "accent" })));
            }
            self.skip_trivia()?;
            if self.pos >= self.limit {
                if self.partial {
                    self.mark(
                        "unclosed_call",
                        "unclosed function call \"accent\" before end of input",
                        open_pos,
                        self.limit,
                    );
                    closed = false;
                    break;
                }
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
                None => {
                    if self.partial {
                        self.mark(
                            "unclosed_call",
                            "unclosed function call \"accent\" before end of input",
                            open_pos,
                            self.limit,
                        );
                        closed = false;
                        break;
                    }
                    return Err(self.unclosed_call(open_pos));
                }
            }
        }
        let call_span = SourceSpan {
            start,
            end: self.pos,
        };
        let base = if let Some((base, _)) = base {
            base
        } else if self.partial && !closed {
            self.empty_row()
        } else {
            return Err(self.missing_operand("accent", call_span));
        };
        let Some((accent_value, accent_span)) = accent else {
            if self.partial && !closed {
                return Ok(base);
            }
            return Err(self.missing_operand("accent", call_span));
        };
        let accent = match self.accent_spec_from_value(accent_value, accent_span) {
            Ok(accent) => accent,
            Err(_) if self.partial && !closed => return Ok(base),
            Err(error) => return Err(error),
        };
        let mut scale = None;
        for arg in &named {
            match (arg.name.as_deref(), &arg.value) {
                (Some("size"), value) => {
                    let Some(factor) = relative_factor(value) else {
                        return Err(self.invalid_option(
                            "accent",
                            "size",
                            arg.span.start,
                            arg.span.end,
                            arg_value_label(value),
                        ));
                    };
                    if !(factor.is_finite() && factor > 0.0 && factor <= 8.0) {
                        return Err(self.invalid_option(
                            "accent",
                            "size",
                            arg.span.start,
                            arg.span.end,
                            arg_value_label(value),
                        ));
                    }
                    scale = Some(factor);
                }
                (Some("dotless"), ArgValue::Bool(false)) => {}
                (Some("dotless"), ArgValue::Bool(true)) => {
                    return Err(self.unsupported_construct("accent dotless", arg.span));
                }
                (Some(name), value) => {
                    return Err(self.invalid_option(
                        "accent",
                        name,
                        arg.span.start,
                        arg.span.end,
                        arg_value_label(value),
                    ));
                }
                _ => {}
            }
        }
        let mut node = self.node(
            NodeKind::Accent {
                base: Box::new(base),
                accent,
            },
            call_span,
        );
        node.presentation.accent_scale = scale;
        Ok(node)
    }

    fn accent_spec_from_value(
        &self,
        value: ArgValue,
        span: SourceSpan,
    ) -> Result<AccentSpec, InputError> {
        let text = match value {
            ArgValue::String(text) | ArgValue::StringPrefix(text) => text,
            ArgValue::Expr(node) => match extract_single_glyph(&node) {
                Some(ch) => ch.to_string(),
                None => {
                    return Err(
                        self.unsupported_construct("accent with composite accent expression", span)
                    );
                }
            },
            other => {
                return Err(self.invalid_option(
                    "accent",
                    "accent",
                    span.start,
                    span.end,
                    arg_value_label(&other),
                ));
            }
        };
        if let Some(spec) = accent_spec_from_name(&text) {
            return Ok(spec);
        }
        let mut chars = text.chars();
        if let Some(first) = chars.next()
            && chars.next().is_none()
        {
            return Ok(accent_spec_from_char(first));
        }
        Err(self.invalid_option("accent", "accent", span.start, span.end, json!(text)))
    }

    fn parse_call_args(
        &mut self,
        function: &str,
        open_pos: usize,
        allowed_options: &[&str],
        depth: u64,
    ) -> Result<(Vec<Argument>, bool), InputError> {
        let mut args: Vec<Argument> = Vec::new();
        let mut seen_options: Vec<String> = Vec::new();
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                if self.partial {
                    self.mark(
                        "unclosed_call",
                        format!("unclosed function call {function:?} before end of input"),
                        open_pos,
                        self.limit,
                    );
                    return Ok((args, false));
                }
                return Err(self.unclosed_call(open_pos));
            }
            if self.peek() == Some(')') {
                self.bump();
                return Ok((args, true));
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
                if seen_options.iter().any(|seen| seen == &name) {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        json!("duplicate"),
                    ));
                }
                seen_options.push(name.clone());
                self.skip_trivia()?;
                let value_start = self.pos;
                let value = if function == "attach" {
                    match self.peek() {
                        Some('"') => {
                            let before = self.incomplete.len();
                            let (text, _) = self.parse_string_literal()?;
                            if self.incomplete.len() > before {
                                ArgValue::StringPrefix(text)
                            } else {
                                ArgValue::String(text)
                            }
                        }
                        Some('#') => self.parse_hash_value(Some((function, &name)))?,
                        _ => {
                            let start = self.pos;
                            let (children, _) =
                                self.parse_sequence_until(&[',', ')'], false, false, depth + 1)?;
                            let end = self.pos;
                            ArgValue::Expr(self.collapse_row(children, start, end))
                        }
                    }
                } else {
                    let (value, complete) =
                        self.parse_option_value(function, &name, value_start)?;
                    if !complete {
                        return Ok((args, false));
                    }
                    value
                };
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
                let positional_count = args
                    .iter()
                    .filter(|argument| argument.name.is_none())
                    .count();
                let allow_single = positional_count >= min_call_args(function);
                if let Some(option) = self.incomplete_option_token(allowed_options, allow_single) {
                    let option_start = self.pos;
                    let option_end = option_start + option.len();
                    self.pos = self.limit;
                    self.mark(
                        "incomplete_name",
                        format!("incomplete named argument {option:?} before end of input"),
                        option_start,
                        option_end,
                    );
                    return Ok((args, false));
                }
                let start = self.pos;
                let value = match self.peek() {
                    Some('"') => {
                        let before = self.incomplete.len();
                        let (text, _) = self.parse_string_literal()?;
                        if self.incomplete.len() > before {
                            ArgValue::StringPrefix(text)
                        } else {
                            ArgValue::String(text)
                        }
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
                if self.partial {
                    self.mark(
                        "unclosed_call",
                        format!("unclosed function call {function:?} before end of input"),
                        open_pos,
                        self.limit,
                    );
                    return Ok((args, false));
                }
                return Err(self.unclosed_call(open_pos));
            }
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(')') => {
                    self.bump();
                    return Ok((args, true));
                }
                Some(ch) => return Err(self.unexpected_token(self.pos, ch.to_string())),
                None => {
                    if self.partial {
                        self.mark(
                            "unclosed_call",
                            format!("unclosed function call {function:?} before end of input"),
                            open_pos,
                            self.limit,
                        );
                        return Ok((args, false));
                    }
                    return Err(self.unclosed_call(open_pos));
                }
            }
        }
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
            delimiter_right = Some('}');
        }
        let mut align = Alignment::Center;
        let mut align_explicit = false;
        let mut augment: Option<i64> = None;
        let mut gap: Option<f64> = None;
        let mut row_gap: Option<f64> = None;
        let mut column_gap: Option<f64> = None;
        let mut reverse = false;
        let mut seen_options: Vec<String> = Vec::new();
        let mut positional_seen = false;
        let mut after_alignment = false;
        let mut incomplete = false;
        loop {
            self.skip_trivia()?;
            if self.pos >= self.limit {
                if self.partial {
                    self.mark(
                        "unclosed_call",
                        format!("unclosed function call {function:?} before end of input"),
                        open_pos,
                        self.limit,
                    );
                    incomplete = true;
                    break;
                }
                return Err(self.unclosed_call(open_pos));
            }
            if self.peek() == Some(')') {
                self.bump();
                if function != "vec" && !row.is_empty() {
                    rows.push(std::mem::take(&mut row));
                }
                break;
            }
            if let Some((name, name_start, after_colon)) = self.try_named_arg_head()? {
                let allowed = grid_options(function);
                if !allowed.contains(&name.as_str()) {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        Value::Null,
                    ));
                }
                if seen_options.iter().any(|seen| seen == &name) {
                    return Err(self.invalid_option(
                        function,
                        &name,
                        name_start,
                        after_colon,
                        json!("duplicate"),
                    ));
                }
                seen_options.push(name.clone());
                self.skip_trivia()?;
                let value_start = self.pos;
                if self.partial && self.pos >= self.limit {
                    self.mark(
                        "missing_argument",
                        format!("missing value for option {name:?} before end of input"),
                        value_start,
                        self.pos,
                    );
                    incomplete = true;
                    break;
                }
                let (value, value_complete) =
                    self.parse_option_value(function, &name, value_start)?;
                if !value_complete {
                    incomplete = true;
                    break;
                }
                let value_end = self.pos;
                match (name.as_str(), value) {
                    ("delim", ArgValue::None) => {
                        delimiter_left = None;
                        delimiter_right = None;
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
                    }
                    ("align", ArgValue::Alignment(value)) => {
                        align = value;
                        align_explicit = true;
                    }
                    ("reverse", ArgValue::Bool(value)) => {
                        reverse = value;
                    }
                    ("augment", ArgValue::None) => {
                        augment = None;
                    }
                    ("augment", ArgValue::Integer(value)) => {
                        if value == 0 {
                            return Err(self.invalid_option(
                                function,
                                "augment",
                                name_start,
                                value_end,
                                json!(value),
                            ));
                        }
                        augment = Some(value);
                    }
                    ("gap" | "row-gap" | "column-gap", value) => {
                        let Some(em) = relative_em(&value) else {
                            return Err(self.invalid_option(
                                function,
                                &name,
                                name_start,
                                value_end,
                                arg_value_label(&value),
                            ));
                        };
                        if !(em.is_finite() && (0.0..=64.0).contains(&em)) {
                            return Err(self.invalid_option(
                                function,
                                &name,
                                name_start,
                                value_end,
                                arg_value_label(&value),
                            ));
                        }
                        match name.as_str() {
                            "gap" => gap = Some(em),
                            "row-gap" => row_gap = Some(em),
                            _ => column_gap = Some(em),
                        }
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
                            rows.push(std::mem::take(&mut row));
                        }
                        break;
                    }
                    Some(ch) => return Err(self.unexpected_token(self.pos, ch.to_string())),
                    None => {
                        if self.partial {
                            self.mark(
                                "unclosed_call",
                                format!("unclosed function call {function:?} before end of input"),
                                open_pos,
                                self.limit,
                            );
                            incomplete = true;
                            break;
                        }
                        return Err(self.unclosed_call(open_pos));
                    }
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
            if let Some(option) = self.incomplete_option_token(grid_options(function), false) {
                let option_start = self.pos;
                let option_end = option_start + option.len();
                self.pos = self.limit;
                self.mark(
                    "incomplete_name",
                    format!("incomplete grid option {option:?} before end of input"),
                    option_start,
                    option_end,
                );
                incomplete = true;
                break;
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
                if self.partial && self.pos >= self.limit {
                    let empty = self.row(Vec::new(), cell_end, cell_end);
                    row.push(empty);
                    self.mark(
                        "unclosed_call",
                        "unclosed function call \"cases\" before end of input",
                        open_pos,
                        self.limit,
                    );
                    incomplete = true;
                    break;
                }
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
                        rows.push(std::mem::take(&mut row));
                    }
                    break;
                }
                SeqStop::Amp if function == "cases" => {
                    self.bump();
                    after_alignment = true;
                }
                SeqStop::End => {
                    if self.partial {
                        self.mark(
                            "unclosed_call",
                            format!("unclosed function call {function:?} before end of input"),
                            open_pos,
                            self.limit,
                        );
                        incomplete = true;
                        break;
                    }
                    return Err(self.unclosed_call(open_pos));
                }
                SeqStop::Amp | SeqStop::Char(_) | SeqStop::Linebreak => {
                    return Err(self.unexpected_token(
                        self.pos,
                        self.tail().chars().next().unwrap_or('?').to_string(),
                    ));
                }
            }
        }
        if function != "vec" && !row.is_empty() {
            rows.push(std::mem::take(&mut row));
        }
        if !positional_seen || rows.is_empty() || rows.iter().all(Vec::is_empty) {
            if self.partial && incomplete {
                let empty = self.row(Vec::new(), self.pos, self.pos);
                rows = vec![vec![empty]];
            } else {
                return Err(self.missing_operand(
                    function,
                    SourceSpan {
                        start,
                        end: self.pos,
                    },
                ));
            }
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
        let augment = match augment {
            None => None,
            Some(value) => {
                let columns = max_columns as i64;
                if value.unsigned_abs() as i64 > columns {
                    return Err(self.invalid_option(
                        function,
                        "augment",
                        start,
                        self.pos,
                        json!(value),
                    ));
                }
                let boundary = if value > 0 {
                    value
                } else {
                    columns + value + 1
                };
                Some(boundary.max(1) as u32)
            }
        };
        let row_gap = row_gap.or(gap);
        let column_gap = column_gap.or(gap);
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
        let cases_brace = function == "cases"
            && delimiter_left == Some('{')
            && (delimiter_right == Some('}') || incomplete);
        let delimiter_right = if incomplete { None } else { delimiter_right };
        let (kind, columns, reverse_direction) = if function == "cases" {
            let (left, right) = if reverse {
                (None, delimiter_right)
            } else {
                (delimiter_left, None)
            };
            if cases_brace {
                (GridKind::Cases { display: false }, Vec::new(), reverse)
            } else {
                (
                    GridKind::Matrix { left, right },
                    vec![Alignment::Left; max_columns],
                    false,
                )
            }
        } else {
            let columns = if align_explicit && align != Alignment::Center {
                vec![align; max_columns]
            } else {
                Vec::new()
            };
            (
                GridKind::Matrix {
                    left: delimiter_left,
                    right: delimiter_right,
                },
                columns,
                false,
            )
        };
        let end = self.pos;
        let mut node = self.node(
            NodeKind::Grid {
                kind,
                columns,
                rows,
                augment,
            },
            SourceSpan { start, end },
        );
        node.presentation.row_gap = row_gap;
        node.presentation.column_gap = column_gap;
        if reverse_direction {
            node.presentation.reverse = Some(true);
        }
        Ok(node)
    }

    fn build_call(
        &mut self,
        function: &str,
        args: Vec<Argument>,
        call_span: SourceSpan,
        incomplete: bool,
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
        if incomplete {
            let minimum = min_call_args(function);
            while positional.len() < minimum {
                let pos = call_span.end.min(self.source.len());
                let empty = self.row(Vec::new(), pos, pos);
                positional.push((
                    ArgValue::Expr(empty),
                    SourceSpan {
                        start: pos,
                        end: pos,
                    },
                ));
            }
        }
        if let Some(first) = named.first()
            && named
                .iter()
                .enumerate()
                .any(|(index, candidate)| index > 0 && candidate.0 == first.0)
        {
            return Err(self.invalid_option(
                function,
                &first.0,
                first.2.start,
                first.2.end,
                json!("duplicate"),
            ));
        }
        let named_value = |key: &str| -> Option<&(String, ArgValue, SourceSpan)> {
            named.iter().find(|(name, _, _)| name == key)
        };
        if function != "binom" {
            let template_id = self
                .registry
                .resolve_binding(InputFormat::TypstMath, function)
                .and_then(|resolved| match resolved.target {
                    ExtensionTarget::Template { id } => Some(id.clone()),
                    _ => None,
                });
            if let Some(template_id) = template_id {
                let mut arguments = Vec::with_capacity(positional.len());
                for (value, span) in positional {
                    arguments.push(self.take_expr(value, span, function)?);
                }
                let next_id = &mut self.next_id;
                let mut node = self
                    .registry
                    .lower_template_with_span(
                        &template_id,
                        arguments,
                        Some(call_span),
                        self.limits,
                        next_id,
                    )
                    .map_err(|error| error.with_format(InputFormat::TypstMath))?
                    .ok_or_else(|| {
                        self.error_span(
                            "typst_syntax",
                            format!("missing template {template_id:?}"),
                            call_span.start,
                            call_span.end,
                        )
                    })?;
                if incomplete {
                    strip_fenced_right(&mut node);
                }
                return Ok(node);
            }
        }
        if incomplete && positional.is_empty() && matches!(function, "mat" | "vec" | "cases") {
            return Ok(self.empty_row());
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
                if let Some((_, value, span)) = named_value("style") {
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
                let mut node = self.node(
                    NodeKind::Fraction {
                        numerator: Box::new(numerator),
                        denominator: Box::new(denominator),
                    },
                    call_span,
                );
                node.presentation.bar = Some(true);
                Ok(node)
            }
            "binom" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (upper_value, upper_span) = self.next_arg(&mut iter, function, call_span)?;
                let (lower_value, lower_span) = self.next_arg(&mut iter, function, call_span)?;
                let numerator = self.take_expr(upper_value, upper_span, function)?;
                let denominator = self.take_expr(lower_value, lower_span, function)?;
                let next_id = &mut self.next_id;
                let mut node = self
                    .registry
                    .lower_template_with_span(
                        "binom",
                        vec![numerator, denominator],
                        Some(call_span),
                        self.limits,
                        next_id,
                    )
                    .map_err(|error| error.with_format(InputFormat::TypstMath))?
                    .ok_or_else(|| {
                        self.error_span(
                            "typst_syntax",
                            "missing binom template",
                            call_span.start,
                            call_span.end,
                        )
                    })?;
                if incomplete {
                    strip_fenced_right(&mut node);
                }
                Ok(node)
            }
            "lr" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let size = self.named_relative_factor(function, &named, "size")?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let arg = self.take_expr(value, span, function)?;
                let fallback = arg.clone();
                match self.build_lr(arg, size, call_span) {
                    Ok(node) => Ok(node),
                    Err(_) if incomplete => Ok(fallback),
                    Err(error) => Err(error),
                }
            }
            "abs" | "norm" | "floor" | "ceil" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let size = self.named_relative_factor(function, &named, "size")?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let body = self.take_expr(value, span, function)?;
                let (left, right) = match function {
                    "abs" => ('|', '|'),
                    "norm" => ('‖', '‖'),
                    "floor" => ('⌊', '⌋'),
                    _ => ('⌈', '⌉'),
                };
                let delimiter_size = size.map(DelimiterSize::Relative);
                let mut node = self.node(
                    NodeKind::Fenced {
                        left: DelimiterSpec::new(Some(left)),
                        body: Box::new(body),
                        right: DelimiterSpec::new(if incomplete { None } else { Some(right) }),
                        middle: Vec::new(),
                    },
                    call_span,
                );
                node.presentation.delimiter_size = delimiter_size;
                Ok(node)
            }
            "hat" | "tilde" | "grave" | "acute" | "macron" | "breve" | "caron" | "diaer"
            | "dot" | "dot.double" | "dot.triple" | "arrow" | "arrow.l" | "arrow.l.r"
            | "underline" | "overline" | "overbracket" | "underbracket" | "overparen"
            | "underparen" | "overshell" | "undershell" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let base = self.take_expr(value, span, function)?;
                let accent = accent_spec_from_name(function)
                    .unwrap_or_else(|| accent_spec_from_char('\u{0302}'));
                let scale = self.named_relative_factor(function, &named, "size")?;
                self.check_dotless_option(function, &named)?;
                let mut node = self.node(
                    NodeKind::Accent {
                        base: Box::new(base),
                        accent,
                    },
                    call_span,
                );
                node.presentation.accent_scale = scale;
                Ok(node)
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
                let mut length_percent = None;
                let mut length_em = None;
                let mut inverted = false;
                let mut cross = false;
                let mut angle = None;
                let mut stroke_width = None;
                let mut stroke_color = None;
                for (name, value, span) in &named {
                    match (name.as_str(), value) {
                        ("length", ArgValue::Relative { percent, em }) => {
                            if !(percent.is_finite() && em.is_finite())
                                || percent < &0.0
                                || em < &0.0
                                || (percent == &0.0 && em == &0.0)
                            {
                                return Err(self.invalid_option(
                                    function,
                                    "length",
                                    span.start,
                                    span.end,
                                    arg_value_label(value),
                                ));
                            }
                            length_percent = Some(*percent);
                            length_em = Some(*em);
                        }
                        ("inverted", ArgValue::Bool(value)) => inverted = *value,
                        ("cross", ArgValue::Bool(value)) => cross = *value,
                        ("angle", ArgValue::Angle(degrees)) => {
                            if !(degrees.is_finite() && degrees.abs() <= 360.0) {
                                return Err(self.invalid_option(
                                    function,
                                    "angle",
                                    span.start,
                                    span.end,
                                    arg_value_label(value),
                                ));
                            }
                            angle = Some(*degrees);
                        }
                        ("stroke", ArgValue::Color(color)) => stroke_color = Some(*color),
                        ("stroke", ArgValue::String(text)) => {
                            let Some(color) = parse_color_literal(text) else {
                                return Err(self.invalid_option(
                                    function,
                                    "stroke",
                                    span.start,
                                    span.end,
                                    arg_value_label(value),
                                ));
                            };
                            stroke_color = Some(color);
                        }
                        ("stroke", ArgValue::Relative { percent, em }) => {
                            let width = em + percent / 100.0;
                            if !(width.is_finite() && width > 0.0 && width <= 4.0) {
                                return Err(self.invalid_option(
                                    function,
                                    "stroke",
                                    span.start,
                                    span.end,
                                    arg_value_label(value),
                                ));
                            }
                            stroke_width = Some(width);
                        }
                        (_, other) => {
                            return Err(self.invalid_option(
                                function,
                                name,
                                span.start,
                                span.end,
                                arg_value_label(other),
                            ));
                        }
                    }
                }
                let mut node = self.node(
                    NodeKind::Strike {
                        body: Box::new(body),
                        kind: mathwright_ir::StrikeKind::Single,
                    },
                    call_span,
                );
                node.presentation.length_percent = length_percent;
                node.presentation.length_em = length_em;
                node.presentation.inverted = inverted.then_some(true);
                node.presentation.cross = cross.then_some(true);
                node.presentation.angle = angle;
                node.presentation.stroke_width = stroke_width;
                node.presentation.stroke_color = stroke_color;
                Ok(node)
            }
            "class" => {
                self.require_args(function, &positional, 2, 2, call_span)?;
                let mut iter = positional.into_iter();
                let (role_value, role_span) = self.next_arg(&mut iter, function, call_span)?;
                let mapped = match role_value {
                    ArgValue::String(text) => {
                        let Some(mapped) = class_role_from_name(&text) else {
                            return Err(self.unsupported_construct(
                                "class role",
                                SourceSpan {
                                    start: call_span.start,
                                    end: role_span.end,
                                },
                            ));
                        };
                        mapped
                    }
                    ArgValue::StringPrefix(text) => {
                        const ROLES: &[&str] = &[
                            "normal",
                            "punctuation",
                            "opening",
                            "closing",
                            "fence",
                            "relation",
                            "binary",
                        ];
                        ROLES
                            .iter()
                            .find(|name| name.starts_with(&text))
                            .and_then(|name| class_role_from_name(name))
                            .unwrap_or(MathRole::Ordinary)
                    }
                    other => {
                        if incomplete {
                            return Ok(self.empty_row());
                        }
                        return Err(self.invalid_option(
                            function,
                            "role",
                            role_span.start,
                            role_span.end,
                            arg_value_label(&other),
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
                if let Some((_, value, span)) = named_value("limits") {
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
                    ArgValue::String(text) | ArgValue::StringPrefix(text) => text,
                    _ => {
                        if incomplete {
                            return Ok(self.empty_row());
                        }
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
                let mut cramped = false;
                if let Some((_, value, span)) = named_value("cramped") {
                    match value {
                        ArgValue::Bool(value) => cramped = *value,
                        other => {
                            return Err(self.invalid_option(
                                function,
                                "cramped",
                                span.start,
                                span.end,
                                arg_value_label(other),
                            ));
                        }
                    }
                }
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
                        cramped,
                    },
                    call_span,
                ))
            }
            "upright" | "italic" | "bold" | "serif" | "sans" | "frak" | "mono" | "bb" | "cal"
            | "scr" => {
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
                    "cal" => MathVariant::Calligraphic,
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
            "attach" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (base_value, base_span) = self.next_arg(&mut iter, function, call_span)?;
                let base = self.take_expr(base_value, base_span, function)?;
                let mut attachments: std::collections::BTreeMap<String, IrNode> =
                    std::collections::BTreeMap::new();
                for (name, value, span) in named {
                    if matches!(value, ArgValue::None) {
                        continue;
                    }
                    let node = self.take_expr(value, span, &name)?;
                    attachments.insert(name, node);
                }
                if attachments.is_empty() {
                    if incomplete {
                        return Ok(base);
                    }
                    return Err(self.missing_operand(
                        "attach",
                        SourceSpan {
                            start: call_span.start,
                            end: call_span.end,
                        },
                    ));
                }
                let take =
                    |key: &str,
                     map: &mut std::collections::BTreeMap<String, IrNode>|
                     -> Option<Box<IrNode>> { map.remove(key).map(Box::new) };
                Ok(self.node(
                    NodeKind::Attach {
                        base: Box::new(base),
                        top: take("t", &mut attachments),
                        bottom: take("b", &mut attachments),
                        top_left: take("tl", &mut attachments),
                        bottom_left: take("bl", &mut attachments),
                        top_right: take("tr", &mut attachments),
                        bottom_right: take("br", &mut attachments),
                    },
                    call_span,
                ))
            }
            "stretch" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let glyph = match &value {
                    ArgValue::String(text) | ArgValue::StringPrefix(text) => {
                        let mut chars = text.chars();
                        match (chars.next(), chars.next()) {
                            (Some(ch), None) => ch,
                            _ => {
                                if incomplete {
                                    return Ok(self.empty_row());
                                }
                                return Err(
                                    self.unsupported_construct("stretch of non-single glyph", span)
                                );
                            }
                        }
                    }
                    ArgValue::Expr(node) => match extract_single_glyph(node) {
                        Some(ch) => ch,
                        None => {
                            if incomplete {
                                return Ok(self.empty_row());
                            }
                            return Err(
                                self.unsupported_construct("stretch of composite expression", span)
                            );
                        }
                    },
                    other => {
                        if incomplete {
                            return Ok(self.empty_row());
                        }
                        return Err(self.invalid_option(
                            function,
                            "body",
                            span.start,
                            span.end,
                            arg_value_label(other),
                        ));
                    }
                };
                let scale = self
                    .named_relative_factor(function, &named, "size")?
                    .unwrap_or(1.0);
                let horizontal = stretch_is_horizontal(glyph);
                let role = symbol_role_for_char(glyph, self.registry);
                let mut node = self.node(NodeKind::Delimiter { glyph, role }, call_span);
                node.presentation.size = Some(scale);
                node.presentation.horizontal = Some(horizontal);
                Ok(node)
            }
            "mid" => {
                self.require_args(function, &positional, 1, 1, call_span)?;
                let mut iter = positional.into_iter();
                let (value, span) = self.next_arg(&mut iter, function, call_span)?;
                let glyph = match &value {
                    ArgValue::String(text) | ArgValue::StringPrefix(text) => {
                        let mut chars = text.chars();
                        match (chars.next(), chars.next()) {
                            (Some(ch), None) => ch,
                            _ => {
                                if incomplete {
                                    return Ok(self.empty_row());
                                }
                                return Err(self
                                    .unsupported_construct("mid with non-single delimiter", span));
                            }
                        }
                    }
                    ArgValue::Expr(node) => match extract_single_glyph(node) {
                        Some(ch) => ch,
                        None => {
                            if incomplete {
                                return Ok(self.empty_row());
                            }
                            return Err(
                                self.unsupported_construct("mid with composite content", span)
                            );
                        }
                    },
                    other => {
                        if incomplete {
                            return Ok(self.empty_row());
                        }
                        return Err(self.invalid_option(
                            function,
                            "body",
                            span.start,
                            span.end,
                            arg_value_label(other),
                        ));
                    }
                };
                Ok(self.node(NodeKind::Middle { glyph }, call_span))
            }
            _ => Err(self.unknown_function(function, call_span)),
        }
    }

    fn named_relative_factor(
        &self,
        function: &str,
        named: &[(String, ArgValue, SourceSpan)],
        key: &str,
    ) -> Result<Option<f64>, InputError> {
        for (name, value, span) in named {
            if name == key {
                let Some(factor) = relative_factor(value) else {
                    return Err(self.invalid_option(
                        function,
                        key,
                        span.start,
                        span.end,
                        arg_value_label(value),
                    ));
                };
                if !(factor.is_finite() && factor > 0.0 && factor <= 8.0) {
                    return Err(self.invalid_option(
                        function,
                        key,
                        span.start,
                        span.end,
                        arg_value_label(value),
                    ));
                }
                return Ok(Some(factor));
            }
        }
        Ok(None)
    }

    fn check_dotless_option(
        &self,
        function: &str,
        named: &[(String, ArgValue, SourceSpan)],
    ) -> Result<(), InputError> {
        for (name, value, span) in named {
            if name == "dotless" {
                match value {
                    ArgValue::Bool(false) => {}
                    ArgValue::Bool(true) => {
                        return Err(self.unsupported_construct("accent dotless", *span));
                    }
                    other => {
                        return Err(self.invalid_option(
                            function,
                            "dotless",
                            span.start,
                            span.end,
                            arg_value_label(other),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn build_lr(
        &mut self,
        node: IrNode,
        size: Option<f64>,
        call_span: SourceSpan,
    ) -> Result<IrNode, InputError> {
        let span = node.span.unwrap_or(call_span);
        let auto_size = matches!(
            node.presentation
                .delimiter_size
                .unwrap_or(DelimiterSize::Auto),
            DelimiterSize::Auto
        );
        let size = size.map(DelimiterSize::Relative);
        match node.kind {
            NodeKind::Fenced {
                left, body, right, ..
            } if left.glyph.is_some() && right.glyph.is_some() && auto_size => {
                let mut built = self.node(
                    NodeKind::Fenced {
                        left: DelimiterSpec::new(left.glyph),
                        body,
                        right: DelimiterSpec::new(right.glyph),
                        middle: Vec::new(),
                    },
                    call_span,
                );
                built.presentation.delimiter_size = size;
                Ok(built)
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
                let mut built = self.node(
                    NodeKind::Fenced {
                        left: DelimiterSpec::new(Some('|')),
                        body: Box::new(body),
                        right: DelimiterSpec::new(Some('|')),
                        middle: Vec::new(),
                    },
                    call_span,
                );
                built.presentation.delimiter_size = size;
                Ok(built)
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
            ArgValue::String(text) | ArgValue::StringPrefix(text) => {
                Ok(self.node(NodeKind::Text { text }, span))
            }
            ArgValue::None => Err(self.unsupported_construct("bare #none", span)),
            ArgValue::Bool(_)
            | ArgValue::Alignment(_)
            | ArgValue::StringPair(..)
            | ArgValue::Integer(_)
            | ArgValue::Relative { .. }
            | ArgValue::Angle(_)
            | ArgValue::Color(_) => Err(self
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

fn grid_options(function: &str) -> &'static [&'static str] {
    match function {
        "mat" => &["delim", "align", "augment", "gap", "row-gap", "column-gap"],
        "vec" => &["delim", "align", "gap"],
        "cases" => &["delim", "reverse", "gap"],
        _ => &[],
    }
}

fn split_relative_number(text: &str) -> (&str, &str) {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    if matches!(bytes.first(), Some(b'+' | b'-')) {
        index = 1;
    }
    while bytes.get(index).is_some_and(u8::is_ascii_digit) {
        index += 1;
    }
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
    }
    text.split_at(index)
}

fn min_call_args(function: &str) -> usize {
    match function {
        "root" | "frac" | "binom" | "class" => 2,
        "sqrt" | "lr" | "abs" | "norm" | "floor" | "ceil" | "stretch" | "mid" | "attach"
        | "cancel" | "op" | "limits" | "scripts" | "display" | "inline" | "script" | "sscript"
        | "upright" | "italic" | "bold" | "serif" | "sans" | "frak" | "mono" | "bb" | "cal"
        | "scr" | "underbrace" | "overbrace" | "hat" | "tilde" | "grave" | "acute" | "macron"
        | "breve" | "caron" | "diaer" | "dot" | "dot.double" | "dot.triple" | "arrow"
        | "arrow.l" | "arrow.l.r" | "underline" | "overline" | "overbracket" | "underbracket"
        | "overparen" | "underparen" | "overshell" | "undershell" => 1,
        _ => 0,
    }
}

fn strip_fenced_right(node: &mut IrNode) {
    if let NodeKind::Fenced { right, .. } = &mut node.kind {
        *right = DelimiterSpec::new(None);
    }
}

fn is_known_name_prefix(prefix: &str) -> bool {
    let matches = |name: &&str| name.len() > prefix.len() && name.starts_with(prefix);
    FUNCTIONS.iter().any(&matches)
        || SPACES.iter().any(|(name, _)| matches(name))
        || LARGE_OPERATORS.iter().any(|(name, _, _)| matches(name))
        || OPERATOR_NAMES.iter().any(|(name, _)| matches(name))
        || GREEK.iter().any(|(name, _)| matches(name))
        || SYMBOLS.iter().any(|(name, _, _)| matches(name))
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

fn relative_factor(value: &ArgValue) -> Option<f64> {
    match value {
        ArgValue::Relative { percent, em } => {
            let factor = percent / 100.0 + em;
            factor.is_finite().then_some(factor)
        }
        _ => None,
    }
}

fn relative_em(value: &ArgValue) -> Option<f64> {
    match value {
        ArgValue::Relative { percent, em } => {
            let em = percent / 100.0 + em;
            em.is_finite().then_some(em)
        }
        _ => None,
    }
}

fn accent_spec_from_name(name: &str) -> Option<AccentSpec> {
    let spec = match name {
        "grave" => AccentSpec::Above('\u{0300}'),
        "acute" => AccentSpec::Above('\u{0301}'),
        "hat" => AccentSpec::Above('\u{0302}'),
        "tilde" => AccentSpec::Above('\u{0303}'),
        "macron" => AccentSpec::Above('\u{0304}'),
        "dash" => AccentSpec::Overline,
        "breve" => AccentSpec::Above('\u{0306}'),
        "dot" => AccentSpec::Dots { count: 1 },
        "dot.double" => AccentSpec::Dots { count: 2 },
        "diaer" => AccentSpec::Above('\u{0308}'),
        "dot.triple" => AccentSpec::Dots { count: 3 },
        "circle" => AccentSpec::Above('\u{2218}'),
        "acute.double" => AccentSpec::Above('\u{030B}'),
        "caron" => AccentSpec::Above('\u{030C}'),
        "arrow" => AccentSpec::ArrowAbove,
        "arrow.r" | "->" => AccentSpec::ArrowAbove,
        "arrow.l" | "<-" => AccentSpec::StretchAbove('\u{2190}'),
        "arrow.l.r" | "<->" => AccentSpec::StretchAbove('\u{2194}'),
        "harpoon" => AccentSpec::Above('\u{20D1}'),
        "harpoon.lt" => AccentSpec::Above('\u{20D0}'),
        "underline" => AccentSpec::Underline,
        "overline" => AccentSpec::Overline,
        "overbrace" => AccentSpec::StretchAbove('\u{23DE}'),
        "underbrace" => AccentSpec::StretchBelow('\u{23DF}'),
        "overbracket" => AccentSpec::StretchAbove('\u{23B4}'),
        "underbracket" => AccentSpec::StretchBelow('\u{23B5}'),
        "overparen" => AccentSpec::StretchAbove('\u{23DC}'),
        "underparen" => AccentSpec::StretchBelow('\u{23DD}'),
        "overshell" => AccentSpec::StretchAbove('\u{23E0}'),
        "undershell" => AccentSpec::StretchBelow('\u{23E1}'),
        _ => return None,
    };
    Some(spec)
}

fn class_role_from_name(name: &str) -> Option<MathRole> {
    match name {
        "normal" => Some(MathRole::Ordinary),
        "punctuation" => Some(MathRole::Punctuation),
        "opening" => Some(MathRole::Opening),
        "closing" => Some(MathRole::Closing),
        "fence" => Some(MathRole::Fence),
        "relation" => Some(MathRole::Relation),
        "binary" => Some(MathRole::Binary),
        _ => None,
    }
}

fn accent_spec_from_char(ch: char) -> AccentSpec {
    match ch {
        '`' | '\u{0300}' => AccentSpec::Above('\u{0300}'),
        '\u{00B4}' | '\u{0301}' => AccentSpec::Above('\u{0301}'),
        '^' | '\u{0302}' => AccentSpec::Above('\u{0302}'),
        '~' | '\u{0303}' => AccentSpec::Above('\u{0303}'),
        '\u{0304}' => AccentSpec::Above('\u{0304}'),
        '-' => AccentSpec::Overline,
        '\u{0306}' => AccentSpec::Above('\u{0306}'),
        '\u{030C}' => AccentSpec::Above('\u{030C}'),
        '\u{0308}' => AccentSpec::Above('\u{0308}'),
        '\u{030B}' => AccentSpec::Above('\u{030B}'),
        '\u{20D7}' | '\u{2192}' => AccentSpec::ArrowAbove,
        '\u{2190}' => AccentSpec::StretchAbove('\u{2190}'),
        '\u{2194}' => AccentSpec::StretchAbove('\u{2194}'),
        '\u{2218}' => AccentSpec::Above('\u{2218}'),
        '_' => AccentSpec::Underline,
        '\u{23B4}' => AccentSpec::StretchAbove('\u{23B4}'),
        '\u{23B5}' => AccentSpec::StretchBelow('\u{23B5}'),
        '\u{23DC}' => AccentSpec::StretchAbove('\u{23DC}'),
        '\u{23DD}' => AccentSpec::StretchBelow('\u{23DD}'),
        '\u{23E0}' => AccentSpec::StretchAbove('\u{23E0}'),
        '\u{23E1}' => AccentSpec::StretchBelow('\u{23E1}'),
        '\u{23DE}' => AccentSpec::StretchAbove('\u{23DE}'),
        '\u{23DF}' => AccentSpec::StretchBelow('\u{23DF}'),
        other => AccentSpec::Above(other),
    }
}

fn extract_single_glyph(node: &IrNode) -> Option<char> {
    match &node.kind {
        NodeKind::Row { children } if children.len() == 1 => extract_single_glyph(&children[0]),
        NodeKind::Operator { symbol, .. } => {
            let mut chars = symbol.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) => Some(ch),
                _ => None,
            }
        }
        NodeKind::LargeOperator { symbol, .. } => Some(*symbol),
        NodeKind::Identifier { text, .. } => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) => Some(ch),
                _ => None,
            }
        }
        NodeKind::Delimiter { glyph, .. } | NodeKind::Middle { glyph } => Some(*glyph),
        NodeKind::Text { text, .. } | NodeKind::Number { text, .. } => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) => Some(ch),
                _ => None,
            }
        }
        _ => None,
    }
}

fn stretch_is_horizontal(glyph: char) -> bool {
    !matches!(
        glyph,
        '(' | ')'
            | '['
            | ']'
            | '{'
            | '}'
            | '|'
            | '‖'
            | '⌊'
            | '⌋'
            | '⌈'
            | '⌉'
            | '/'
            | '\\'
            | '⟨'
            | '⟩'
            | '∑'
            | '∏'
            | '⋃'
            | '⋂'
            | '∫'
            | '∬'
            | '∭'
            | '∮'
    )
}

fn symbol_role_for_char(ch: char, registry: &ExtensionRegistry) -> MathRole {
    if let Some(role) = delimiter_role(ch) {
        return role;
    }
    let mut symbol_name = [0u8; 4];
    if let Some(symbol) =
        registry.resolve_symbol(InputFormat::TypstMath, ch.encode_utf8(&mut symbol_name))
    {
        return symbol.role;
    }
    match ch {
        '=' | '<' | '>' | '≤' | '≥' | '≠' | '≈' | '≡' | '∼' | '∈' | '∉' | '⊂' | '⊆' | '⊃' | '⊇'
        | '→' | '←' | '↑' | '↓' | '⇒' | '⇔' | '↔' | '⟶' | '↦' | '⟹' | '⟺' | '⇀' | '↼' => {
            MathRole::Relation
        }
        '+' | '−' | '-' | '×' | '÷' | '·' | '∗' | '∪' | '∩' | '±' | '∓' => {
            MathRole::Binary
        }
        '∑' | '∏' | '∫' | '∬' | '∭' | '∮' | '⋃' | '⋂' => MathRole::Operator,
        _ => MathRole::Ordinary,
    }
}

fn arg_value_label(value: &ArgValue) -> Value {
    match value {
        ArgValue::Expr(_) => json!("expression"),
        ArgValue::String(text) | ArgValue::StringPrefix(text) => json!(text),
        ArgValue::Bool(value) => json!(value),
        ArgValue::None => json!("none"),
        ArgValue::Alignment(value) => json!(match value {
            Alignment::Left => "left",
            Alignment::Center => "center",
            Alignment::Right => "right",
        }),
        ArgValue::StringPair(left, right) => json!([left, right]),
        ArgValue::Integer(value) => json!(value),
        ArgValue::Relative { percent, em } => {
            json!({ "percent": percent, "em": em })
        }
        ArgValue::Angle(degrees) => json!({ "degrees": degrees }),
        ArgValue::Color(color) => json!(color),
    }
}

fn parse_named_color(name: &str) -> Option<IrColor> {
    match name.to_ascii_lowercase().as_str() {
        "black" => Some(IrColor::rgb(0, 0, 0)),
        "white" => Some(IrColor::rgb(255, 255, 255)),
        "red" => Some(IrColor::rgb(255, 0, 0)),
        "green" => Some(IrColor::rgb(0, 128, 0)),
        "blue" => Some(IrColor::rgb(0, 0, 255)),
        "yellow" => Some(IrColor::rgb(255, 255, 0)),
        "orange" => Some(IrColor::rgb(255, 165, 0)),
        "purple" => Some(IrColor::rgb(128, 0, 128)),
        "gray" | "grey" => Some(IrColor::rgb(128, 128, 128)),
        "teal" => Some(IrColor::rgb(0, 128, 128)),
        "cyan" => Some(IrColor::rgb(0, 255, 255)),
        "magenta" => Some(IrColor::rgb(255, 0, 255)),
        _ => None,
    }
}

fn parse_color_literal(text: &str) -> Option<IrColor> {
    parse_named_color(text.trim()).or_else(|| IrColor::parse_hex(text.trim()))
}
