//! UnicodeMath and ASCII-compatible notation frontend.

use mathwright_ir::{
    DelimiterSpec, GridKind, IrNode, MathIrDocument, MathRole, MathVariant, NodeId, NodeKind,
    SourceSpan,
};

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::extension::{ExtensionRegistry, builtin_registry};
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the supported UnicodeMath subset.
pub use mathwright_contract::UNICODEMATH_INPUT_VERSION;

const SUPPORTED: &[&str] = &[
    "identifiers, Greek letters, numbers and operators",
    "fractions with / and braces for grouping",
    "scripts with ^ and _ plus Unicode superscript and subscript digits",
    "radicals with √ and optional [degree]",
    "fences with parentheses, brackets and bars",
    "large operators and common function names",
    "matrices with ■(a&b@c&d)",
    "ASCII operator aliases such as <=, >=, !=, -> and *",
    "extension relation symbols ≔, ≕ and ∷ from the built-in mathtools battery",
];

const UNSUPPORTED: &[&str] = &[
    "TeX control sequences",
    "document markup and styling commands",
    "user macros and packages",
    "full UnicodeMath function syntax",
];

const LOSS_CODES: &[&str] = &["approx_hint"];

/// Returns whether a single character is accepted as an operator token.
pub fn is_operator_character(ch: char) -> bool {
    is_operator_char(ch)
}

/// Recognizes a bare operator word and returns its canonical name and limits default.
pub fn recognized_operator_word(word: &str) -> Option<(String, bool)> {
    recognize_operator(word)
}

/// Returns the default semantic role of a UnicodeMath operator character.
pub fn operator_character_role(ch: char) -> MathRole {
    role_for_char(ch)
}

/// UnicodeMath subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnicodeMathFrontend;

impl UnicodeMathFrontend {
    /// Parses UnicodeMath text into canonical Math IR.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        Self::parse_text_with_registry(text, options, limits, builtin_registry())
    }

    /// Parses UnicodeMath text using an explicit extension registry snapshot.
    fn parse_text_with_registry(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        registry: &ExtensionRegistry,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(text.len())?;
        let mut parser = Parser {
            source: text,
            at: 0,
            next_id: 0,
            losses: Vec::new(),
            limits,
            registry,
        };
        let root_children = parser.parse_sequence(&[], 0)?;
        parser.skip_spaces();
        if parser.at < text.len() {
            let ch = parser.peek().unwrap_or('?');
            return Err(parser.error(
                "unicodemath_unexpected_token",
                format!("unexpected {ch:?}"),
                parser.at,
            ));
        }
        let root = parser.row(root_children, 0, text.len());
        let mut document = MathIrDocument::new(root)
            .with_format(InputFormat::UnicodeMath.as_str())
            .with_display(options.display);
        crate::contract::populate_source_map(&mut document, InputFormat::UnicodeMath);
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::UnicodeMath))?;
        document.validate().map_err(|error| {
            InputError::new("unicodemath_ir_invalid", error.message())
                .with_format(InputFormat::UnicodeMath)
        })?;
        let losses = parser.losses;
        Ok(ParsedInput::from_document(
            InputFormat::UnicodeMath,
            document,
            losses,
        ))
    }
}

impl Frontend for UnicodeMathFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::UnicodeMath
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::UnicodeMath,
            profile: "UnicodeMath and ASCII-compatible notation subset",
            versions: &[UNICODEMATH_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown characters are errors with a byte position",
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
            .with_format(InputFormat::UnicodeMath)
        })?;
        Self::parse_text(text, options, limits)
    }
}

struct Parser<'a> {
    source: &'a str,
    at: usize,
    next_id: NodeId,
    losses: Vec<Loss>,
    limits: &'a InputLimits,
    registry: &'a ExtensionRegistry,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.source[self.at..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.at += ch.len_utf8();
        Some(ch)
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn rest(&self) -> &'a str {
        &self.source[self.at..]
    }

    fn error(&self, code: &str, message: impl Into<String>, offset: usize) -> InputError {
        InputError::at(code, message, offset, self.source)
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

    fn loss(&mut self, message: impl Into<String>, start: usize, end: usize) {
        self.losses.push(
            Loss::new(LossKind::ApproximatedHint, "approx_hint", message)
                .with_span(SourceSpan { start, end }),
        );
    }

    fn parse_sequence(&mut self, stops: &[char], depth: u64) -> Result<Vec<IrNode>, InputError> {
        if depth > self.limits.max_depth {
            return Err(InputError::limit(
                InputLimitKind::Depth,
                self.limits.max_depth,
            ));
        }
        let mut nodes = Vec::new();
        loop {
            self.skip_spaces();
            let Some(ch) = self.peek() else {
                break;
            };
            if stops.contains(&ch) {
                break;
            }
            if ch == '}' {
                return Err(self.error(
                    "unicodemath_unexpected_token",
                    "unexpected closing brace",
                    self.at,
                ));
            }
            nodes.push(self.parse_term(stops, depth)?);
        }
        let span = SourceSpan {
            start: self.at,
            end: self.at,
        };
        Ok(crate::roles::settle_binaries(nodes, |role, body| {
            self.node(
                NodeKind::RoleOverride {
                    role,
                    body: Box::new(body),
                },
                span,
            )
        }))
    }

    fn parse_term(&mut self, stops: &[char], depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        let numerator = self.parse_scripted(stops, depth)?;
        self.skip_spaces();
        if self.peek() == Some('/') {
            self.bump();
            self.skip_spaces();
            if matches!(self.peek(), None | Some('/')) {
                return Err(self.error(
                    "unicodemath_missing_operand",
                    "fraction is missing a denominator",
                    self.at,
                ));
            }
            let denominator = self.parse_scripted(stops, depth)?;
            self.skip_spaces();
            if self.peek() == Some('/') {
                return Err(self.error(
                    "unicodemath_ambiguous",
                    "chained '/' fractions require explicit braces",
                    self.at,
                ));
            }
            let end = self.at;
            let numerator = Self::strip_fraction_group(numerator);
            let denominator = Self::strip_fraction_group(denominator);
            let numerator = self.wrap_row(numerator, start, end);
            let denominator = self.wrap_row(denominator, start, end);
            let mut node = self.node(
                NodeKind::Fraction {
                    numerator: Box::new(numerator),
                    denominator: Box::new(denominator),
                },
                SourceSpan { start, end },
            );
            node.presentation.bar = Some(true);
            return Ok(node);
        }
        Ok(numerator)
    }

    fn parse_scripted(&mut self, stops: &[char], depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        let base = self.parse_atom(stops, depth)?;
        let mut superscript: Option<Box<IrNode>> = None;
        let mut subscript: Option<Box<IrNode>> = None;
        loop {
            self.skip_spaces();
            let Some(ch) = self.peek() else {
                break;
            };
            if stops.contains(&ch) {
                break;
            }
            match ch {
                '^' => {
                    self.bump();
                    if superscript.is_some() {
                        return Err(self.error(
                            "unicodemath_duplicate_script",
                            "double superscript",
                            self.at.saturating_sub(1),
                        ));
                    }
                    let arg = self.parse_script_argument(stops, depth + 1)?;
                    superscript = Some(Box::new(arg));
                }
                '_' => {
                    self.bump();
                    if subscript.is_some() {
                        return Err(self.error(
                            "unicodemath_duplicate_script",
                            "double subscript",
                            self.at.saturating_sub(1),
                        ));
                    }
                    let arg = self.parse_script_argument(stops, depth + 1)?;
                    subscript = Some(Box::new(arg));
                }
                ch if superscript_char(ch).is_some() => {
                    if superscript.is_some() {
                        return Err(self.error(
                            "unicodemath_duplicate_script",
                            "double superscript",
                            self.at,
                        ));
                    }
                    let script_start = self.at;
                    let mut children = Vec::new();
                    while let Some(next) = self.peek()
                        && let Some(mapped) = superscript_char(next)
                    {
                        let offset = self.at;
                        self.bump();
                        let end = self.at;
                        children.push(self.char_node(mapped, offset, end, true));
                    }
                    let script = if children.len() == 1 {
                        children
                            .pop()
                            .unwrap_or_else(|| self.row(Vec::new(), script_start, self.at))
                    } else {
                        self.row(children, script_start, self.at)
                    };
                    superscript = Some(Box::new(script));
                }
                ch if subscript_char(ch).is_some() => {
                    if subscript.is_some() {
                        return Err(self.error(
                            "unicodemath_duplicate_script",
                            "double subscript",
                            self.at,
                        ));
                    }
                    let script_start = self.at;
                    let mut children = Vec::new();
                    while let Some(next) = self.peek()
                        && let Some(mapped) = subscript_char(next)
                    {
                        let offset = self.at;
                        self.bump();
                        let end = self.at;
                        children.push(self.char_node(mapped, offset, end, false));
                    }
                    let script = if children.len() == 1 {
                        children
                            .pop()
                            .unwrap_or_else(|| self.row(Vec::new(), script_start, self.at))
                    } else {
                        self.row(children, script_start, self.at)
                    };
                    subscript = Some(Box::new(script));
                }
                _ => break,
            }
        }
        if superscript.is_some() || subscript.is_some() {
            let end = self.at;
            Ok(self.node(
                NodeKind::Scripts {
                    base: Box::new(base),
                    superscript,
                    subscript,
                    limits: Default::default(),
                },
                SourceSpan { start, end },
            ))
        } else {
            Ok(base)
        }
    }

    fn parse_script_argument(&mut self, stops: &[char], depth: u64) -> Result<IrNode, InputError> {
        if depth > self.limits.max_depth {
            return Err(InputError::limit(
                InputLimitKind::Depth,
                self.limits.max_depth,
            ));
        }
        self.skip_spaces();
        let Some(ch) = self.peek() else {
            return Err(self.error(
                "unicodemath_missing_operand",
                "script is missing an argument",
                self.at,
            ));
        };
        if ch == '{' {
            return self.parse_braced(depth);
        }
        if stops.contains(&ch) {
            return Err(self.error(
                "unicodemath_missing_operand",
                "script is missing an argument",
                self.at,
            ));
        }
        let node = self.parse_atom(stops, depth)?;
        Ok(node)
    }

    fn parse_atom(&mut self, stops: &[char], depth: u64) -> Result<IrNode, InputError> {
        if depth > self.limits.max_depth {
            return Err(InputError::limit(
                InputLimitKind::Depth,
                self.limits.max_depth,
            ));
        }
        self.skip_spaces();
        let start = self.at;
        let Some(ch) = self.peek() else {
            return Err(self.error(
                "unicodemath_missing_operand",
                "expected expression",
                self.at,
            ));
        };
        match ch {
            '{' => self.parse_braced(depth),
            '}' => Err(self.error(
                "unicodemath_unexpected_token",
                "unexpected closing brace",
                self.at,
            )),
            '(' | '[' | '|' => self.parse_fence(ch, depth),
            ']' => Err(self.error(
                "unicodemath_unexpected_token",
                "unexpected closing bracket",
                self.at,
            )),
            ')' => Err(self.error(
                "unicodemath_unexpected_token",
                "unexpected closing parenthesis",
                self.at,
            )),
            '√' => self.parse_radical(depth),
            '■' => self.parse_matrix(depth),
            '\\' => Err(self.error(
                "unicodemath_unsupported",
                "TeX control sequences require the explicit tex format",
                self.at,
            )),
            '^' | '_' => {
                Err(self.error("unicodemath_missing_operand", "script has no base", self.at))
            }
            '/' => Err(self.error(
                "unicodemath_missing_operand",
                "fraction has no numerator",
                self.at,
            )),
            '0'..='9' => {
                self.bump();
                let end = self.at;
                Ok(self.char_node(ch, start, end, true))
            }
            _ if is_greek(ch) => {
                self.bump();
                let end = self.at;
                let variant = if ch.is_lowercase() {
                    MathVariant::Italic
                } else {
                    MathVariant::Normal
                };
                Ok(self.node(
                    NodeKind::Identifier {
                        text: ch.to_string(),
                        variant,
                        role: MathRole::Ordinary,
                    },
                    SourceSpan { start, end },
                ))
            }
            _ if ch.is_ascii_alphabetic() => {
                let text_start = self.at;
                let mut word = String::new();
                while let Some(next) = self.peek() {
                    if next.is_ascii_alphabetic() {
                        word.push(next);
                        self.bump();
                    } else {
                        break;
                    }
                }
                let end = self.at;
                if let Some((name, limits_default)) = recognize_operator(&word) {
                    let kind = if name.chars().count() == 1 {
                        NodeKind::LargeOperator {
                            symbol: name.chars().next().unwrap_or('∑'),
                            limits_default,
                        }
                    } else {
                        NodeKind::OperatorName {
                            name,
                            limits_default,
                            role: MathRole::Operator,
                        }
                    };
                    return Ok(self.node(kind, SourceSpan { start, end }));
                }
                self.at = text_start;
                let mut children = Vec::new();
                while let Some(next) = self.peek() {
                    if !next.is_ascii_alphabetic() {
                        break;
                    }
                    let char_start = self.at;
                    self.bump();
                    let char_end = self.at;
                    children.push(self.node(
                        NodeKind::Identifier {
                            text: next.to_string(),
                            variant: MathVariant::Italic,
                            role: MathRole::Ordinary,
                        },
                        SourceSpan {
                            start: char_start,
                            end: char_end,
                        },
                    ));
                }
                if children.len() == 1 {
                    Ok(children
                        .pop()
                        .unwrap_or_else(|| self.row(Vec::new(), start, end)))
                } else {
                    Ok(self.row(children, start, end))
                }
            }
            _ if ch.is_alphabetic() => {
                self.bump();
                let end = self.at;
                Ok(self.node(
                    NodeKind::Identifier {
                        text: ch.to_string(),
                        variant: MathVariant::Italic,
                        role: MathRole::Ordinary,
                    },
                    SourceSpan { start, end },
                ))
            }
            _ => self.parse_operator(stops, start),
        }
    }

    fn parse_braced(&mut self, depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        self.bump();
        let children = self.parse_sequence(&['}'], depth + 1)?;
        self.skip_spaces();
        if self.peek() != Some('}') {
            return Err(self.error("unicodemath_unclosed", "unclosed '{'", start));
        }
        self.bump();
        let end = self.at;
        Ok(self.row(children, start, end))
    }

    fn parse_fence(&mut self, open: char, depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        let close = match open {
            '(' => ')',
            '[' => ']',
            '|' => '|',
            _ => ')',
        };
        self.bump();
        let children = if open == '|' {
            self.parse_until_pipe(depth + 1)?
        } else {
            self.parse_sequence(&[close], depth + 1)?
        };
        self.skip_spaces();
        if self.peek() != Some(close) {
            return Err(self.error(
                "unicodemath_unclosed",
                format!("unclosed delimiter {open:?}"),
                start,
            ));
        }
        self.bump();
        let end = self.at;
        let body = self.row(children, start, end);
        Ok(self.node(
            NodeKind::Fenced {
                left: DelimiterSpec::new(Some(open)),
                body: Box::new(body),
                right: DelimiterSpec::new(Some(close)),
                middle: Vec::new(),
            },
            SourceSpan { start, end },
        ))
    }

    fn parse_until_pipe(&mut self, depth: u64) -> Result<Vec<IrNode>, InputError> {
        let mut nodes = Vec::new();
        loop {
            self.skip_spaces();
            let Some(ch) = self.peek() else {
                break;
            };
            if ch == '|' {
                break;
            }
            nodes.push(self.parse_term(&['|'], depth)?);
        }
        Ok(nodes)
    }

    fn parse_radical(&mut self, depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        self.bump();
        self.skip_spaces();
        let degree = if self.peek() == Some('[') {
            let bracket = self.at;
            self.bump();
            let children = self.parse_sequence(&[']'], depth + 1)?;
            self.skip_spaces();
            if self.peek() != Some(']') {
                return Err(self.error("unicodemath_unclosed", "unclosed degree bracket", bracket));
            }
            self.bump();
            let end = self.at;
            Some(Box::new(self.row(children, bracket, end)))
        } else {
            None
        };
        let radicand = if self.peek() == Some('(') {
            let open = self.at;
            self.bump();
            let children = self.parse_sequence(&[')'], depth + 1)?;
            self.skip_spaces();
            if self.peek() != Some(')') {
                return Err(self.error(
                    "unicodemath_unclosed",
                    "unclosed radical parentheses",
                    open,
                ));
            }
            self.bump();
            self.row(children, open, self.at)
        } else {
            self.parse_script_argument(&[], depth + 1)?
        };
        let end = self.at;
        let radicand = self.wrap_row(radicand, start, end);
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree,
            },
            SourceSpan { start, end },
        ))
    }

    fn parse_matrix(&mut self, depth: u64) -> Result<IrNode, InputError> {
        let start = self.at;
        self.bump();
        self.skip_spaces();
        if self.peek() != Some('(') {
            return Err(self.error(
                "unicodemath_invalid_matrix",
                "matrix requires '(' after '■'",
                self.at,
            ));
        }
        self.bump();
        let mut rows: Vec<Vec<IrNode>> = Vec::new();
        let mut current_row: Vec<IrNode> = Vec::new();
        loop {
            self.skip_spaces();
            if self.peek() == Some(')') {
                self.bump();
                if !current_row.is_empty() {
                    rows.push(current_row);
                }
                break;
            }
            if self.peek().is_none() {
                return Err(self.error("unicodemath_unclosed", "unclosed matrix", start));
            }
            let cell_start = self.at;
            let cell_children = self.parse_sequence(&['&', '@', ')'], depth + 1)?;
            let cell_end = self.at;
            current_row.push(self.row(cell_children, cell_start, cell_end));
            self.skip_spaces();
            match self.peek() {
                Some('&') => {
                    self.bump();
                }
                Some('@') => {
                    self.bump();
                    rows.push(std::mem::take(&mut current_row));
                }
                Some(')') => {
                    self.bump();
                    rows.push(current_row);
                    break;
                }
                None => {
                    return Err(self.error("unicodemath_unclosed", "unclosed matrix", start));
                }
                Some(other) => {
                    return Err(self.error(
                        "unicodemath_invalid_matrix",
                        format!("unexpected {other:?} in matrix"),
                        self.at,
                    ));
                }
            }
        }
        let end = self.at;
        Ok(self.node(
            NodeKind::Grid {
                kind: GridKind::Matrix {
                    left: Some('('),
                    right: Some(')'),
                },
                columns: Vec::new(),
                rows,
                augment: None,
            },
            SourceSpan { start, end },
        ))
    }

    fn parse_operator(&mut self, _stops: &[char], start: usize) -> Result<IrNode, InputError> {
        let rest = self.rest();
        for (alias, symbol, message) in [
            ("<=", "≤", "ASCII '<=' normalized to '≤'"),
            (">=", "≥", "ASCII '>=' normalized to '≥'"),
            ("!=", "≠", "ASCII '!=' normalized to '≠'"),
            ("->", "→", "ASCII '->' normalized to '→'"),
            ("<-", "←", "ASCII '<-' normalized to '←'"),
            ("=>", "⇒", "ASCII '=>' normalized to '⇒'"),
        ] {
            if rest.starts_with(alias) {
                self.at += alias.len();
                self.loss(message, start, self.at);
                return Ok(self.operator_node(symbol, start, self.at, MathRole::Relation));
            }
        }
        let ch = self.bump().ok_or_else(|| {
            self.error("unicodemath_missing_operand", "expected operator", self.at)
        })?;
        let end = self.at;
        if ch == '*' {
            self.loss("ASCII '*' normalized to '·'", start, end);
            return Ok(self.operator_node("·", start, end, MathRole::Binary));
        }
        if ch == '-' {
            return Ok(self.operator_node("−", start, end, role_for_char('−')));
        }
        let mut symbol_name = [0u8; 4];
        if let Some(symbol) = self
            .registry
            .resolve_symbol(InputFormat::UnicodeMath, ch.encode_utf8(&mut symbol_name))
        {
            return Ok(self.operator_node(&symbol.glyph.to_string(), start, end, symbol.role));
        }
        if is_operator_char(ch) {
            return Ok(self.operator_node(&ch.to_string(), start, end, role_for_char(ch)));
        }
        Err(self.error(
            "unicodemath_unknown_character",
            format!("unsupported character {ch:?}"),
            start,
        ))
    }

    fn operator_node(&mut self, symbol: &str, start: usize, end: usize, role: MathRole) -> IrNode {
        if role == MathRole::Operator
            && symbol.chars().count() == 1
            && let Some(first) = symbol.chars().next()
            && matches!(first, '∑' | '∏' | '∐' | '∫' | '∬' | '∭' | '∮')
        {
            return self.node(
                NodeKind::LargeOperator {
                    symbol: first,
                    limits_default: !matches!(first, '∫' | '∬' | '∭' | '∮'),
                },
                SourceSpan { start, end },
            );
        }
        self.node(
            NodeKind::Operator {
                symbol: symbol.to_string(),
                variant: MathVariant::Normal,
                role,
            },
            SourceSpan { start, end },
        )
    }

    fn char_node(&mut self, ch: char, start: usize, end: usize, number: bool) -> IrNode {
        if number && ch.is_ascii_digit() {
            self.node(
                NodeKind::Number {
                    text: ch.to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Ordinary,
                },
                SourceSpan { start, end },
            )
        } else if ch.is_alphabetic() {
            self.node(
                NodeKind::Identifier {
                    text: ch.to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
                SourceSpan { start, end },
            )
        } else {
            self.operator_node(&ch.to_string(), start, end, role_for_char(ch))
        }
    }

    fn strip_fraction_group(node: IrNode) -> IrNode {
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
                    (Some('('), Some(')')) | (Some('['), Some(']'))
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

    fn wrap_row(&mut self, node: IrNode, start: usize, end: usize) -> IrNode {
        if matches!(node.kind, NodeKind::Row { .. }) {
            node
        } else {
            self.node(
                NodeKind::Row {
                    children: vec![node],
                },
                SourceSpan { start, end },
            )
        }
    }
}

fn recognize_operator(word: &str) -> Option<(String, bool)> {
    let result = match word {
        "sum" => ("∑", true),
        "prod" => ("∏", true),
        "coprod" => ("∐", true),
        "int" => ("∫", false),
        "iint" => ("∬", false),
        "iiint" => ("∭", false),
        "oint" => ("∮", false),
        "lim" => ("lim", true),
        "limsup" => ("lim sup", true),
        "liminf" => ("lim inf", true),
        "max" => ("max", true),
        "min" => ("min", true),
        "sup" => ("sup", true),
        "inf" => ("inf", true),
        "det" => ("det", true),
        "gcd" => ("gcd", true),
        "ker" => ("ker", true),
        "sin" => ("sin", false),
        "cos" => ("cos", false),
        "tan" => ("tan", false),
        "cot" => ("cot", false),
        "sec" => ("sec", false),
        "csc" => ("csc", false),
        "arcsin" => ("arcsin", false),
        "arccos" => ("arccos", false),
        "arctan" => ("arctan", false),
        "sinh" => ("sinh", false),
        "cosh" => ("cosh", false),
        "tanh" => ("tanh", false),
        "coth" => ("coth", false),
        "log" => ("log", false),
        "ln" => ("ln", false),
        "lg" => ("lg", false),
        "exp" => ("exp", false),
        "arg" => ("arg", false),
        "dim" => ("dim", false),
        "deg" => ("deg", false),
        "hom" => ("hom", false),
        "Pr" => ("Pr", false),
        _ => return None,
    };
    Some((result.0.to_string(), result.1))
}

fn is_greek(ch: char) -> bool {
    ('\u{0370}'..='\u{03FF}').contains(&ch) && ch.is_alphabetic()
}

fn superscript_char(ch: char) -> Option<char> {
    Some(match ch {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴' => '4',
        '⁵' => '5',
        '⁶' => '6',
        '⁷' => '7',
        '⁸' => '8',
        '⁹' => '9',
        '⁺' => '+',
        '⁻' => '−',
        '⁼' => '=',
        '⁽' => '(',
        '⁾' => ')',
        'ⁿ' => 'n',
        _ => return None,
    })
}

fn subscript_char(ch: char) -> Option<char> {
    Some(match ch {
        '₀' => '0',
        '₁' => '1',
        '₂' => '2',
        '₃' => '3',
        '₄' => '4',
        '₅' => '5',
        '₆' => '6',
        '₇' => '7',
        '₈' => '8',
        '₉' => '9',
        '₊' => '+',
        '₋' => '−',
        '₌' => '=',
        '₍' => '(',
        '₎' => ')',
        'ₙ' => 'n',
        _ => return None,
    })
}

fn is_operator_char(ch: char) -> bool {
    "+−=<>≤≥≈≠≡∼≃≅∝≪≫→←↔⇒⇐⇔⟶⟵⟷⟸⟹⟺↦↑↓⇑⇓∈∉∋⊂⊆⊃⊇⊊⊋∣∥⊥⊢⊨×÷·±∓∪∩∧∨⊕⊗∖∑∏∐∫∬∭∮,;:!()[]|".contains(ch)
}

fn role_for_char(ch: char) -> MathRole {
    const REL: &str = "=<>≤≥≈≠≡∼≃≅∝≪≫→←↔⇒⇐⇔⟶⟵⟷⟸⟹⟺↦∈∉∋⊂⊆⊃⊇⊊⊋∣∥⊥⊢⊨";
    match ch {
        '+' | '−' | '-' | '±' | '∓' | '×' | '÷' | '·' | '∗' | '⋆' | '∘' | '∪' | '∩' | '∧' | '∨'
        | '⊕' | '⊗' | '∖' => MathRole::Binary,
        ',' | ';' | ':' => MathRole::Punctuation,
        '(' | '[' | '{' | '⟨' | '⌊' | '⌈' => MathRole::Opening,
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' => MathRole::Closing,
        '∑' | '∏' | '∐' | '∫' | '∬' | '∭' | '∮' => MathRole::Operator,
        _ if REL.contains(ch) => MathRole::Relation,
        _ => MathRole::Ordinary,
    }
}
