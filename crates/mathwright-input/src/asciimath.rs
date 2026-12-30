//! AsciiMath input frontend.
//!
//! The frontend parses a practical MathJax/ASCIIMathML-compatible subset directly into the canonical Math IR without executing JavaScript or HTML.

use mathwright_ir::{
    AccentSpec, DelimiterSpec, GridKind, IrColor, IrNode, MathIrDocument, MathRole, MathVariant,
    NodeId, NodeKind, SourceSpan,
};
use serde_json::json;

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::extension::{ExtensionRegistry, builtin_registry};
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the supported AsciiMath subset.
pub use mathwright_contract::ASCIIMATH_INPUT_VERSION;

const SUPPORTED: &[&str] = &[
    "MathJax and ASCIIMathML core linear notation",
    "identifiers, numbers, Greek names and common constant symbols",
    "fractions with / and frac(a)(b), radicals with sqrt(x) and root(n)(x)",
    "scripts with _ and ^, numbers as script units and primes",
    "sum, prod, int, iint, iiint and oint with limits",
    "standard function names and upright utility operators such as lim and max",
    "ASCII relation aliases such as <=, >=, !=, ->, =>, <=> and in",
    "parentheses, brackets, braces, angle brackets and |...| or ||...|| fences",
    "matrices [[a,b],[c,d]], ((a,b),(c,d)), column vectors and vertical bar augmentation",
    "text(...), quoted text, accents, braces, cancel, color(name)(x) and font commands",
];

const UNSUPPORTED: &[&str] = &[
    "TeX control sequences and backslash commands",
    "TeX preambles, macro definitions, packages and environments",
    "HTML or JavaScript expressions inside formulas",
    "MathJax style helpers id() and class()",
    "CSS color expressions beyond named colors and #RGB/#RRGGBB/#RRGGBBAA hex literals",
    "unknown characters and unbalanced delimiters",
];

const LOSS_CODES: &[&str] = &["identifier_split"];

/// AsciiMath subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct AsciiMathFrontend;

/// Returns whether a character is a supported Greek letter.
pub fn is_greek_character(ch: char) -> bool {
    ('\u{0370}'..='\u{03FF}').contains(&ch) && ch.is_alphabetic()
}

impl AsciiMathFrontend {
    /// Parses AsciiMath text into canonical Math IR.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        Self::parse_text_with_registry(text, options, limits, builtin_registry())
    }

    /// Parses AsciiMath text using an explicit extension registry snapshot.
    fn parse_text_with_registry(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        registry: &ExtensionRegistry,
    ) -> Result<ParsedInput, InputError> {
        limits
            .check_input_bytes(text.len())
            .map_err(|error| error.with_format(InputFormat::AsciiMath))?;
        let mut parser = Parser {
            source: text,
            pos: 0,
            next_id: 0,
            losses: Vec::new(),
            limits,
            registry,
        };
        let children = parser.parse_sequence(&[], 0)?;
        parser.skip_spaces();
        if parser.pos < text.len() {
            let ch = parser.peek().unwrap_or('?');
            return Err(parser.error_at(
                "asciimath_unexpected_token",
                format!("unexpected token {ch:?}"),
                parser.pos,
                parser.pos + ch.len_utf8(),
            ));
        }
        let root = parser.row(children, 0, text.len());
        let losses = std::mem::take(&mut parser.losses);
        let mut document = MathIrDocument::new(root)
            .with_format(InputFormat::AsciiMath.as_str())
            .with_display(options.display);
        crate::contract::populate_source_map(&mut document, InputFormat::AsciiMath);
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::AsciiMath))?;
        document.validate().map_err(|error| {
            InputError::new("asciimath_ir_invalid", error.message())
                .with_format(InputFormat::AsciiMath)
                .with_span(SourceSpan {
                    start: 0,
                    end: text.len(),
                })
        })?;
        Ok(ParsedInput::from_document(
            InputFormat::AsciiMath,
            document,
            losses,
        ))
    }
}

impl Frontend for AsciiMathFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::AsciiMath
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::AsciiMath,
            profile: "MathJax/ASCIIMathML core subset",
            versions: &[ASCIIMATH_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown characters and unsupported constructs are errors with byte spans; unknown letter words split with identifier_split warnings",
            loss_codes: LOSS_CODES,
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
            .with_format(InputFormat::AsciiMath)
        })?;
        Self::parse_text(text, options, limits)
    }
}

const LARGE_OPERATORS: &[(&str, char, bool)] = &[
    ("sum", '∑', true),
    ("prod", '∏', true),
    ("coprod", '∐', true),
    ("int", '∫', false),
    ("iint", '∬', false),
    ("iiint", '∭', false),
    ("oint", '∮', false),
];

const OPERATOR_NAMES: &[(&str, &str, bool)] = &[
    ("arccos", "arccos", false),
    ("arcsin", "arcsin", false),
    ("arctan", "arctan", false),
    ("arg", "arg", false),
    ("cos", "cos", false),
    ("cosh", "cosh", false),
    ("cot", "cot", false),
    ("coth", "coth", false),
    ("csc", "csc", false),
    ("csch", "csch", false),
    ("deg", "deg", false),
    ("det", "det", true),
    ("dim", "dim", false),
    ("exp", "exp", false),
    ("gcd", "gcd", true),
    ("glb", "glb", true),
    ("hom", "hom", false),
    ("inf", "inf", true),
    ("ker", "ker", false),
    ("lcm", "lcm", true),
    ("lg", "lg", false),
    ("lim", "lim", true),
    ("liminf", "lim inf", true),
    ("limsup", "lim sup", true),
    ("ln", "ln", false),
    ("log", "log", false),
    ("lub", "lub", true),
    ("max", "max", true),
    ("min", "min", true),
    ("mod", "mod", false),
    ("Pr", "Pr", true),
    ("sec", "sec", false),
    ("sech", "sech", false),
    ("sin", "sin", false),
    ("sinc", "sinc", false),
    ("sinh", "sinh", false),
    ("tan", "tan", false),
    ("tanh", "tanh", false),
    ("tr", "tr", false),
];

const WORD_OPERATOR_NAMES: &[(&str, &str)] = &[("and", "and"), ("or", "or"), ("if", "if")];

const GREEK_WORDS: &[(&str, char)] = &[
    ("alpha", 'α'),
    ("beta", 'β'),
    ("chi", 'χ'),
    ("delta", 'δ'),
    ("Delta", 'Δ'),
    ("epsi", 'ε'),
    ("epsilon", 'ϵ'),
    ("varepsilon", 'ɛ'),
    ("eta", 'η'),
    ("gamma", 'γ'),
    ("Gamma", 'Γ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("Lambda", 'Λ'),
    ("lamda", 'λ'),
    ("Lamda", 'Λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("omega", 'ω'),
    ("Omega", 'Ω'),
    ("phi", 'ϕ'),
    ("varphi", 'φ'),
    ("Phi", 'Φ'),
    ("pi", 'π'),
    ("Pi", 'Π'),
    ("psi", 'ψ'),
    ("Psi", 'Ψ'),
    ("rho", 'ρ'),
    ("sigma", 'σ'),
    ("Sigma", 'Σ'),
    ("tau", 'τ'),
    ("theta", 'θ'),
    ("vartheta", 'ϑ'),
    ("Theta", 'Θ'),
    ("upsilon", 'υ'),
    ("Upsilon", 'Υ'),
    ("xi", 'ξ'),
    ("Xi", 'Ξ'),
    ("zeta", 'ζ'),
];

const WORD_SYMBOLS: &[(&str, &str, MathRole)] = &[
    ("oo", "∞", MathRole::Ordinary),
    ("del", "∂", MathRole::Ordinary),
    ("grad", "∇", MathRole::Ordinary),
    ("aleph", "ℵ", MathRole::Ordinary),
    ("CC", "ℂ", MathRole::Ordinary),
    ("NN", "ℕ", MathRole::Ordinary),
    ("QQ", "ℚ", MathRole::Ordinary),
    ("RR", "ℝ", MathRole::Ordinary),
    ("ZZ", "ℤ", MathRole::Ordinary),
    ("AA", "∀", MathRole::Ordinary),
    ("EE", "∃", MathRole::Ordinary),
    ("TT", "⊤", MathRole::Ordinary),
    ("not", "¬", MathRole::Ordinary),
    ("in", "∈", MathRole::Relation),
    ("sub", "⊂", MathRole::Relation),
    ("sup", "⊃", MathRole::Relation),
    ("sube", "⊆", MathRole::Relation),
    ("supe", "⊇", MathRole::Relation),
    ("prop", "∝", MathRole::Relation),
    ("lt", "<", MathRole::Relation),
    ("gt", ">", MathRole::Relation),
    ("uarr", "↑", MathRole::Relation),
    ("darr", "↓", MathRole::Relation),
    ("rarr", "→", MathRole::Relation),
    ("larr", "←", MathRole::Relation),
    ("harr", "↔", MathRole::Relation),
    ("rArr", "⇒", MathRole::Relation),
    ("lArr", "⇐", MathRole::Relation),
    ("hArr", "⇔", MathRole::Relation),
    ("to", "→", MathRole::Relation),
    ("frown", "⌢", MathRole::Ordinary),
    ("diamond", "⋄", MathRole::Ordinary),
    ("square", "□", MathRole::Ordinary),
    ("xx", "×", MathRole::Binary),
    ("ox", "⊗", MathRole::Binary),
    ("setminus", "∖", MathRole::Binary),
    ("nn", "∩", MathRole::Binary),
    ("uu", "∪", MathRole::Binary),
];

/// Symbol tokens with punctuation or mixed punctuation, in longest-first order.
const SYMBOL_TOKENS: &[(&str, &str, MathRole)] = &[
    ("|><|", "⋈", MathRole::Binary),
    ("_|_", "⊥", MathRole::Ordinary),
    ("<=>", "⇔", MathRole::Relation),
    ("|->", "↦", MathRole::Relation),
    ("->>", "↠", MathRole::Relation),
    (">->>", "⤖", MathRole::Relation),
    (">->", "↣", MathRole::Relation),
    ("|--", "⊢", MathRole::Relation),
    ("|==", "⊨", MathRole::Relation),
    ("|><", "⋉", MathRole::Binary),
    ("><|", "⋊", MathRole::Binary),
    ("-<=", "≼", MathRole::Relation),
    (">-=", "≽", MathRole::Relation),
    ("@@", "∘", MathRole::Binary),
    ("o+", "⊕", MathRole::Binary),
    ("o.", "⊙", MathRole::Binary),
    ("O/", "∅", MathRole::Ordinary),
    ("+-", "±", MathRole::Binary),
    ("-+", "∓", MathRole::Binary),
    ("-:", "÷", MathRole::Binary),
    ("-<", "≺", MathRole::Relation),
    (">-", "≻", MathRole::Relation),
    ("-=", "≡", MathRole::Relation),
    ("~=", "≅", MathRole::Relation),
    ("~~", "≈", MathRole::Relation),
    ("===", "≡", MathRole::Relation),
    ("***", "⋆", MathRole::Binary),
    ("**", "∗", MathRole::Binary),
    ("^^^", "⋀", MathRole::Operator),
    ("^^", "∧", MathRole::Binary),
    ("vvv", "⋁", MathRole::Operator),
    ("vv", "∨", MathRole::Binary),
    ("nnn", "⋂", MathRole::Operator),
    ("uuu", "⋃", MathRole::Operator),
    ("...", "⋯", MathRole::Ordinary),
    ("//", "/", MathRole::Binary),
    ("\\\\", "∖", MathRole::Binary),
    ("/_\\", "△", MathRole::Ordinary),
    ("/_", "∠", MathRole::Ordinary),
    ("|__", "⌊", MathRole::Ordinary),
    ("__|", "⌋", MathRole::Ordinary),
    ("|~", "⌈", MathRole::Ordinary),
    ("~|", "⌉", MathRole::Ordinary),
    (":.", "∴", MathRole::Relation),
    (":'", "∵", MathRole::Relation),
    (":=", ":=", MathRole::Relation),
    ("<=", "≤", MathRole::Relation),
    (">=", "≥", MathRole::Relation),
    ("lt=", "≤", MathRole::Relation),
    ("gt=", "≥", MathRole::Relation),
    ("!=", "≠", MathRole::Relation),
    ("!in", "∉", MathRole::Relation),
    ("->", "→", MathRole::Relation),
    ("<-", "←", MathRole::Relation),
    ("=>", "⇒", MathRole::Relation),
    ("~", "∼", MathRole::Relation),
    ("@", "∘", MathRole::Binary),
    ("*", "⋅", MathRole::Binary),
    ("+", "+", MathRole::Binary),
    ("-", "−", MathRole::Binary),
    ("=", "=", MathRole::Relation),
    ("<", "<", MathRole::Relation),
    (">", ">", MathRole::Relation),
];

const UNICODE_SYMBOLS: &[(char, MathRole)] = &[
    ('+', MathRole::Binary),
    ('−', MathRole::Binary),
    ('-', MathRole::Binary),
    ('*', MathRole::Binary),
    ('·', MathRole::Binary),
    ('⋅', MathRole::Binary),
    ('×', MathRole::Binary),
    ('÷', MathRole::Binary),
    ('±', MathRole::Binary),
    ('∓', MathRole::Binary),
    ('=', MathRole::Relation),
    ('<', MathRole::Relation),
    ('>', MathRole::Relation),
    ('≤', MathRole::Relation),
    ('≥', MathRole::Relation),
    ('≠', MathRole::Relation),
    ('≈', MathRole::Relation),
    ('≡', MathRole::Relation),
    ('∈', MathRole::Relation),
    ('∉', MathRole::Relation),
    ('⊂', MathRole::Relation),
    ('⊃', MathRole::Relation),
    ('⊆', MathRole::Relation),
    ('⊇', MathRole::Relation),
    ('→', MathRole::Relation),
    ('←', MathRole::Relation),
    ('↔', MathRole::Relation),
    ('⇒', MathRole::Relation),
    ('⇐', MathRole::Relation),
    ('⇔', MathRole::Relation),
    ('↦', MathRole::Relation),
    ('∞', MathRole::Ordinary),
    ('∂', MathRole::Ordinary),
    ('∇', MathRole::Ordinary),
    ('∀', MathRole::Ordinary),
    ('∃', MathRole::Ordinary),
    ('∅', MathRole::Ordinary),
    ('∠', MathRole::Ordinary),
    ('∴', MathRole::Ordinary),
    ('∵', MathRole::Ordinary),
    ('…', MathRole::Ordinary),
    ('⋯', MathRole::Ordinary),
    ('⋮', MathRole::Ordinary),
    ('⋱', MathRole::Ordinary),
    ('¬', MathRole::Ordinary),
    ('∑', MathRole::Operator),
    ('∏', MathRole::Operator),
    ('∫', MathRole::Operator),
    ('∬', MathRole::Operator),
    ('∭', MathRole::Operator),
    ('∮', MathRole::Operator),
    ('⋃', MathRole::Operator),
    ('⋂', MathRole::Operator),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StyleCommand {
    Bold,
    DoubleStruck,
    Calligraphic,
    Monospace,
    Fraktur,
    SansSerif,
}

impl StyleCommand {
    fn variant(self) -> MathVariant {
        match self {
            StyleCommand::Bold => MathVariant::Bold,
            StyleCommand::DoubleStruck => MathVariant::DoubleStruck,
            StyleCommand::Calligraphic => MathVariant::Calligraphic,
            StyleCommand::Monospace => MathVariant::Monospace,
            StyleCommand::Fraktur => MathVariant::Fraktur,
            StyleCommand::SansSerif => MathVariant::SansSerif,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum AccentCommand {
    Hat,
    Bar,
    Vec,
    Tilde,
    Dot,
    Ddot,
    Underline,
    OverArc,
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    next_id: NodeId,
    losses: Vec<Loss>,
    limits: &'a InputLimits,
    registry: &'a ExtensionRegistry,
}

impl<'a> Parser<'a> {
    fn tail(&self) -> &'a str {
        self.source.get(self.pos..).unwrap_or("")
    }

    fn peek(&self) -> Option<char> {
        self.tail().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn span(&self, start: usize, end: usize) -> SourceSpan {
        let limit = self.source.len();
        let start = start.min(limit);
        SourceSpan {
            start,
            end: end.min(limit).max(start),
        }
    }

    fn error_at(
        &self,
        code: &str,
        message: impl Into<String>,
        start: usize,
        end: usize,
    ) -> InputError {
        InputError::new(code, message)
            .with_span(self.span(start, end))
            .with_format(InputFormat::AsciiMath)
    }

    fn missing_operand(&self, construct: &str, start: usize, end: usize) -> InputError {
        self.error_at(
            "asciimath_missing_operand",
            format!("missing operand for {construct}"),
            start,
            end,
        )
        .with_details(json!({ "construct": construct }))
    }

    fn unexpected_here(&self, token: &str) -> InputError {
        let start = self.pos;
        self.error_at(
            "asciimath_unexpected_token",
            format!("unexpected token {token:?}"),
            start,
            start + token.len(),
        )
        .with_details(json!({ "token": token }))
    }

    fn unclosed(&self, open: &str, start: usize) -> InputError {
        self.error_at(
            "asciimath_unclosed",
            format!("unclosed delimiter {open:?}"),
            start,
            self.source.len(),
        )
        .with_details(json!({ "delimiter": open }))
    }

    fn unsupported(&self, construct: &str, start: usize, end: usize) -> InputError {
        self.error_at(
            "asciimath_unsupported",
            format!("unsupported AsciiMath construct: {construct}"),
            start,
            end,
        )
        .with_details(json!({ "construct": construct }))
    }

    fn node(&mut self, kind: NodeKind, span: SourceSpan) -> IrNode {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut node = IrNode::new(id, kind);
        node.span = Some(span);
        node
    }

    fn row(&mut self, children: Vec<IrNode>, start: usize, end: usize) -> IrNode {
        self.node(NodeKind::Row { children }, self.span(start, end))
    }

    fn collapse_row(&mut self, mut children: Vec<IrNode>, start: usize, end: usize) -> IrNode {
        if children.len() == 1
            && let Some(child) = children.pop()
        {
            return child;
        }
        self.row(children, start, end)
    }

    fn wrap_row(&mut self, node: IrNode, fallback: SourceSpan) -> IrNode {
        if matches!(&node.kind, NodeKind::Row { .. }) {
            return node;
        }
        let span = node.span.unwrap_or(fallback);
        self.row(vec![node], span.start, span.end)
    }

    fn strip_outer_fence(node: IrNode) -> IrNode {
        let mut node = node;
        match node.kind {
            NodeKind::Fenced {
                left,
                body,
                right,
                middle,
            } if middle.is_empty()
                && matches!(
                    (left.glyph, right.glyph),
                    (Some('('), Some(')'))
                        | (Some('['), Some(']'))
                        | (Some('{'), Some('}'))
                        | (None, None)
                ) =>
            {
                *body
            }
            other => {
                node.kind = other;
                node
            }
        }
    }

    fn loss(&mut self, kind: LossKind, code: &str, message: String, start: usize, end: usize) {
        self.losses
            .push(Loss::new(kind, code, message).with_span(self.span(start, end)));
    }

    fn at_stop(&self, stops: &[&str]) -> bool {
        let tail = self.tail();
        stops.iter().any(|stop| tail.starts_with(stop))
    }

    fn check_depth(&self, depth: u64) -> Result<(), InputError> {
        if depth > self.limits.max_depth {
            return Err(
                InputError::limit(InputLimitKind::Depth, self.limits.max_depth)
                    .with_format(InputFormat::AsciiMath),
            );
        }
        if depth > self.limits.max_recursion_depth {
            return Err(InputError::limit(
                InputLimitKind::RecursionDepth,
                self.limits.max_recursion_depth,
            )
            .with_format(InputFormat::AsciiMath));
        }
        Ok(())
    }

    fn parse_sequence(&mut self, stops: &[&str], depth: u64) -> Result<Vec<IrNode>, InputError> {
        self.check_depth(depth)?;
        let mut children = Vec::new();
        loop {
            self.skip_spaces();
            if self.pos >= self.source.len() || self.at_stop(stops) {
                break;
            }
            children.push(self.parse_term(stops, depth)?);
        }
        let nodes = crate::roles::settle_binaries(children, |role, body| {
            let span = body.span.unwrap_or(SourceSpan { start: 0, end: 0 });
            let id = self.next_id;
            self.next_id = self.next_id.saturating_add(1);
            let mut node = IrNode::new(
                id,
                NodeKind::RoleOverride {
                    role,
                    body: Box::new(body),
                },
            );
            node.span = Some(span);
            node
        });
        Ok(nodes)
    }

    fn parse_term(&mut self, stops: &[&str], depth: u64) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        let start = self.pos;
        let numerator = self.parse_scripted(stops, depth)?;
        self.skip_spaces();
        if self.at_stop(stops) || self.at_slash_symbol() {
            return Ok(numerator);
        }
        if self.peek() != Some('/') {
            return Ok(numerator);
        }
        let slash = self.pos;
        self.bump();
        self.skip_spaces();
        if self.peek().is_none()
            || self.at_stop(stops)
            || self.peek() == Some('/')
            || self.at_argument_stop()
        {
            return Err(self.missing_operand("fraction", slash, self.pos));
        }
        let denominator = if matches!(self.peek(), Some('+' | '-')) {
            let sign_start = self.pos;
            let sign = self.bump().unwrap_or('-');
            let symbol = if sign == '-' { "−" } else { "+" };
            let sign_end = self.pos;
            let sign_node = self.node(
                NodeKind::Operator {
                    symbol: symbol.to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Binary,
                },
                self.span(sign_start, sign_end),
            );
            let sign_node = self.node(
                NodeKind::RoleOverride {
                    role: MathRole::Ordinary,
                    body: Box::new(sign_node),
                },
                self.span(sign_start, sign_end),
            );
            self.skip_spaces();
            if self.peek().is_none() || self.at_argument_stop() {
                return Err(self.missing_operand("fraction", slash, self.pos));
            }
            let rhs = self.parse_scripted(stops, depth)?;
            let end = rhs.span.map_or(sign_end, |span| span.end);
            self.row(vec![sign_node, rhs], sign_start, end)
        } else {
            self.parse_scripted(stops, depth)?
        };
        self.skip_spaces();
        if self.peek() == Some('/') && !self.at_slash_symbol() && !self.at_stop(stops) {
            return Err(self.error_at(
                "asciimath_ambiguous",
                "chained '/' fractions require explicit parentheses",
                self.pos,
                self.pos + 1,
            ));
        }
        let end = self.pos;
        let numerator = Self::strip_outer_fence(numerator);
        let denominator = Self::strip_outer_fence(denominator);
        let num_span = self.span(start, slash);
        let den_span = self.span(slash + 1, end);
        let numerator = self.wrap_row(numerator, num_span);
        let denominator = self.wrap_row(denominator, den_span);
        let mut fraction = self.node(
            NodeKind::Fraction {
                numerator: Box::new(numerator),
                denominator: Box::new(denominator),
            },
            self.span(start, end),
        );
        fraction.presentation.bar = Some(true);
        Ok(fraction)
    }

    fn parse_scripted(&mut self, stops: &[&str], depth: u64) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        let base = self.parse_primary(depth)?;
        let base_span = base.span.unwrap_or(SourceSpan {
            start: self.pos,
            end: self.pos,
        });
        let base_start = base_span.start;
        let mut superscript: Option<Box<IrNode>> = None;
        let mut subscript: Option<Box<IrNode>> = None;
        loop {
            let save = self.pos;
            self.skip_spaces();
            if self.at_stop(stops) {
                self.pos = save;
                break;
            }
            let Some(ch) = self.peek() else {
                self.pos = save;
                break;
            };
            if self.at_script_symbol() {
                self.pos = save;
                break;
            }
            match ch {
                '^' => {
                    self.bump();
                    if superscript.is_some() {
                        return Err(self.error_at(
                            "asciimath_duplicate_script",
                            "double superscript",
                            self.pos.saturating_sub(1),
                            self.pos,
                        ));
                    }
                    let arg = self.parse_script_argument(depth + 1)?;
                    superscript = Some(Box::new(arg));
                }
                '_' => {
                    self.bump();
                    if subscript.is_some() {
                        return Err(self.error_at(
                            "asciimath_duplicate_script",
                            "double subscript",
                            self.pos.saturating_sub(1),
                            self.pos,
                        ));
                    }
                    let arg = self.parse_script_argument(depth + 1)?;
                    subscript = Some(Box::new(arg));
                }
                '\'' => {
                    if superscript.is_some() {
                        return Err(self.error_at(
                            "asciimath_duplicate_script",
                            "double superscript",
                            self.pos,
                            self.pos + 1,
                        ));
                    }
                    let prime_start = self.pos;
                    let mut primes = Vec::new();
                    while self.peek() == Some('\'') {
                        let start = self.pos;
                        self.bump();
                        let end = self.pos;
                        primes.push(self.node(
                            NodeKind::Operator {
                                symbol: "′".to_string(),
                                variant: MathVariant::Normal,
                                role: MathRole::Ordinary,
                            },
                            self.span(start, end),
                        ));
                    }
                    let prime_end = self.pos;
                    let prime = self.collapse_row(primes, prime_start, prime_end);
                    superscript = Some(Box::new(prime));
                }
                _ => {
                    self.pos = save;
                    break;
                }
            }
        }
        if superscript.is_some() || subscript.is_some() {
            let end = self.pos;
            let span = self.span(base_start, end);
            Ok(self.node(
                NodeKind::Scripts {
                    base: Box::new(base),
                    superscript,
                    subscript,
                    limits: Default::default(),
                },
                span,
            ))
        } else {
            Ok(base)
        }
    }

    fn parse_script_argument(&mut self, depth: u64) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        self.skip_spaces();
        let start = self.pos;
        if self.peek().is_none() || self.at_argument_stop() {
            return Err(self.missing_operand("script", start, start));
        }
        if matches!(self.peek(), Some('+' | '-')) {
            let sign = self.bump().unwrap_or('-');
            let symbol = if sign == '-' { "−" } else { "+" };
            let sign_end = self.pos;
            let sign_node = self.node(
                NodeKind::Operator {
                    symbol: symbol.to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Binary,
                },
                self.span(start, sign_end),
            );
            let sign_node = self.node(
                NodeKind::RoleOverride {
                    role: MathRole::Ordinary,
                    body: Box::new(sign_node),
                },
                self.span(start, sign_end),
            );
            self.skip_spaces();
            if self.peek().is_none() || self.at_argument_stop() {
                return Err(self.missing_operand("script", start, self.pos));
            }
            let arg = Self::strip_outer_fence(self.parse_primary(depth)?);
            let end = arg.span.map_or(sign_end, |span| span.end);
            return Ok(self.row(vec![sign_node, arg], start, end));
        }
        let node = self.parse_primary(depth)?;
        Ok(Self::strip_outer_fence(node))
    }

    fn at_argument_stop(&self) -> bool {
        if self.at_script_symbol() {
            return false;
        }
        let tail = self.tail();
        matches!(
            self.peek(),
            None | Some(')')
                | Some(']')
                | Some('}')
                | Some(',')
                | Some(';')
                | Some('^')
                | Some('_')
                | Some('/')
                | Some('\\')
                | Some('\'')
        ) || tail.starts_with(":)")
            || tail.starts_with(":}")
            || tail.starts_with(">>")
    }

    fn parse_simple_argument(
        &mut self,
        construct: &str,
        context_start: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        self.skip_spaces();
        if self.peek().is_none() || self.at_argument_stop() {
            return Err(self.missing_operand(construct, context_start, self.pos));
        }
        if matches!(self.peek(), Some('+' | '-')) {
            let sign_start = self.pos;
            let sign = self.bump().unwrap_or('-');
            let symbol = if sign == '-' { "−" } else { "+" };
            let sign_end = self.pos;
            let sign_node = self.node(
                NodeKind::Operator {
                    symbol: symbol.to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Binary,
                },
                self.span(sign_start, sign_end),
            );
            let sign_node = self.node(
                NodeKind::RoleOverride {
                    role: MathRole::Ordinary,
                    body: Box::new(sign_node),
                },
                self.span(sign_start, sign_end),
            );
            self.skip_spaces();
            if self.peek().is_none() || self.at_argument_stop() {
                return Err(self.missing_operand(construct, context_start, self.pos));
            }
            let arg = Self::strip_outer_fence(self.parse_primary(depth)?);
            let end = arg.span.map_or(sign_end, |span| span.end);
            return Ok(self.row(vec![sign_node, arg], sign_start, end));
        }
        let node = self.parse_primary(depth)?;
        Ok(Self::strip_outer_fence(node))
    }

    fn parse_primary(&mut self, depth: u64) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        self.skip_spaces();
        let start = self.pos;
        let Some(ch) = self.peek() else {
            return Err(self.missing_operand("expression", start, start));
        };
        let tail = self.tail();

        if tail.starts_with(":)")
            || tail.starts_with(":}")
            || tail.starts_with(">>")
            || matches!(ch, ')' | ']' | '}')
            || tail.starts_with(":|")
        {
            return Err(self.unexpected_here(&ch.to_string()));
        }
        if tail.starts_with('"') {
            return self.parse_quoted_text_node();
        }
        if tail.starts_with("{:") {
            return self.parse_group("{:", None, &[(":}", None), ("}", None)], depth);
        }
        if tail.starts_with("(:") {
            return self.parse_group("(:", Some('⟨'), &[(":)", Some('⟩'))], depth);
        }
        match ch {
            '(' => {
                return self.parse_group("(", Some('('), &[(")", Some(')'))], depth);
            }
            '[' => {
                return self.parse_group("[", Some('['), &[("]", Some(']'))], depth);
            }
            '{' => {
                return self.parse_group("{", Some('{'), &[(":}", None), ("}", Some('}'))], depth);
            }
            '|' => {
                if tail.starts_with("|:") {
                    return self.parse_group("|:", Some('|'), &[(":|", Some('|'))], depth);
                }
                if let Some((symbol, role, len)) = self.match_symbol_token()
                    && len > 1
                {
                    self.pos += len;
                    return Ok(self.operator_node(symbol, role, start, self.pos));
                }
                if tail.starts_with("||") {
                    return self.parse_group("||", Some('‖'), &[("||", Some('‖'))], depth);
                }
                if self.is_bare_bar() {
                    self.bump();
                    return Ok(self.operator_node("|", MathRole::Fence, start, self.pos));
                }
                return self.parse_group("|", Some('|'), &[("|", Some('|'))], depth);
            }
            _ => {}
        }
        if tail.starts_with("<<") {
            return self.parse_group("<<", Some('⟨'), &[(">>", Some('⟩'))], depth);
        }
        if let Some((symbol, role, len)) = self.match_symbol_token() {
            self.pos += len;
            return Ok(self.operator_node(symbol, role, start, self.pos));
        }
        if ch.is_ascii_digit()
            || (ch == '.'
                && tail
                    .chars()
                    .nth(1)
                    .is_some_and(|next| next.is_ascii_digit()))
        {
            return self.parse_number();
        }
        if ch.is_ascii_alphabetic() {
            return self.parse_word(depth);
        }
        if ch == '\\' {
            return Err(self.unsupported(
                "TeX control sequences and backslash commands",
                start,
                start + 1,
            ));
        }
        if ch == '\'' {
            return Err(self.missing_operand("prime", start, start + 1));
        }
        if matches!(ch, '^' | '_') {
            return Err(self.missing_operand("script", start, start + 1));
        }
        if ch == '/' {
            return Err(self.missing_operand("fraction", start, start + 1));
        }
        if is_greek_character(ch) {
            self.bump();
            let variant = if ch.is_lowercase() {
                MathVariant::Italic
            } else {
                MathVariant::Normal
            };
            return Ok(self.node(
                NodeKind::Identifier {
                    text: ch.to_string(),
                    variant,
                    role: MathRole::Ordinary,
                },
                self.span(start, self.pos),
            ));
        }
        if let Some((_, role)) = UNICODE_SYMBOLS
            .iter()
            .find(|(candidate, _)| *candidate == ch)
        {
            self.bump();
            let symbol = ch.to_string();
            return Ok(self.operator_node(&symbol, *role, start, self.pos));
        }
        let mut symbol_name = [0u8; 4];
        if let Some(symbol) = self
            .registry
            .resolve_symbol(InputFormat::AsciiMath, ch.encode_utf8(&mut symbol_name))
        {
            self.bump();
            let symbol_text = symbol.glyph.to_string();
            let role = symbol.role;
            return Ok(self.operator_node(&symbol_text, role, start, self.pos));
        }
        match ch {
            ',' | ';' | ':' | '.' => {
                self.bump();
                return Ok(self.operator_node(
                    &ch.to_string(),
                    MathRole::Punctuation,
                    start,
                    self.pos,
                ));
            }
            '!' | '?' => {
                self.bump();
                return Ok(self.operator_node(
                    &ch.to_string(),
                    MathRole::Ordinary,
                    start,
                    self.pos,
                ));
            }
            _ => {}
        }
        if ch.is_whitespace() {
            self.skip_spaces();
            return Err(self.missing_operand("expression", start, self.pos));
        }
        Err(self
            .error_at(
                "asciimath_unknown_character",
                format!("unsupported character {ch:?}"),
                start,
                start + ch.len_utf8(),
            )
            .with_details(json!({
                "character": ch.to_string(),
                "offset": start,
            })))
    }

    fn is_bare_bar(&self) -> bool {
        let rest = self.tail().strip_prefix('|').unwrap_or("");
        let trimmed = rest.trim_start();
        trimmed.starts_with(',')
            || trimmed.starts_with(')')
            || trimmed.starts_with(']')
            || trimmed.starts_with('}')
            || trimmed.starts_with(';')
            || trimmed.starts_with(":)")
            || trimmed.starts_with(":}")
            || trimmed.starts_with(">>")
    }

    fn match_symbol_token(&self) -> Option<(&'static str, MathRole, usize)> {
        let tail = self.tail();
        for (pattern, symbol, role) in SYMBOL_TOKENS {
            if tail.starts_with(pattern) {
                return Some((symbol, *role, pattern.len()));
            }
        }
        None
    }

    fn at_script_symbol(&self) -> bool {
        let tail = self.tail();
        SYMBOL_TOKENS.iter().any(|(pattern, _, _)| {
            (pattern.starts_with('^') || pattern.starts_with('_')) && tail.starts_with(pattern)
        })
    }

    fn at_slash_symbol(&self) -> bool {
        let tail = self.tail();
        SYMBOL_TOKENS.iter().any(|(pattern, _, _)| {
            pattern.starts_with('/') && pattern.len() > 1 && tail.starts_with(pattern)
        })
    }

    fn operator_node(&mut self, symbol: &str, role: MathRole, start: usize, end: usize) -> IrNode {
        self.node(
            NodeKind::Operator {
                symbol: symbol.to_string(),
                variant: MathVariant::Normal,
                role,
            },
            self.span(start, end),
        )
    }

    fn parse_number(&mut self) -> Result<IrNode, InputError> {
        let start = self.pos;
        let mut text = String::new();
        if self.peek() == Some('.') {
            text.push('.');
            self.bump();
        }
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                text.push(ch);
                self.bump();
            } else {
                break;
            }
        }
        if !text.contains('.') && self.peek() == Some('.') {
            let dot = self.pos;
            self.bump();
            if self.peek().is_some_and(|next| next.is_ascii_digit()) {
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
        Ok(self.node(
            NodeKind::Number {
                text,
                variant: MathVariant::Normal,
                role: MathRole::Ordinary,
            },
            self.span(start, end),
        ))
    }

    fn parse_word(&mut self, depth: u64) -> Result<IrNode, InputError> {
        let start = self.pos;
        while self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            self.bump();
        }
        let end = self.pos;
        let word = self.source.get(start..end).unwrap_or("").to_string();
        if let Some(node) = self.parse_command(&word, start, end, depth)? {
            return Ok(node);
        }
        if let Some((_, symbol, limits_default)) = LARGE_OPERATORS
            .iter()
            .find(|(candidate, _, _)| *candidate == word)
        {
            return Ok(self.node(
                NodeKind::LargeOperator {
                    symbol: *symbol,
                    limits_default: *limits_default,
                },
                self.span(start, end),
            ));
        }
        if let Some((_, name, limits_default)) = OPERATOR_NAMES
            .iter()
            .find(|(candidate, _, _)| *candidate == word)
        {
            return Ok(self.node(
                NodeKind::OperatorName {
                    name: (*name).to_string(),
                    limits_default: *limits_default,
                    role: MathRole::Operator,
                },
                self.span(start, end),
            ));
        }
        if let Some((_, name)) = WORD_OPERATOR_NAMES
            .iter()
            .find(|(candidate, _)| *candidate == word)
        {
            return Ok(self.node(
                NodeKind::OperatorName {
                    name: (*name).to_string(),
                    limits_default: false,
                    role: MathRole::Operator,
                },
                self.span(start, end),
            ));
        }
        if let Some((_, glyph)) = GREEK_WORDS.iter().find(|(candidate, _)| *candidate == word) {
            let variant = if is_greek_character(*glyph) && glyph.is_lowercase() {
                MathVariant::Italic
            } else {
                MathVariant::Normal
            };
            return Ok(self.node(
                NodeKind::Identifier {
                    text: glyph.to_string(),
                    variant,
                    role: MathRole::Ordinary,
                },
                self.span(start, end),
            ));
        }
        if let Some((_, symbol, role)) = WORD_SYMBOLS
            .iter()
            .find(|(candidate, _, _)| *candidate == word)
        {
            return Ok(self.operator_node(symbol, *role, start, end));
        }
        if let Some(symbol) = self.registry.resolve_symbol(InputFormat::AsciiMath, &word) {
            let symbol_text = symbol.glyph.to_string();
            let role = symbol.role;
            return Ok(self.operator_node(&symbol_text, role, start, end));
        }
        if word.chars().count() == 1 {
            return Ok(self.node(
                NodeKind::Identifier {
                    text: word,
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
                self.span(start, end),
            ));
        }
        self.loss(
            LossKind::ApproximatedHint,
            "identifier_split",
            format!(
                "unknown word {word:?} splits into single-letter identifiers; separate names with operators or declare known names"
            ),
            start,
            end,
        );
        let mut children = Vec::new();
        for (offset, letter) in word.char_indices() {
            let letter_start = start + offset;
            let letter_end = letter_start + letter.len_utf8();
            children.push(self.node(
                NodeKind::Identifier {
                    text: letter.to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
                self.span(letter_start, letter_end),
            ));
        }
        Ok(self.row(children, start, end))
    }

    fn parse_command(
        &mut self,
        word: &str,
        start: usize,
        word_end: usize,
        depth: u64,
    ) -> Result<Option<IrNode>, InputError> {
        match word {
            "text" | "mbox" => return self.parse_text_command(start, word_end, depth).map(Some),
            "color" => return self.parse_color_command(start, word_end, depth).map(Some),
            "frac" => {
                return self
                    .parse_fraction_command(start, word_end, depth, true)
                    .map(Some);
            }
            "binom" => {
                return self
                    .parse_fraction_command(start, word_end, depth, false)
                    .map(Some);
            }
            "sqrt" => return self.parse_sqrt_command(start, word_end, depth).map(Some),
            "root" => return self.parse_root_command(start, word_end, depth).map(Some),
            "quad" => {
                return Ok(Some(
                    self.node(NodeKind::Space { em: 1.0 }, self.span(start, word_end)),
                ));
            }
            "qquad" => {
                return Ok(Some(
                    self.node(NodeKind::Space { em: 2.0 }, self.span(start, word_end)),
                ));
            }
            "overset" => {
                return self
                    .parse_annotation_command(start, word_end, depth, true)
                    .map(Some);
            }
            "underset" => {
                return self
                    .parse_annotation_command(start, word_end, depth, false)
                    .map(Some);
            }
            "stackrel" => {
                return self
                    .parse_annotation_command(start, word_end, depth, true)
                    .map(Some);
            }
            "hat" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Hat)
                    .map(Some);
            }
            "bar" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Bar)
                    .map(Some);
            }
            "vec" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Vec)
                    .map(Some);
            }
            "tilde" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Tilde)
                    .map(Some);
            }
            "dot" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Dot)
                    .map(Some);
            }
            "ddot" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Ddot)
                    .map(Some);
            }
            "ul" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::Underline)
                    .map(Some);
            }
            "overarc" => {
                return self
                    .parse_accent_command(start, word_end, depth, AccentCommand::OverArc)
                    .map(Some);
            }
            "ubrace" => {
                return self
                    .parse_brace_command(start, word_end, depth, false)
                    .map(Some);
            }
            "obrace" => {
                return self
                    .parse_brace_command(start, word_end, depth, true)
                    .map(Some);
            }
            "cancel" => return self.parse_cancel_command(start, word_end, depth).map(Some),
            "abs" => {
                return self
                    .parse_delimited_command(start, word_end, depth, '|', '|', "abs")
                    .map(Some);
            }
            "norm" => {
                return self
                    .parse_delimited_command(start, word_end, depth, '‖', '‖', "norm")
                    .map(Some);
            }
            "floor" => {
                return self
                    .parse_delimited_command(start, word_end, depth, '⌊', '⌋', "floor")
                    .map(Some);
            }
            "ceil" => {
                return self
                    .parse_delimited_command(start, word_end, depth, '⌈', '⌉', "ceil")
                    .map(Some);
            }
            "bb" | "mathbf" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::Bold)
                    .map(Some);
            }
            "bbb" | "mathbb" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::DoubleStruck)
                    .map(Some);
            }
            "cc" | "mathcal" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::Calligraphic)
                    .map(Some);
            }
            "tt" | "mathtt" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::Monospace)
                    .map(Some);
            }
            "fr" | "mathfrak" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::Fraktur)
                    .map(Some);
            }
            "sf" | "mathsf" => {
                return self
                    .parse_style_command(start, word_end, depth, StyleCommand::SansSerif)
                    .map(Some);
            }
            "id" | "class" => {
                return Err(self.unsupported(&format!("{word}() style helper"), start, word_end));
            }
            _ => {}
        }
        Ok(None)
    }

    fn parse_quoted_content(&mut self) -> Result<(String, usize), InputError> {
        let start = self.pos;
        self.bump(); // opening quote
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err(self.unclosed("\"", start));
            };
            match ch {
                '"' => {
                    self.bump();
                    return Ok((text, self.pos));
                }
                '\\' => {
                    self.bump();
                    match self.peek() {
                        Some('"' | '\\') => {
                            if let Some(escaped) = self.bump() {
                                text.push(escaped);
                            }
                        }
                        Some(other) => {
                            text.push('\\');
                            text.push(other);
                            self.bump();
                        }
                        None => return Err(self.unclosed("\"", start)),
                    }
                }
                _ => {
                    text.push(ch);
                    self.bump();
                }
            }
        }
    }

    fn parse_quoted_text_node(&mut self) -> Result<IrNode, InputError> {
        let start = self.pos;
        let (text, end) = self.parse_quoted_content()?;
        Ok(self.node(NodeKind::Text { text }, self.span(start, end)))
    }

    fn parse_raw_parens(&mut self) -> Result<(String, usize), InputError> {
        let start = self.pos;
        if self.peek() != Some('(') {
            return Err(self.missing_operand("parenthesized text", start, start));
        }
        self.bump();
        let mut depth = 1u64;
        let mut text = String::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err(self.unclosed("(", start));
            };
            self.bump();
            match ch {
                '(' => {
                    depth = depth.saturating_add(1);
                    text.push('(');
                }
                ')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Ok((text, self.pos));
                    }
                    text.push(')');
                }
                _ => text.push(ch),
            }
        }
    }

    fn parse_text_command(
        &mut self,
        start: usize,
        _word_end: usize,
        _depth: u64,
    ) -> Result<IrNode, InputError> {
        self.skip_spaces();
        if self.peek().is_none() {
            return Err(self.missing_operand("text", start, self.pos));
        }
        if self.peek() == Some('(') {
            let (text, end) = self.parse_raw_parens()?;
            return Ok(self.node(NodeKind::Text { text }, self.span(start, end)));
        }
        if self.peek() == Some('"') {
            let (text, end) = self.parse_quoted_content()?;
            return Ok(self.node(NodeKind::Text { text }, self.span(start, end)));
        }
        Err(self.missing_operand("text", start, self.pos))
    }

    fn parse_color_command(
        &mut self,
        start: usize,
        word_end: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        self.skip_spaces();
        if self.peek() != Some('(') {
            return Err(self.missing_operand("color name", start, self.pos));
        }
        let (raw, color_end) = self.parse_raw_parens()?;
        let name = raw.trim().to_ascii_lowercase();
        let color = parse_css_color(&name).ok_or_else(|| {
            self.error_at(
                "asciimath_invalid_color",
                format!("unsupported color {raw:?}"),
                word_end,
                color_end,
            )
            .with_details(json!({ "color": raw.trim() }))
        })?;
        let body = self.parse_simple_argument("color", start, depth)?;
        let end = body.span.map_or(color_end, |span| span.end);
        Ok(self.node(
            NodeKind::Color {
                color,
                body: Box::new(body),
            },
            self.span(start, end),
        ))
    }

    fn parse_fraction_command(
        &mut self,
        start: usize,
        word_end: usize,
        depth: u64,
        bar: bool,
    ) -> Result<IrNode, InputError> {
        let numerator = self.parse_simple_argument("fraction", start, depth)?;
        let numerator = self.wrap_row(numerator, self.span(word_end, self.pos));
        if self.peek().is_none() || self.at_argument_stop() {
            return Err(self.missing_operand("fraction denominator", start, self.pos));
        }
        let denominator = self.parse_simple_argument("fraction denominator", start, depth)?;
        let end = denominator.span.map_or(self.pos, |span| span.end);
        let denominator = self.wrap_row(denominator, self.span(word_end, end));
        let mut fraction = self.node(
            NodeKind::Fraction {
                numerator: Box::new(numerator),
                denominator: Box::new(denominator),
            },
            self.span(start, end),
        );
        fraction.presentation.bar = Some(bar);
        if bar {
            Ok(fraction)
        } else {
            let span = self.span(start, end);
            Ok(self.node(
                NodeKind::Fenced {
                    left: DelimiterSpec::new(Some('(')),
                    body: Box::new(fraction),
                    right: DelimiterSpec::new(Some(')')),
                    middle: Vec::new(),
                },
                span,
            ))
        }
    }

    fn parse_sqrt_command(
        &mut self,
        start: usize,
        word_end: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let radicand = self.parse_simple_argument("sqrt", start, depth)?;
        let end = radicand.span.map_or(self.pos, |span| span.end);
        let radicand = self.wrap_row(radicand, self.span(word_end, end));
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree: None,
            },
            self.span(start, end),
        ))
    }

    fn parse_root_command(
        &mut self,
        start: usize,
        word_end: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let degree = self.parse_simple_argument("root degree", start, depth)?;
        if self.peek().is_none() || self.at_argument_stop() {
            return Err(self.missing_operand("root radicand", start, self.pos));
        }
        let radicand = self.parse_simple_argument("root radicand", start, depth)?;
        let end = radicand.span.map_or(self.pos, |span| span.end);
        let radicand = self.wrap_row(radicand, self.span(word_end, end));
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree: Some(Box::new(degree)),
            },
            self.span(start, end),
        ))
    }

    fn parse_annotation_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
        over: bool,
    ) -> Result<IrNode, InputError> {
        let annotation = self.parse_simple_argument("annotation", start, depth)?;
        if self.peek().is_none() || self.at_argument_stop() {
            return Err(self.missing_operand("annotated expression", start, self.pos));
        }
        let base = self.parse_simple_argument("annotated expression", start, depth)?;
        let end = base.span.map_or(self.pos, |span| span.end);
        let role = MathRole::Ordinary;
        let kind = if over {
            NodeKind::Over {
                annotation: Box::new(annotation),
                base: Box::new(base),
                role,
            }
        } else {
            NodeKind::Under {
                annotation: Box::new(annotation),
                base: Box::new(base),
                role,
            }
        };
        Ok(self.node(kind, self.span(start, end)))
    }

    fn parse_accent_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
        command: AccentCommand,
    ) -> Result<IrNode, InputError> {
        let base = self.parse_simple_argument("accent", start, depth)?;
        let end = base.span.map_or(self.pos, |span| span.end);
        let accent = match command {
            AccentCommand::Hat => AccentSpec::Above('\u{0302}'),
            AccentCommand::Bar => AccentSpec::Overline,
            AccentCommand::Vec => AccentSpec::ArrowAbove,
            AccentCommand::Tilde => AccentSpec::Above('\u{0303}'),
            AccentCommand::Dot => AccentSpec::Dots { count: 1 },
            AccentCommand::Ddot => AccentSpec::Dots { count: 2 },
            AccentCommand::Underline => AccentSpec::Underline,
            AccentCommand::OverArc => AccentSpec::StretchAbove('\u{23DC}'),
        };
        Ok(self.node(
            NodeKind::Accent {
                base: Box::new(base),
                accent,
            },
            self.span(start, end),
        ))
    }

    fn parse_brace_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
        over: bool,
    ) -> Result<IrNode, InputError> {
        let body = self.parse_simple_argument("brace", start, depth)?;
        let end = body.span.map_or(self.pos, |span| span.end);
        Ok(self.node(
            NodeKind::Brace {
                body: Box::new(body),
                annotation: None,
                over,
            },
            self.span(start, end),
        ))
    }

    fn parse_cancel_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let body = self.parse_simple_argument("cancel", start, depth)?;
        let end = body.span.map_or(self.pos, |span| span.end);
        Ok(self.node(
            NodeKind::Strike {
                body: Box::new(body),
                kind: Default::default(),
            },
            self.span(start, end),
        ))
    }

    fn parse_delimited_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
        left: char,
        right: char,
        construct: &str,
    ) -> Result<IrNode, InputError> {
        let body = self.parse_simple_argument(construct, start, depth)?;
        let end = body.span.map_or(self.pos, |span| span.end);
        let body = self.wrap_row(body, self.span(start, end));
        Ok(self.node(
            NodeKind::Fenced {
                left: DelimiterSpec::new(Some(left)),
                body: Box::new(body),
                right: DelimiterSpec::new(Some(right)),
                middle: Vec::new(),
            },
            self.span(start, end),
        ))
    }

    fn parse_style_command(
        &mut self,
        start: usize,
        _word_end: usize,
        depth: u64,
        command: StyleCommand,
    ) -> Result<IrNode, InputError> {
        self.skip_spaces();
        let variant = command.variant();
        let (body, end) = if self.peek() == Some('"') {
            let (text, end) = self.parse_quoted_content()?;
            let body = self.styled_quoted_body(&text, self.span(start, end))?;
            (body, end)
        } else {
            if self.peek().is_none() || self.at_argument_stop() {
                return Err(self.missing_operand("styled expression", start, self.pos));
            }
            let body = self.parse_simple_argument("styled expression", start, depth)?;
            let end = body.span.map_or(self.pos, |span| span.end);
            (body, end)
        };
        Ok(self.node(
            NodeKind::Style {
                body: Box::new(body),
                variant,
            },
            self.span(start, end),
        ))
    }

    fn styled_quoted_body(&mut self, text: &str, span: SourceSpan) -> Result<IrNode, InputError> {
        let mut children = Vec::new();
        for ch in text.chars() {
            if ch.is_ascii_alphabetic() || ch.is_alphabetic() {
                children.push(self.node(
                    NodeKind::Identifier {
                        text: ch.to_string(),
                        variant: MathVariant::Normal,
                        role: MathRole::Ordinary,
                    },
                    span,
                ));
            } else if ch.is_ascii_digit() {
                children.push(self.node(
                    NodeKind::Number {
                        text: ch.to_string(),
                        variant: MathVariant::Normal,
                        role: MathRole::Ordinary,
                    },
                    span,
                ));
            } else if ch.is_whitespace() {
                children.push(self.node(NodeKind::Space { em: 0.25 }, span));
            } else {
                children.push(self.node(
                    NodeKind::Operator {
                        symbol: ch.to_string(),
                        variant: MathVariant::Normal,
                        role: MathRole::Ordinary,
                    },
                    span,
                ));
            }
        }
        Ok(self.row(children, span.start, span.end))
    }

    fn parse_group(
        &mut self,
        open: &'static str,
        left: Option<char>,
        close_options: &[(&'static str, Option<char>)],
        depth: u64,
    ) -> Result<IrNode, InputError> {
        self.check_depth(depth)?;
        if !self.tail().starts_with(open) {
            return Err(self.unexpected_here(open));
        }
        let start = self.pos;
        self.pos += open.len();
        let inner_start = self.pos;
        let mut stops: Vec<&'static str> = close_options.iter().map(|(token, _)| *token).collect();
        stops.push(",");
        let mut segments: Vec<Vec<IrNode>> = Vec::new();
        let mut comma_spans: Vec<SourceSpan> = Vec::new();
        let (close_right, content_end) = loop {
            let nodes = self.parse_sequence(&stops, depth + 1)?;
            self.skip_spaces();
            if self.peek() == Some(',') {
                let comma_start = self.pos;
                self.bump();
                let comma_end = self.pos;
                segments.push(nodes);
                comma_spans.push(self.span(comma_start, comma_end));
                continue;
            }
            if let Some((token, right)) = close_options
                .iter()
                .find(|(token, _)| self.tail().starts_with(*token))
            {
                let content_end = self.pos;
                self.pos += token.len();
                segments.push(nodes);
                break (*right, content_end);
            }
            if self.peek().is_none() {
                return Err(self.unclosed(open, start));
            }
            let token = self
                .peek()
                .map(|ch| ch.to_string())
                .unwrap_or_else(|| "token".to_string());
            return Err(self.unexpected_here(&token));
        };
        let end = self.pos;
        let force_double_bracket = open == "["
            && self
                .source
                .get(start..)
                .is_some_and(|text| text.starts_with("[["));
        if let Some(grid) = self.try_matrix(
            &segments,
            left,
            close_right,
            force_double_bracket,
            start,
            end,
        )? {
            return Ok(grid);
        }
        let mut children = Vec::new();
        for (index, segment) in segments.into_iter().enumerate() {
            if index > 0
                && let Some(comma_span) = comma_spans.get(index - 1)
            {
                children.push(self.node(
                    NodeKind::Operator {
                        symbol: ",".to_string(),
                        variant: MathVariant::Normal,
                        role: MathRole::Punctuation,
                    },
                    *comma_span,
                ));
            }
            children.extend(segment);
        }
        let body = self.collapse_row(children, inner_start, content_end);
        Ok(self.node(
            NodeKind::Fenced {
                left: DelimiterSpec::new(left),
                body: Box::new(body),
                right: DelimiterSpec::new(close_right),
                middle: Vec::new(),
            },
            self.span(start, end),
        ))
    }

    fn try_matrix(
        &mut self,
        segments: &[Vec<IrNode>],
        outer_left: Option<char>,
        outer_right: Option<char>,
        force_matrix: bool,
        start: usize,
        end: usize,
    ) -> Result<Option<IrNode>, InputError> {
        if segments.is_empty() {
            return Ok(None);
        }
        let mut row_bodies: Vec<Vec<IrNode>> = Vec::new();
        for segment in segments {
            if segment.len() != 1 {
                return Ok(None);
            }
            let Some(node) = segment.first() else {
                return Ok(None);
            };
            match &node.kind {
                NodeKind::Fenced {
                    left,
                    right,
                    body,
                    middle,
                } if middle.is_empty() && is_matrix_row_delimiters(left.glyph, right.glyph) => {
                    row_bodies.push(split_row_cells(body));
                }
                _ => return Ok(None),
            }
        }
        let rows_have_multiple_cells = row_bodies
            .iter()
            .any(|children| split_row_cells_count(children) > 1);
        if row_bodies.len() < 2 && !rows_have_multiple_cells && !force_matrix {
            return Ok(None);
        }
        let mut rows: Vec<Vec<IrNode>> = Vec::new();
        let mut augment: Option<u32> = None;
        for row_body in row_bodies {
            let mut cells: Vec<IrNode> = Vec::new();
            let mut current: Vec<IrNode> = Vec::new();
            let mut row_augment: Option<u32> = None;
            for child in row_body {
                if is_comma_node(&child) {
                    self.flush_matrix_cell(&mut current, &mut cells, &mut row_augment, start, end)?;
                } else {
                    current.push(child);
                }
            }
            self.flush_matrix_cell(&mut current, &mut cells, &mut row_augment, start, end)?;
            if cells.is_empty() {
                return Err(self.error_at(
                    "asciimath_invalid_matrix",
                    "matrix row has no cells",
                    start,
                    end,
                ));
            }
            if let Some(row_augment) = row_augment {
                if let Some(existing) = augment {
                    if existing != row_augment {
                        return Err(self.error_at(
                            "asciimath_invalid_matrix",
                            "matrix rows disagree on augmentation column",
                            start,
                            end,
                        ));
                    }
                } else {
                    augment = Some(row_augment);
                }
            }
            rows.push(cells);
        }
        let kind = if outer_left == Some('{') && outer_right.is_none() {
            GridKind::Cases { display: false }
        } else {
            GridKind::Matrix {
                left: outer_left,
                right: outer_right,
            }
        };
        Ok(Some(self.node(
            NodeKind::Grid {
                kind,
                columns: Vec::new(),
                rows,
                augment,
            },
            self.span(start, end),
        )))
    }

    fn flush_matrix_cell(
        &mut self,
        current: &mut Vec<IrNode>,
        cells: &mut Vec<IrNode>,
        row_augment: &mut Option<u32>,
        start: usize,
        end: usize,
    ) -> Result<(), InputError> {
        if current.is_empty() {
            return Err(self.error_at(
                "asciimath_invalid_matrix",
                "matrix cell is empty",
                start,
                end,
            ));
        }
        if current.len() == 1
            && matches!(
                current.first().map(|node| &node.kind),
                Some(NodeKind::Operator { symbol, .. }) if symbol == "|"
            )
        {
            if row_augment.is_some() {
                return Err(self.error_at(
                    "asciimath_invalid_matrix",
                    "matrix row has more than one augmentation bar",
                    start,
                    end,
                ));
            }
            if cells.is_empty() {
                return Err(self.error_at(
                    "asciimath_invalid_matrix",
                    "matrix augmentation bar must follow a cell",
                    start,
                    end,
                ));
            }
            *row_augment = Some(cells.len() as u32);
            current.clear();
            return Ok(());
        }
        let nodes = std::mem::take(current);
        let fallback = SourceSpan { start, end };
        cells.push(self.wrap_row_nodes(nodes, fallback));
        Ok(())
    }

    fn wrap_row_nodes(&mut self, mut nodes: Vec<IrNode>, fallback: SourceSpan) -> IrNode {
        if nodes.len() == 1
            && let Some(node) = nodes.pop()
        {
            return node;
        }
        let start = nodes
            .first()
            .and_then(|node| node.span)
            .map_or(fallback.start, |span| span.start);
        let end = nodes
            .last()
            .and_then(|node| node.span)
            .map_or(fallback.end, |span| span.end);
        self.row(nodes, start, end)
    }
}

fn is_matrix_row_delimiters(left: Option<char>, right: Option<char>) -> bool {
    matches!(
        (left, right),
        (Some('('), Some(')')) | (Some('['), Some(']'))
    )
}

fn split_row_cells(body: &IrNode) -> Vec<IrNode> {
    match &body.kind {
        NodeKind::Row { children } => children.clone(),
        _ => vec![body.clone()],
    }
}

fn split_row_cells_count(children: &[IrNode]) -> usize {
    if children.is_empty() {
        0
    } else {
        children.iter().filter(|node| is_comma_node(node)).count() + 1
    }
}

fn is_comma_node(node: &IrNode) -> bool {
    matches!(node.kind, NodeKind::Operator { .. })
        && matches!(&node.kind, NodeKind::Operator { symbol, role: MathRole::Punctuation, .. } if symbol == ",")
}

fn parse_css_color(name: &str) -> Option<IrColor> {
    if let Some(hex) = name.strip_prefix('#') {
        return IrColor::parse_hex(hex);
    }
    let (r, g, b, a) = match name {
        "black" => (0, 0, 0, 255),
        "silver" => (192, 192, 192, 255),
        "gray" | "grey" => (128, 128, 128, 255),
        "white" => (255, 255, 255, 255),
        "maroon" => (128, 0, 0, 255),
        "red" => (255, 0, 0, 255),
        "purple" => (128, 0, 128, 255),
        "fuchsia" | "magenta" => (255, 0, 255, 255),
        "green" => (0, 128, 0, 255),
        "lime" => (0, 255, 0, 255),
        "olive" => (128, 128, 0, 255),
        "yellow" => (255, 255, 0, 255),
        "navy" => (0, 0, 128, 255),
        "blue" => (0, 0, 255, 255),
        "teal" => (0, 128, 128, 255),
        "aqua" | "cyan" => (0, 255, 255, 255),
        "orange" => (255, 165, 0, 255),
        "pink" => (255, 192, 203, 255),
        "brown" => (165, 42, 42, 255),
        "gold" => (255, 215, 0, 255),
        "transparent" => (0, 0, 0, 0),
        _ => return None,
    };
    Some(IrColor::rgba(r, g, b, a))
}
