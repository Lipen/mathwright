//! Recursive descent parser for the supported TeX math subset.
//!
//! The parser consumes pure TeX math without `$` delimiters and produces an internal TeX AST.
//! Every error carries a byte offset into the original input.

use mathwright_ir::{BreakHint, IrColor as Color, MathRole, SourceSpan, StrikeKind, TextStyle};

use crate::contract::InputFormat;
use crate::error::InputError;
use crate::extension::{ExtensionRegistry, ExtensionTarget, ResolvedExtension};
use crate::limits::{InputLimitKind as LimitKind, InputLimits as Limits};
use crate::partial::IncompletePart;
use crate::preamble::ExpandedTex;
use crate::tex::TexExtensions;
use crate::tex::ir::{
    AccentKind, Align, AtomClass, DelimMiddle, DelimSpec, EnvKind, Expr, FracKind, LimitsMode,
    MathStyle, PhantomMode, SmashMode,
};
use crate::tex::vocabulary;

/// Parses TeX into the frontend AST using an explicit extension registry.
pub(crate) fn parse_tex_with_display_and_registry(
    tex: &str,
    limits: &Limits,
    display: bool,
    extensions: TexExtensions,
    registry: &ExtensionRegistry,
    span_map: Option<&ExpandedTex>,
) -> Result<Expr, InputError> {
    parse_tex_internal(tex, limits, display, extensions, registry, span_map, false)
        .map(|(expr, _)| expr)
}

/// Parses TeX with end-of-input recovery and reports incomplete constructs.
pub(crate) fn parse_tex_partial_with_display_and_registry(
    tex: &str,
    limits: &Limits,
    display: bool,
    extensions: TexExtensions,
    registry: &ExtensionRegistry,
    span_map: Option<&ExpandedTex>,
) -> Result<(Expr, Vec<IncompletePart>), InputError> {
    parse_tex_internal(tex, limits, display, extensions, registry, span_map, true)
}

#[allow(clippy::too_many_arguments)]
fn parse_tex_internal(
    tex: &str,
    limits: &Limits,
    display: bool,
    extensions: TexExtensions,
    registry: &ExtensionRegistry,
    span_map: Option<&ExpandedTex>,
    partial: bool,
) -> Result<(Expr, Vec<IncompletePart>), InputError> {
    if tex.len() as u64 > limits.max_input_bytes {
        return Err(InputError::limit(
            LimitKind::InputBytes,
            limits.max_input_bytes,
        ));
    }
    let mut parser = Parser::new(
        tex,
        tex,
        0,
        limits,
        ParseCtx {
            display,
            script_level: 0,
        },
        extensions,
        registry,
        span_map,
        partial,
    );
    let expr = parser.parse_sequence(None, false, true, false, 0)?;
    if parser.at < parser.src.len() {
        let ch = parser.peek().unwrap_or('?');
        if ch == '}' {
            return Err(parser.err("unexpected \"}\"", parser.at));
        }
        return Err(parser.err(format!("unexpected \"{ch}\""), parser.at));
    }
    Ok((expr, parser.incomplete))
}

#[derive(Clone, Copy, Debug)]
struct ParseCtx {
    display: bool,
    script_level: u8,
}

#[derive(Debug)]
struct ParsedAtom {
    expr: Expr,
    class: AtomClass,
}

enum Step {
    None,
    BreakHint(BreakHint),
    Style { display: bool, script_level: u8 },
    ColorSwitch(Color),
    Atom(Option<ParsedAtom>),
}

struct Parser<'a> {
    full: &'a str,
    src: &'a str,
    base: usize,
    at: usize,
    limits: &'a Limits,
    ctx: ParseCtx,
    extensions: TexExtensions,
    registry: &'a ExtensionRegistry,
    span_map: Option<&'a ExpandedTex>,
    partial: bool,
    incomplete: Vec<IncompletePart>,
}

impl<'a> Parser<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        full: &'a str,
        src: &'a str,
        base: usize,
        limits: &'a Limits,
        ctx: ParseCtx,
        extensions: TexExtensions,
        registry: &'a ExtensionRegistry,
        span_map: Option<&'a ExpandedTex>,
        partial: bool,
    ) -> Self {
        Self {
            full,
            src,
            base,
            at: 0,
            limits,
            ctx,
            extensions,
            registry,
            span_map,
            partial,
            incomplete: Vec::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.at..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.at += ch.len_utf8();
        Some(ch)
    }

    fn skip_spaces(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_ascii_whitespace() {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn err(&self, message: impl Into<String>, local_at: usize) -> InputError {
        InputError::parse(message, self.base + local_at, self.full)
    }

    fn err_range(
        &self,
        message: impl Into<String>,
        local_start: usize,
        local_end: usize,
    ) -> InputError {
        let start = self.base + local_start;
        let end = self.base + local_end.max(local_start);
        let mut error = InputError::at("parse", message, start, self.full);
        if let Some(span) = SourceSpan::new(start, end) {
            error = error.with_span(span);
        }
        error
    }

    fn invalid_argument(
        &self,
        command: &str,
        argument: &str,
        message: impl Into<String>,
        local_start: usize,
        local_end: usize,
    ) -> InputError {
        let start = self.base + local_start;
        let end = self.base + local_end.max(local_start);
        let mut error = InputError::at("invalid_argument", message, start, self.full).with_details(
            serde_json::json!({
                "command": command,
                "argument": argument,
            }),
        );
        if let Some(span) = SourceSpan::new(start, end) {
            error = error.with_span(span);
        }
        error
    }

    fn unsupported_argument(
        &self,
        command: &str,
        argument: &str,
        value: &str,
        message: impl Into<String>,
        local_start: usize,
        local_end: usize,
    ) -> InputError {
        let start = self.base + local_start;
        let end = self.base + local_end.max(local_start);
        let mut error = InputError::new("unsupported", message).with_details(serde_json::json!({
            "command": command,
            "argument": argument,
            "value": value,
        }));
        if let Some(span) = SourceSpan::new(start, end) {
            error = error.with_span(span);
        }
        error
    }

    fn spanned(&self, local_start: usize, expr: Expr) -> Expr {
        let start = self.base + local_start;
        let end = self.base + self.at.max(local_start);
        self.spanned_expanded(start, end, expr)
    }

    fn spanned_range(&self, local_start: usize, local_end: usize, expr: Expr) -> Expr {
        let start = self.base + local_start;
        let end = self.base + local_end.max(local_start);
        self.spanned_expanded(start, end, expr)
    }

    fn spanned_expanded(&self, start: usize, end: usize, expr: Expr) -> Expr {
        let span = SourceSpan::new(start, end);
        let span = match (span, self.span_map) {
            (Some(span), Some(map)) => Some(map.map_span(span)),
            (Some(span), None) => Some(span),
            (None, _) => None,
        };
        match span {
            Some(span) => Expr::Spanned {
                span,
                body: Box::new(expr),
            },
            None => expr,
        }
    }

    fn unsupported(&self, command: &str, local_at: usize) -> InputError {
        InputError::unsupported(command, self.base + local_at)
    }

    fn source_at_input_end(&self) -> bool {
        self.base.saturating_add(self.src.len()) >= self.full.len()
    }

    fn at_input_end(&self) -> bool {
        self.at >= self.src.len() && self.source_at_input_end()
    }

    fn mark(&mut self, code: &str, message: impl Into<String>, start: usize, end: usize) {
        let local_end = end.max(start);
        let start = self.base.saturating_add(start).min(self.full.len());
        let end = self
            .base
            .saturating_add(local_end)
            .min(self.full.len())
            .max(start);
        let part = IncompletePart::new(code, message, Some(SourceSpan { start, end }));
        if !self.incomplete.iter().any(|existing| {
            existing.code == part.code
                && existing.message == part.message
                && existing.span == part.span
        }) {
            self.incomplete.push(part);
        }
    }

    fn empty_expr(&mut self, local_at: usize) -> Expr {
        self.spanned_range(local_at, local_at, Expr::Row { atoms: Vec::new() })
    }

    fn resource(&self, kind: LimitKind, limit: u64) -> InputError {
        InputError::limit(kind, limit)
    }

    fn at_command(&self, name: &str) -> bool {
        if self.peek() != Some('\\') {
            return false;
        }
        let rest = &self.src[self.at + 1..];
        if !rest.starts_with(name) {
            return false;
        }
        !matches!(
            rest[name.len()..].chars().next(),
            Some(ch) if ch.is_ascii_alphabetic()
        )
    }

    fn at_right_command(&self) -> bool {
        self.at_command("right")
    }

    fn at_infix_command(&self) -> Option<&'static str> {
        if self.peek() != Some('\\') {
            return None;
        }
        for name in ["over", "choose", "atop"] {
            if self.at_command(name) {
                return Some(match name {
                    "over" => "over",
                    "choose" => "choose",
                    _ => "atop",
                });
            }
        }
        None
    }

    fn read_command(&mut self) -> Result<String, InputError> {
        let start = self.at;
        if self.bump() != Some('\\') {
            return Err(self.err("expected command", start));
        }
        if self.at >= self.src.len() {
            return Err(self.err("trailing backslash", start));
        }
        let ch = self.peek().unwrap_or('?');
        if ch.is_ascii_alphabetic() {
            let begin = self.at;
            while let Some(next) = self.peek() {
                if next.is_ascii_alphabetic() {
                    self.at += 1;
                } else {
                    break;
                }
            }
            Ok(self.src[begin..self.at].to_string())
        } else {
            self.bump();
            Ok(ch.to_string())
        }
    }

    fn with_ctx<T>(
        &mut self,
        ctx: ParseCtx,
        action: impl FnOnce(&mut Self) -> Result<T, InputError>,
    ) -> Result<T, InputError> {
        let saved = self.ctx;
        self.ctx = ctx;
        let result = action(self);
        self.ctx = saved;
        result
    }

    fn parse_sequence(
        &mut self,
        stop: Option<char>,
        stop_right: bool,
        allow_infix: bool,
        allow_middle: bool,
        depth: usize,
    ) -> Result<Expr, InputError> {
        if depth as u64 > self.limits.max_recursion_depth {
            return Err(self.resource(LimitKind::RecursionDepth, self.limits.max_recursion_depth));
        }
        let sequence_start = self.at;
        let mut atoms: Vec<ParsedAtom> = Vec::new();
        let mut pending_break: Option<BreakHint> = None;
        while self.at < self.src.len() {
            if stop_right && self.at_right_command() {
                break;
            }
            if allow_middle && self.at_command("middle") {
                break;
            }
            let Some(ch) = self.peek() else { break };
            if let Some(stop_ch) = stop
                && ch == stop_ch
            {
                break;
            }
            if ch == '}' {
                return Err(self.err("unexpected \"}\"", self.at));
            }
            if ch.is_ascii_whitespace() {
                self.skip_spaces();
                continue;
            }
            if ch == '^' || ch == '_' {
                return Err(self.err(format!("\"{ch}\" has no base"), self.at));
            }
            if let Some(infix) = self.at_infix_command() {
                if !allow_infix {
                    return Err(self.err("only one infix fraction operator per group", self.at));
                }
                let infix_start = self.at;
                self.at += 1 + infix.len();
                settle_bin_classes(&mut atoms);
                let left = finish_row(std::mem::take(&mut atoms));
                let right = self.parse_sequence(stop, stop_right, false, false, depth)?;
                let kind = match infix {
                    "over" => FracKind::Above,
                    "choose" => FracKind::Choose,
                    _ => FracKind::Atop,
                };
                let frac = self.spanned_range(
                    infix_start,
                    self.at,
                    Expr::Frac {
                        num: Box::new(left),
                        den: Box::new(right),
                        kind,
                        align: None,
                    },
                );
                atoms.push(ParsedAtom {
                    expr: frac,
                    class: AtomClass::Inner,
                });
                continue;
            }
            let atom_start = self.at;
            match self.parse_atom(depth)? {
                Step::None => continue,
                Step::BreakHint(hint) => {
                    pending_break = Some(hint);
                    continue;
                }
                Step::Style {
                    display,
                    script_level,
                } => {
                    let previous = self.ctx;
                    self.ctx = ParseCtx {
                        display,
                        script_level,
                    };
                    let rest =
                        self.parse_sequence(stop, stop_right, allow_infix, allow_middle, depth)?;
                    self.ctx = previous;
                    let mut expr = Expr::SizeMode {
                        body: Box::new(rest),
                        display,
                        script_level,
                    };
                    if let Some(hint) = pending_break.take() {
                        expr = Expr::BreakBefore {
                            hint,
                            body: Box::new(expr),
                        };
                    }
                    atoms.push(ParsedAtom {
                        expr,
                        class: AtomClass::Ord,
                    });
                    break;
                }
                Step::ColorSwitch(color) => {
                    let rest =
                        self.parse_sequence(stop, stop_right, allow_infix, allow_middle, depth)?;
                    let class = rest.class();
                    let mut expr = Expr::Color {
                        color,
                        body: Box::new(rest),
                    };
                    if let Some(hint) = pending_break.take() {
                        expr = Expr::BreakBefore {
                            hint,
                            body: Box::new(expr),
                        };
                    }
                    atoms.push(ParsedAtom { expr, class });
                    break;
                }
                Step::Atom(None) => continue,
                Step::Atom(Some(mut atom)) => {
                    let limits_override = self.read_limits();
                    let (sup, sub) = self.read_scripts(depth)?;
                    if sup.is_some() || sub.is_some() {
                        atom.expr = Expr::Scripts {
                            base: Box::new(atom.expr),
                            sup: sup.map(Box::new),
                            sub: sub.map(Box::new),
                            limits: limits_override,
                        };
                    }
                    if !matches!(atom.expr, Expr::Spanned { .. }) {
                        atom.expr = self.spanned_range(atom_start, self.at, atom.expr);
                    }
                    if let Some(hint) = pending_break.take() {
                        atom.expr = Expr::BreakBefore {
                            hint,
                            body: Box::new(atom.expr),
                        };
                    }
                    atoms.push(atom);
                }
            }
        }
        settle_bin_classes(&mut atoms);
        let expr = finish_row(atoms);
        if sequence_start < self.at && matches!(expr, Expr::Row { .. }) {
            Ok(self.spanned_range(sequence_start, self.at, expr))
        } else {
            Ok(expr)
        }
    }

    fn read_limits(&mut self) -> LimitsMode {
        let mut mode = LimitsMode::Auto;
        loop {
            self.skip_spaces();
            if self.at_command("limits") {
                self.at += 7;
                mode = LimitsMode::Forced;
                continue;
            }
            if self.at_command("nolimits") {
                self.at += 9;
                mode = LimitsMode::Suppressed;
                continue;
            }
            return mode;
        }
    }

    fn read_scripts(&mut self, depth: usize) -> Result<(Option<Expr>, Option<Expr>), InputError> {
        let mut sup: Option<Expr> = None;
        let mut sub: Option<Expr> = None;
        loop {
            self.skip_spaces();
            match self.peek() {
                Some('\'') => {
                    let mut count = 0usize;
                    while self.peek() == Some('\'') {
                        self.bump();
                        count += 1;
                    }
                    let prime = Expr::Symbol {
                        ch: '′',
                        class: AtomClass::Ord,
                        style: MathStyle::Roman,
                    };
                    let primes = if count == 1 {
                        prime
                    } else {
                        Expr::Row {
                            atoms: vec![prime; count],
                        }
                    };
                    sup = Some(match sup {
                        Some(existing) => Expr::Row {
                            atoms: vec![existing, primes],
                        },
                        None => primes,
                    });
                }
                Some('^') => {
                    let marker = self.at;
                    self.bump();
                    if sup.is_some() {
                        return Err(self.err("double superscript", marker));
                    }
                    sup = Some(self.parse_script_arg(depth + 1)?);
                }
                Some('_') => {
                    let marker = self.at;
                    self.bump();
                    if sub.is_some() {
                        return Err(self.err("double subscript", marker));
                    }
                    sub = Some(self.parse_script_arg(depth + 1)?);
                }
                _ => break,
            }
        }
        Ok((sup, sub))
    }

    fn script_ctx(&self) -> ParseCtx {
        ParseCtx {
            display: false,
            script_level: (self.ctx.script_level + 1).min(2),
        }
    }

    fn parse_script_arg(&mut self, depth: usize) -> Result<Expr, InputError> {
        let ctx = self.script_ctx();
        self.parse_argument(ctx, depth)
    }

    fn parse_argument(&mut self, ctx: ParseCtx, depth: usize) -> Result<Expr, InputError> {
        self.skip_spaces();
        if self.at >= self.src.len() {
            if self.partial && self.at_input_end() {
                self.mark(
                    "missing_argument",
                    "missing argument before end of input",
                    self.at,
                    self.at,
                );
                let at = self.at;
                return Ok(self.empty_expr(at));
            }
            return Err(self.err("missing argument", self.at));
        }
        let ch = self.peek().unwrap_or('?');
        if ch == '{' {
            return self.with_ctx(ctx, |parser| parser.parse_group(depth + 1));
        }
        if matches!(ch, '}' | '^' | '_' | '&') {
            return Err(self.err(format!("unexpected \"{ch}\""), self.at));
        }
        if ch == '\\' {
            let start = self.at;
            let expr = self.with_ctx(ctx, |parser| match parser.parse_atom(depth)? {
                Step::Atom(Some(atom)) => Ok(atom.expr),
                Step::Atom(None) | Step::None if parser.partial && parser.at_input_end() => {
                    let at = parser.at;
                    Ok(parser.empty_expr(at))
                }
                Step::Atom(None) | Step::None => Err(parser.err("missing argument", start)),
                Step::BreakHint(_) => {
                    Err(parser.err("break control must be followed by an atom", start))
                }
                Step::Style { .. } | Step::ColorSwitch(_) => {
                    Err(parser.err("style command is not an argument", start))
                }
            })?;
            if matches!(expr, Expr::Spanned { .. }) {
                return Ok(expr);
            }
            return Ok(self.spanned_range(start, self.at, expr));
        }
        let start = self.at;
        self.bump();
        if !ch.is_ascii() {
            return Err(self.err(
                "Unicode input is only supported inside \\text{}",
                self.at - ch.len_utf8(),
            ));
        }
        Ok(self.spanned_range(start, self.at, symbol_expr(ch)))
    }

    fn parse_group(&mut self, depth: usize) -> Result<Expr, InputError> {
        self.skip_spaces();
        let open_at = self.at;
        if self.peek() != Some('{') {
            return Err(self.err("expected \"{\"", self.at));
        }
        self.bump();
        let expr = self.parse_sequence(Some('}'), false, true, false, depth)?;
        if self.peek() != Some('}') {
            if self.partial && self.at_input_end() {
                self.mark(
                    "unclosed_group",
                    "unclosed \"{\" before end of input",
                    open_at,
                    self.at,
                );
            } else {
                return Err(self.err("unclosed \"{\"", open_at));
            }
        } else {
            self.bump();
        }
        if matches!(expr, Expr::Spanned { .. }) {
            Ok(expr)
        } else {
            Ok(self.spanned_range(open_at, self.at, expr))
        }
    }

    fn parse_raw_group(&mut self) -> Result<String, InputError> {
        self.skip_spaces();
        let open_at = self.at;
        if self.peek() != Some('{') {
            if self.partial && self.at_input_end() {
                self.mark(
                    "missing_argument",
                    "missing \"{\" before end of input",
                    open_at,
                    self.at,
                );
                return Ok(String::new());
            }
            return Err(self.err("expected \"{\"", self.at));
        }
        self.at += 1;
        let mut depth = 1i32;
        let mut out = String::new();
        while let Some(ch) = self.peek() {
            self.at += ch.len_utf8();
            match ch {
                '\\' => {
                    let Some(next) = self.peek() else {
                        if self.partial && self.at_input_end() {
                            self.mark(
                                "unclosed_group",
                                "unclosed \"{\" before end of input",
                                open_at,
                                self.at,
                            );
                            return Ok(out);
                        }
                        return Err(self.err("trailing backslash", self.at));
                    };
                    self.at += next.len_utf8();
                    if "{}%$&_#\\".contains(next) {
                        out.push(next);
                    } else {
                        out.push('\\');
                        out.push(next);
                    }
                }
                '{' => {
                    depth += 1;
                    out.push(ch);
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(out);
                    }
                    out.push(ch);
                }
                _ => out.push(ch),
            }
        }
        if self.partial && self.at_input_end() {
            self.mark(
                "unclosed_group",
                "unclosed \"{\" before end of input",
                open_at,
                self.at,
            );
            return Ok(out);
        }
        Err(self.err("unclosed \"{\"", open_at))
    }

    fn parse_verbatim_group(&mut self) -> Result<String, InputError> {
        self.skip_spaces();
        let open_at = self.at;
        if self.peek() != Some('{') {
            if self.partial && self.at_input_end() {
                self.mark(
                    "missing_argument",
                    "missing \"{\" before end of input",
                    open_at,
                    self.at,
                );
                return Ok(String::new());
            }
            return Err(self.err("expected \"{\"", self.at));
        }
        self.at += 1;
        let content_start = self.at;
        let mut depth = 1i32;
        while let Some(ch) = self.peek() {
            match ch {
                '\\' => {
                    self.at += 1;
                    if self.at < self.src.len() {
                        let next = self.peek().unwrap_or(' ');
                        self.at += next.len_utf8();
                    }
                }
                '{' => {
                    depth += 1;
                    self.at += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let value = self.src[content_start..self.at].to_string();
                        self.at += 1;
                        return Ok(value);
                    }
                    self.at += 1;
                }
                _ => self.at += ch.len_utf8(),
            }
        }
        if self.partial && self.at_input_end() {
            let value = self.src[content_start..self.at].to_string();
            self.mark(
                "unclosed_group",
                "unclosed \"{\" before end of input",
                open_at,
                self.at,
            );
            return Ok(value);
        }
        Err(self.err("unclosed \"{\"", open_at))
    }

    fn read_delimiter(&mut self, command: &str) -> Result<Option<char>, InputError> {
        self.skip_spaces();
        let Some(ch) = self.peek() else {
            if self.partial && self.at_input_end() {
                self.mark(
                    "missing_argument",
                    format!("\\{command} has no delimiter before end of input"),
                    self.at,
                    self.at,
                );
                return Ok(None);
            }
            return Err(self.err(format!("\\{command} has no delimiter"), self.at));
        };
        if ch == '\\' {
            let start = self.at;
            if self.partial && self.at + 1 >= self.src.len() && self.source_at_input_end() {
                self.at = self.src.len();
                self.mark(
                    "incomplete_command",
                    format!("incomplete delimiter command after \\{command} before end of input"),
                    start,
                    self.at,
                );
                return Ok(None);
            }
            let name = self.read_command()?;
            let Some(glyph) = vocabulary::delimiter_glyph(&name) else {
                if self.partial && self.at_input_end() && vocabulary::is_delimiter_prefix(&name) {
                    self.mark(
                        "incomplete_command",
                        format!(
                            "incomplete delimiter command \\{name} after \\{command} before end of input"
                        ),
                        start,
                        self.at,
                    );
                    return Ok(None);
                }
                return Err(self.err(format!("unknown delimiter \\{name}"), start));
            };
            return Ok(Some(glyph));
        }
        self.bump();
        if ch == '.' {
            Ok(None)
        } else if is_ascii_delimiter(ch) {
            Ok(Some(ch))
        } else {
            Err(self.err(
                format!("unknown delimiter \"{ch}\""),
                self.at - ch.len_utf8(),
            ))
        }
    }

    fn parse_atom(&mut self, depth: usize) -> Result<Step, InputError> {
        if self.at >= self.src.len() {
            return Err(self.err("missing atom", self.at));
        }
        let ch = self.peek().unwrap_or('?');
        if ch == '{' {
            let body = self.parse_group(depth + 1)?;
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: body,
                class: AtomClass::Ord,
            })));
        }
        if ch == '~' {
            self.bump();
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::Space { em: 1.0 / 3.0 },
                class: AtomClass::Ord,
            })));
        }
        if ch == '\\' {
            return self.parse_command(depth);
        }
        if !ch.is_ascii() {
            return Err(self.err("Unicode input is only supported inside \\text{}", self.at));
        }
        self.bump();
        if matches!(ch, '}' | '^' | '_' | '&' | '\\') {
            return Err(self.err(format!("unexpected \"{ch}\""), self.at - 1));
        }
        let expr = symbol_expr(ch);
        let class = expr.class();
        Ok(Step::Atom(Some(ParsedAtom { expr, class })))
    }

    fn parse_command(&mut self, depth: usize) -> Result<Step, InputError> {
        let command_start = self.at;
        if self.partial
            && self.peek() == Some('\\')
            && self.at + 1 >= self.src.len()
            && self.base.saturating_add(self.src.len()) >= self.full.len()
        {
            self.at = self.src.len();
            self.mark(
                "incomplete_command",
                "incomplete command before end of input",
                command_start,
                self.at,
            );
            return Ok(Step::None);
        }
        let command = self.read_command()?;
        let command_str = command.as_str();
        let command_at_input_end = self.at_input_end();
        if let Some((display, script_level)) = parse_style_command(command_str, self.ctx) {
            return Ok(Step::Style {
                display,
                script_level,
            });
        }
        if let Some(factor) = vocabulary::spacing_factor(command_str) {
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::Space { em: factor },
                class: AtomClass::Ord,
            })));
        }
        if command_str == "limits" || command_str == "nolimits" {
            return Ok(Step::None);
        }
        if command_str == "nobreak" {
            return Ok(Step::BreakHint(BreakHint::Forbidden));
        }
        if command_str == "allowbreak" {
            return Ok(Step::BreakHint(BreakHint::Allowed));
        }
        let big = if vocabulary::big_delimiter_scale(command_str).is_some() {
            Some((command_str.to_string(), None))
        } else if let Some(base) = command_str
            .strip_suffix('l')
            .or_else(|| command_str.strip_suffix('r'))
            .or_else(|| command_str.strip_suffix('m'))
        {
            if vocabulary::big_delimiter_scale(base).is_some() {
                let modifier = command_str.chars().last();
                Some((base.to_string(), modifier))
            } else {
                None
            }
        } else {
            None
        };
        if let Some((base, modifier)) = big {
            let delimiter = self.read_delimiter(&base)?;
            let Some(delimiter) = delimiter else {
                if self.partial && self.at_input_end() {
                    return Ok(Step::None);
                }
                return Err(self.err(format!("\\{base} needs a delimiter"), command_start));
            };
            let scale = vocabulary::big_delimiter_scale(&base).unwrap_or(1.0);
            let class = match modifier {
                Some('l') => AtomClass::Open,
                Some('r') => AtomClass::Close,
                Some('m') => AtomClass::Rel,
                _ => vocabulary::char_class(delimiter),
            };
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::FixedDelim {
                    glyph: delimiter,
                    scale,
                    class,
                },
                class,
            })));
        }
        if let Some(value) = vocabulary::text_symbol(command_str) {
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::Text {
                    value: value.to_string(),
                    style: TextStyle::NORMAL,
                },
                class: AtomClass::Ord,
            })));
        }
        if let Some(resolved) = self.registry.resolve_binding(InputFormat::Tex, command_str)
            && self.extension_pack_enabled(resolved.pack_id)
            && let Some(step) =
                self.parse_extension_binding(&resolved, command_start, command_str, depth)?
        {
            return Ok(step);
        }
        match command_str {
            "frac" | "dfrac" | "tfrac" => {
                let kind = match command_str {
                    "dfrac" => FracKind::Display,
                    "tfrac" => FracKind::Text,
                    _ => FracKind::Normal,
                };
                let child = ParseCtx {
                    display: false,
                    script_level: self.ctx.script_level,
                };
                let num = self.parse_argument(child, depth + 1)?;
                let den = self.parse_argument(child, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Frac {
                        num: Box::new(num),
                        den: Box::new(den),
                        kind,
                        align: None,
                    },
                    class: AtomClass::Inner,
                })));
            }
            "binom" | "dbinom" | "tbinom" => {
                let kind = match command_str {
                    "dbinom" => FracKind::DisplayBinom,
                    "tbinom" => FracKind::TextBinom,
                    _ => FracKind::Binom,
                };
                let child = ParseCtx {
                    display: false,
                    script_level: self.ctx.script_level,
                };
                let num = self.parse_argument(child, depth + 1)?;
                let den = self.parse_argument(child, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Frac {
                        num: Box::new(num),
                        den: Box::new(den),
                        kind,
                        align: None,
                    },
                    class: AtomClass::Inner,
                })));
            }
            "cfrac" => {
                self.skip_spaces();
                let mut align = Align::Center;
                if self.peek() == Some('[') {
                    let open_at = self.at;
                    self.at += 1;
                    let close = self.src[self.at..].find(']');
                    let raw = if let Some(close) = close {
                        let raw = self.src[self.at..self.at + close].trim().to_string();
                        self.at += close + 1;
                        raw
                    } else if self.partial && (self.at_input_end() || self.source_at_input_end()) {
                        let raw = self.src[self.at..].trim().to_string();
                        self.at = self.src.len();
                        self.mark(
                            "unclosed_group",
                            "unclosed \"[\" before end of input",
                            open_at,
                            self.at,
                        );
                        raw
                    } else {
                        return Err(self.err_range(
                            "unclosed \"[\" after \\cfrac",
                            open_at,
                            self.src.len(),
                        ));
                    };
                    align = match raw.as_str() {
                        "l" => Align::Left,
                        "c" => Align::Center,
                        "r" => Align::Right,
                        " " | "" if self.partial && close.is_none() => Align::Center,
                        _ => {
                            return Err(self.err_range(
                                "\\cfrac accepts [l], [c] or [r]",
                                open_at,
                                self.at,
                            ));
                        }
                    };
                }
                let child = ParseCtx {
                    display: false,
                    script_level: self.ctx.script_level,
                };
                let num = self.parse_argument(child, depth + 1)?;
                let den = self.parse_argument(child, depth + 1)?;
                let expr = Expr::Frac {
                    num: Box::new(num),
                    den: Box::new(den),
                    kind: FracKind::Display,
                    align: Some(align),
                };
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: self.spanned(command_start, expr),
                    class: AtomClass::Inner,
                })));
            }
            "genfrac" => {
                let raw_group = |parser: &mut Self| -> Result<(String, bool), InputError> {
                    let marks_before = parser.incomplete.len();
                    let raw = parser.parse_raw_group()?;
                    Ok((raw, parser.incomplete.len() > marks_before))
                };
                let left_start = self.at;
                let (left_raw, left_incomplete) = raw_group(self)?;
                let left_end = self.at;
                let right_start = self.at;
                let (right_raw, right_incomplete) = raw_group(self)?;
                let right_end = self.at;
                let thickness_start = self.at;
                let (thickness_raw, thickness_incomplete) = raw_group(self)?;
                let thickness_end = self.at;
                let style_start = self.at;
                let (style_raw, style_incomplete) = raw_group(self)?;
                let style_end = self.at;
                let left = match self.parse_genfrac_delimiter(
                    command_str,
                    "left",
                    &left_raw,
                    left_start,
                    left_end,
                ) {
                    Ok(value) => value,
                    Err(_) if left_incomplete => None,
                    Err(error) => return Err(error),
                };
                let right = match self.parse_genfrac_delimiter(
                    command_str,
                    "right",
                    &right_raw,
                    right_start,
                    right_end,
                ) {
                    Ok(value) => value,
                    Err(_) if right_incomplete => None,
                    Err(error) => return Err(error),
                };
                let thickness = match self.parse_genfrac_thickness(
                    thickness_raw.trim(),
                    thickness_start,
                    thickness_end,
                ) {
                    Ok(value) => value,
                    Err(_) if thickness_incomplete => None,
                    Err(error) => return Err(error),
                };
                let style = match self.parse_genfrac_style(style_raw.trim(), style_start, style_end)
                {
                    Ok(value) => value,
                    Err(_) if style_incomplete => GenfracStyle {
                        forced_display: None,
                        script_level: None,
                    },
                    Err(error) => return Err(error),
                };
                let child = ParseCtx {
                    display: false,
                    script_level: self.ctx.script_level,
                };
                let num = self.parse_argument(child, depth + 1)?;
                let den = self.parse_argument(child, depth + 1)?;
                let frac = Expr::Frac {
                    num: Box::new(num),
                    den: Box::new(den),
                    kind: FracKind::Genfrac {
                        bar: thickness.map(|value| value > 0.0).unwrap_or(true),
                        rule_thickness: thickness,
                        left,
                        right,
                        forced_display: style.forced_display,
                    },
                    align: None,
                };
                let frac = self.spanned_range(command_start, self.at, frac);
                let expr = match style.script_level {
                    Some(script_level) => Expr::SizeMode {
                        body: Box::new(frac),
                        display: false,
                        script_level,
                    },
                    None => frac,
                };
                let expr = if style.script_level.is_some() {
                    self.spanned(command_start, expr)
                } else {
                    expr
                };
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Inner,
                })));
            }
            "sqrt" => {
                self.skip_spaces();
                let mut degree: Option<Box<Expr>> = None;
                if self.peek() == Some('[') {
                    let open_at = self.at;
                    self.at += 1;
                    let degree_ctx = ParseCtx {
                        display: false,
                        script_level: (self.ctx.script_level + 1).min(2),
                    };
                    let parsed = self.with_ctx(degree_ctx, |parser| {
                        parser.parse_sequence(Some(']'), false, true, false, depth + 1)
                    })?;
                    if self.peek() != Some(']') {
                        if self.partial && self.at_input_end() {
                            self.mark(
                                "unclosed_group",
                                "unclosed \"[\" before end of input",
                                open_at,
                                self.at,
                            );
                        } else {
                            return Err(self.err("unclosed \"[\"", open_at));
                        }
                    } else {
                        self.at += 1;
                    }
                    degree = Some(Box::new(parsed));
                }
                let body = self.parse_argument(self.ctx, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Radical {
                        degree,
                        body: Box::new(body),
                    },
                    class: AtomClass::Ord,
                })));
            }
            "begin" => {
                let body = self.parse_environment(command_start, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: body,
                    class: AtomClass::Ord,
                })));
            }
            "end" => {
                return Err(self.err("\\end without \\begin", command_start));
            }
            "operator" | "operatorname" => {
                let default_limits = command_str == "operatorname" && self.peek() == Some('*') && {
                    self.bump();
                    true
                };
                let raw = self.parse_raw_group()?;
                let name = raw.trim().to_string();
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::OpName {
                        name,
                        default_limits,
                        class: AtomClass::Op,
                    },
                    class: AtomClass::Op,
                })));
            }
            "text" | "textrm" | "textnormal" | "mbox" | "textup" => {
                let raw = self.parse_raw_group()?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Text {
                        value: expand_text_commands(&raw),
                        style: TextStyle::NORMAL,
                    },
                    class: AtomClass::Ord,
                })));
            }
            "textbf" => {
                let raw = self.parse_raw_group()?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Text {
                        value: expand_text_commands(&raw),
                        style: TextStyle {
                            bold: true,
                            ..TextStyle::NORMAL
                        },
                    },
                    class: AtomClass::Ord,
                })));
            }
            "textit" => {
                let raw = self.parse_raw_group()?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Text {
                        value: expand_text_commands(&raw),
                        style: TextStyle {
                            italic: true,
                            ..TextStyle::NORMAL
                        },
                    },
                    class: AtomClass::Ord,
                })));
            }
            "texttt" => {
                let raw = self.parse_raw_group()?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Text {
                        value: expand_text_commands(&raw),
                        style: TextStyle {
                            mono: true,
                            ..TextStyle::NORMAL
                        },
                    },
                    class: AtomClass::Ord,
                })));
            }
            "mathrm" | "mathbf" | "mathit" | "mathsf" | "mathtt" | "mathbb" | "mathcal"
            | "mathscr" | "mathfrak" => {
                let style = match command_str {
                    "mathrm" => MathStyle::Roman,
                    "mathbf" => MathStyle::Bold,
                    "mathit" => MathStyle::Italic,
                    "mathsf" => MathStyle::SansSerif,
                    "mathtt" => MathStyle::Typewriter,
                    "mathbb" => MathStyle::Blackboard,
                    "mathfrak" => MathStyle::Fraktur,
                    _ => MathStyle::Calligraphic,
                };
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let class = body.class();
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::FontStyle {
                        body: Box::new(body),
                        style,
                    },
                    class,
                })));
            }
            "boldsymbol" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let class = body.class();
                let expr = self.spanned(
                    command_start,
                    Expr::FontStyle {
                        body: Box::new(body),
                        style: MathStyle::BoldItalic,
                    },
                );
                return Ok(Step::Atom(Some(ParsedAtom { expr, class })));
            }
            "lang" | "rang" => {
                let Some(symbol) = vocabulary::symbol(command_str) else {
                    return Err(self.unsupported(command_str, command_start));
                };
                let Some(glyph) = single_char(symbol) else {
                    return Err(self.unsupported(command_str, command_start));
                };
                let class = vocabulary::char_class(glyph);
                let expr = self.spanned(
                    command_start,
                    Expr::Symbol {
                        ch: glyph,
                        class,
                        style: MathStyle::Roman,
                    },
                );
                return Ok(Step::Atom(Some(ParsedAtom { expr, class })));
            }
            "left" => {
                let left = self.read_delimiter("left")?;
                let body = self.parse_sequence(None, true, true, true, depth + 1)?;
                let mut middle = Vec::new();
                while self.at_command("middle") {
                    let middle_start = self.at;
                    self.read_command()?;
                    let delimiter = self.read_delimiter("middle")?;
                    let Some(glyph) = delimiter else {
                        if self.partial && self.at_input_end() {
                            break;
                        }
                        return Err(self.err_range(
                            "\\middle needs a visible delimiter",
                            middle_start,
                            self.at,
                        ));
                    };
                    let segment = self.parse_sequence(None, true, true, true, depth + 1)?;
                    middle.push(DelimMiddle {
                        delim: DelimSpec::auto(Some(glyph)),
                        body: Box::new(segment),
                    });
                }
                if !self.at_right_command() {
                    if self.partial && self.at_input_end() {
                        self.mark(
                            "unclosed_left_right",
                            "\\left has no matching \\right before end of input",
                            command_start,
                            self.at,
                        );
                    } else {
                        return Err(self.err_range(
                            "\\left has no matching \\right",
                            command_start,
                            self.at,
                        ));
                    }
                }
                let right = if self.at_right_command() {
                    self.read_command()?;
                    self.read_delimiter("right")?
                } else {
                    None
                };
                let expr = Expr::Delim {
                    left: DelimSpec::auto(left),
                    body: Box::new(body),
                    right: DelimSpec::auto(right),
                    middle,
                };
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: self.spanned(command_start, expr),
                    class: AtomClass::Inner,
                })));
            }
            "right" => {
                return Err(self.err_range("\\right without \\left", command_start, self.at));
            }
            "middle" => {
                return Err(self.err_range(
                    "\\middle outside \\left...\\right",
                    command_start,
                    self.at,
                ));
            }
            "overline" => return self.parse_accent(AccentKind::Overline, depth),
            "underline" => return self.parse_accent(AccentKind::Underline, depth),
            "bar" => return self.parse_accent(AccentKind::Bar, depth),
            "vec" => return self.parse_accent(AccentKind::Vec, depth),
            "dot" => return self.parse_accent(AccentKind::Dot { count: 1 }, depth),
            "ddot" => return self.parse_accent(AccentKind::Dot { count: 2 }, depth),
            "dddot" => return self.parse_accent(AccentKind::Dot { count: 3 }, depth),
            "hat" | "widehat" | "tilde" | "widetilde" | "acute" | "grave" | "breve" | "check"
            | "mathring" => {
                let canonical = match command_str {
                    "widehat" => "hat",
                    "widetilde" => "tilde",
                    other => other,
                };
                let Some(glyph) = vocabulary::accent_glyph(canonical) else {
                    return Err(self.unsupported(command_str, command_start));
                };
                let wide = matches!(command_str, "widehat" | "widetilde");
                let kind = if wide {
                    AccentKind::StretchAbove(glyph)
                } else {
                    AccentKind::Above(glyph)
                };
                return self.parse_accent(kind, depth);
            }
            "overrightarrow" => return self.parse_accent(AccentKind::StretchAbove('→'), depth),
            "overleftarrow" => return self.parse_accent(AccentKind::StretchAbove('←'), depth),
            "overleftrightarrow" => {
                return self.parse_accent(AccentKind::StretchAbove('↔'), depth);
            }
            "overbrace" | "underbrace" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let over = command_str == "overbrace";
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Brace {
                        body: Box::new(body),
                        annotation: None,
                        over,
                    },
                    class: AtomClass::Ord,
                })));
            }
            "overset" | "underset" | "stackrel" => {
                let annotation_ctx = ParseCtx {
                    display: false,
                    script_level: (self.ctx.script_level + 1).min(2),
                };
                let annotation = self.parse_argument(annotation_ctx, depth + 1)?;
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let class = if command_str == "stackrel" {
                    AtomClass::Rel
                } else {
                    AtomClass::Ord
                };
                let expr = if command_str == "underset" {
                    Expr::Underset {
                        under: Box::new(annotation),
                        body: Box::new(body),
                        class,
                    }
                } else {
                    Expr::Overset {
                        over: Box::new(annotation),
                        body: Box::new(body),
                        class,
                    }
                };
                return Ok(Step::Atom(Some(ParsedAtom { expr, class })));
            }
            "boxed" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Boxed {
                        body: Box::new(body),
                    },
                    class: AtomClass::Ord,
                })));
            }
            "fbox" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let expr = self.spanned(
                    command_start,
                    Expr::Boxed {
                        body: Box::new(body),
                    },
                );
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Ord,
                })));
            }
            "colorbox" => {
                let marks_before = self.incomplete.len();
                let spec = self.parse_raw_group()?;
                let spec_incomplete = self.incomplete.len() > marks_before;
                let Some(color) = vocabulary::parse_color(&spec) else {
                    if self.partial && spec_incomplete && vocabulary::is_color_prefix(&spec) {
                        return Ok(Step::None);
                    }
                    return Err(self.err_range(
                        format!("unknown color \"{}\"", spec.trim()),
                        command_start,
                        self.at,
                    ));
                };
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let expr = self.spanned(
                    command_start,
                    Expr::ColorBox {
                        color,
                        body: Box::new(body),
                    },
                );
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Ord,
                })));
            }
            "cancel" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Cancel {
                        body: Box::new(body),
                        kind: StrikeKind::Single,
                    },
                    class: AtomClass::Ord,
                })));
            }
            "bcancel" | "xcancel" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let kind = if command_str == "bcancel" {
                    StrikeKind::Reverse
                } else {
                    StrikeKind::Cross
                };
                let expr = self.spanned(
                    command_start,
                    Expr::Cancel {
                        body: Box::new(body),
                        kind,
                    },
                );
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Ord,
                })));
            }
            "phantom" | "hphantom" | "vphantom" => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let mode = match command_str {
                    "hphantom" => PhantomMode::Horizontal,
                    "vphantom" => PhantomMode::Vertical,
                    _ => PhantomMode::Full,
                };
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Phantom {
                        body: Box::new(body),
                        mode,
                    },
                    class: AtomClass::Ord,
                })));
            }
            "smash" => {
                self.skip_spaces();
                let mut mode = SmashMode::Both;
                if self.peek() == Some('[') {
                    let open_at = self.at;
                    self.at += 1;
                    let close = self.src[self.at..].find(']');
                    let raw = if let Some(close) = close {
                        let raw = self.src[self.at..self.at + close].trim().to_string();
                        self.at += close + 1;
                        raw
                    } else if self.partial && (self.at_input_end() || self.source_at_input_end()) {
                        let raw = self.src[self.at..].trim().to_string();
                        self.at = self.src.len();
                        self.mark(
                            "unclosed_group",
                            "unclosed \"[\" before end of input",
                            open_at,
                            self.at,
                        );
                        raw
                    } else {
                        return Err(self.err("unclosed \"[\" after \\smash", open_at));
                    };
                    mode = match raw.as_str() {
                        "t" => SmashMode::Top,
                        "b" => SmashMode::Bottom,
                        " " | "" if self.partial && close.is_none() => SmashMode::Both,
                        _ => return Err(self.err("\\smash accepts [t] or [b]", open_at)),
                    };
                }
                let body = self.parse_argument(self.ctx, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Smash {
                        body: Box::new(body),
                        mode,
                    },
                    class: AtomClass::Ord,
                })));
            }
            "pmod" => {
                let inner = self.parse_argument(self.ctx, depth + 1)?;
                let atoms = vec![
                    Expr::Space { em: 0.5 },
                    Expr::Symbol {
                        ch: '(',
                        class: AtomClass::Ord,
                        style: MathStyle::Roman,
                    },
                    Expr::OpName {
                        name: "mod".to_string(),
                        default_limits: false,
                        class: AtomClass::Ord,
                    },
                    Expr::Space { em: 0.22 },
                    inner,
                    Expr::Symbol {
                        ch: ')',
                        class: AtomClass::Ord,
                        style: MathStyle::Roman,
                    },
                ];
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Row { atoms },
                    class: AtomClass::Ord,
                })));
            }
            "bmod" => {
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::OpName {
                        name: "mod".to_string(),
                        default_limits: false,
                        class: AtomClass::Bin,
                    },
                    class: AtomClass::Bin,
                })));
            }
            "substack" => {
                let raw = self.parse_verbatim_group()?;
                let expr = self.parse_substack_rows(&raw, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Ord,
                })));
            }
            "mathord" | "mathbin" | "mathrel" | "mathopen" | "mathclose" | "mathpunct"
            | "mathinner" => {
                let class = match command_str {
                    "mathord" => AtomClass::Ord,
                    "mathbin" => AtomClass::Bin,
                    "mathrel" => AtomClass::Rel,
                    "mathopen" => AtomClass::Open,
                    "mathclose" => AtomClass::Close,
                    "mathpunct" => AtomClass::Punct,
                    _ => AtomClass::Inner,
                };
                let body = self.parse_argument(self.ctx, depth + 1)?;
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Class {
                        class,
                        body: Box::new(body),
                    },
                    class,
                })));
            }
            "color" => {
                let marks_before = self.incomplete.len();
                let spec = self.parse_raw_group()?;
                let spec_incomplete = self.incomplete.len() > marks_before;
                let Some(color) = vocabulary::parse_color(&spec) else {
                    if self.partial && spec_incomplete && vocabulary::is_color_prefix(&spec) {
                        return Ok(Step::None);
                    }
                    return Err(
                        self.err(format!("unknown color \"{}\"", spec.trim()), command_start)
                    );
                };
                return Ok(Step::ColorSwitch(color));
            }
            "textcolor" => {
                let marks_before = self.incomplete.len();
                let spec = self.parse_raw_group()?;
                let spec_incomplete = self.incomplete.len() > marks_before;
                let Some(color) = vocabulary::parse_color(&spec) else {
                    if self.partial && spec_incomplete && vocabulary::is_color_prefix(&spec) {
                        return Ok(Step::None);
                    }
                    return Err(
                        self.err(format!("unknown color \"{}\"", spec.trim()), command_start)
                    );
                };
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let class = body.class();
                return Ok(Step::Atom(Some(ParsedAtom {
                    expr: Expr::Color {
                        color,
                        body: Box::new(body),
                    },
                    class,
                })));
            }
            _ => {}
        }
        if vocabulary::is_large_operator(command_str) {
            let Some(symbol) = vocabulary::symbol(command_str) else {
                return Err(self.unsupported(command_str, command_start));
            };
            let Some(op) = single_char(symbol) else {
                return Err(self.unsupported(command_str, command_start));
            };
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::BigOp {
                    op,
                    default_limits: true,
                },
                class: AtomClass::Op,
            })));
        }
        if let Some(symbol) = vocabulary::integral_operator(command_str) {
            let Some(op) = single_char(symbol) else {
                return Err(self.unsupported(command_str, command_start));
            };
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::BigOp {
                    op,
                    default_limits: false,
                },
                class: AtomClass::Op,
            })));
        }
        if let Some(text) = vocabulary::limit_operator(command_str) {
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::OpName {
                    name: text.to_string(),
                    default_limits: true,
                    class: AtomClass::Op,
                },
                class: AtomClass::Op,
            })));
        }
        if let Some(text) = vocabulary::function_operator(command_str) {
            return Ok(Step::Atom(Some(ParsedAtom {
                expr: Expr::OpName {
                    name: text.to_string(),
                    default_limits: false,
                    class: AtomClass::Op,
                },
                class: AtomClass::Op,
            })));
        }
        let Some(symbol) = vocabulary::symbol(command_str) else {
            if self.partial
                && command_at_input_end
                && self
                    .registry
                    .resolve_binding(InputFormat::Tex, command_str)
                    .is_none()
                && (is_parser_command_prefix(command_str)
                    || vocabulary::is_command_prefix(command_str)
                    || self
                        .registry
                        .any_binding_starts_with(InputFormat::Tex, command_str))
            {
                self.mark(
                    "incomplete_command",
                    format!("incomplete command \\{command_str} before end of input"),
                    command_start,
                    self.at,
                );
                return Ok(Step::None);
            }
            return Err(self.unsupported(command_str, command_start));
        };
        let Some(glyph) = single_char(symbol) else {
            return Err(self.unsupported(command_str, command_start));
        };
        let class =
            vocabulary::symbol_class(command_str).unwrap_or_else(|| vocabulary::char_class(glyph));
        Ok(Step::Atom(Some(ParsedAtom {
            expr: Expr::Symbol {
                ch: glyph,
                class,
                style: command_symbol_style(glyph),
            },
            class,
        })))
    }

    fn extension_pack_enabled(&self, pack_id: &str) -> bool {
        match pack_id {
            "amsmath" => self.extensions.contains(TexExtensions::AMSMATH),
            "mathtools" => self.extensions.contains(TexExtensions::MATHTOOLS),
            "common-math" => true,
            "tex-declarations" => self.extensions.contains(TexExtensions::TEX_DECLARATIONS),
            _ => true,
        }
    }

    fn parse_extension_binding(
        &mut self,
        resolved: &ResolvedExtension<'_>,
        command_start: usize,
        command_str: &str,
        depth: usize,
    ) -> Result<Option<Step>, InputError> {
        match resolved.target {
            ExtensionTarget::Symbol { .. } => {
                let Some(symbol) = resolved.symbol else {
                    return Err(self.unsupported(command_str, command_start));
                };
                let class = atom_class_from_role(symbol.role);
                let expr = self.spanned(
                    command_start,
                    Expr::Symbol {
                        ch: symbol.glyph,
                        class,
                        style: MathStyle::Roman,
                    },
                );
                Ok(Some(Step::Atom(Some(ParsedAtom { expr, class }))))
            }
            ExtensionTarget::Template { id } => {
                let Some(template) = self.registry.resolve_fenced_fraction(id) else {
                    return Err(self.unsupported(command_str, command_start));
                };
                let numerator = self.parse_argument(self.ctx, depth + 1)?;
                let denominator = self.parse_argument(self.ctx, depth + 1)?;
                let expr = self.spanned(
                    command_start,
                    Expr::Frac {
                        num: Box::new(numerator),
                        den: Box::new(denominator),
                        kind: FracKind::Genfrac {
                            bar: template.bar,
                            rule_thickness: None,
                            left: Some(template.left),
                            right: Some(template.right),
                            forced_display: None,
                        },
                        align: None,
                    },
                );
                Ok(Some(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Inner,
                }))))
            }
            ExtensionTarget::Lap { align } => {
                let body = self.parse_argument(self.ctx, depth + 1)?;
                let align = match align {
                    mathwright_ir::Alignment::Left => Align::Left,
                    mathwright_ir::Alignment::Center => Align::Center,
                    mathwright_ir::Alignment::Right => Align::Right,
                };
                let expr = self.spanned(
                    command_start,
                    Expr::Lap {
                        body: Box::new(body),
                        align,
                    },
                );
                Ok(Some(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Ord,
                }))))
            }
            ExtensionTarget::StretchyArrow { symbol } => {
                let annotation_ctx = ParseCtx {
                    display: false,
                    script_level: (self.ctx.script_level + 1).min(2),
                };
                let below = self.parse_optional_bracket_argument(annotation_ctx, depth + 1)?;
                let above = self.parse_argument(annotation_ctx, depth + 1)?;
                let expr = self.spanned(
                    command_start,
                    Expr::StretchyArrow {
                        symbol: *symbol,
                        above: Box::new(above),
                        below: below.map(Box::new),
                    },
                );
                Ok(Some(Step::Atom(Some(ParsedAtom {
                    expr,
                    class: AtomClass::Rel,
                }))))
            }
        }
    }

    fn parse_optional_bracket_argument(
        &mut self,
        ctx: ParseCtx,
        depth: usize,
    ) -> Result<Option<Expr>, InputError> {
        self.skip_spaces();
        if self.peek() != Some('[') {
            return Ok(None);
        }
        let open_at = self.at;
        self.at += 1;
        let content_start = self.at;
        let mut brace_depth = 0usize;
        while let Some(ch) = self.peek() {
            match ch {
                '\\' => {
                    self.bump();
                    if self.peek().is_some() {
                        self.bump();
                    }
                }
                '{' => {
                    brace_depth += 1;
                    self.bump();
                }
                '}' => {
                    if brace_depth == 0 {
                        return Err(self.err("unexpected \"}\"", self.at));
                    }
                    brace_depth -= 1;
                    self.bump();
                }
                ']' if brace_depth == 0 => {
                    let content_end = self.at;
                    self.bump();
                    return self
                        .parse_bracket_content(ctx, depth, content_start, content_end)
                        .map(Some);
                }
                _ => {
                    self.bump();
                }
            }
        }
        if self.partial && self.at_input_end() {
            let content_end = self.at;
            self.mark(
                "unclosed_group",
                "unclosed \"[\" before end of input",
                open_at,
                self.at,
            );
            return self
                .parse_bracket_content(ctx, depth, content_start, content_end)
                .map(Some);
        }
        Err(self.err("unclosed \"[\" after optional argument", open_at))
    }

    fn parse_bracket_content(
        &mut self,
        ctx: ParseCtx,
        depth: usize,
        content_start: usize,
        content_end: usize,
    ) -> Result<Expr, InputError> {
        let content = &self.src[content_start..content_end];
        let mut parser = Parser::new(
            self.full,
            content,
            self.base + content_start,
            self.limits,
            ctx,
            self.extensions,
            self.registry,
            self.span_map,
            self.partial,
        );
        let expr = parser.parse_sequence(None, false, true, false, depth)?;
        if parser.at < parser.src.len() {
            let ch = parser.peek().unwrap_or('?');
            return Err(parser.err(format!("unexpected \"{ch}\""), parser.at));
        }
        self.incomplete.extend(parser.incomplete);
        Ok(expr)
    }

    fn parse_genfrac_delimiter(
        &self,
        command: &str,
        argument: &str,
        raw: &str,
        start: usize,
        end: usize,
    ) -> Result<Option<char>, InputError> {
        let text = raw.trim();
        if text.is_empty() || text == "." {
            return Ok(None);
        }
        if let Some(name) = text.strip_prefix('\\') {
            let name = name.trim();
            let Some(glyph) = vocabulary::delimiter_glyph(name) else {
                return Err(self.invalid_argument(
                    command,
                    argument,
                    format!("unknown delimiter \\{name} in \\genfrac"),
                    start,
                    end,
                ));
            };
            return Ok(Some(glyph));
        }
        let mut chars = text.chars();
        let first = chars.next().unwrap_or('?');
        if chars.next().is_none() && is_ascii_delimiter(first) {
            return Ok(Some(first));
        }
        Err(self.invalid_argument(
            command,
            argument,
            format!("invalid delimiter \"{text}\" in \\genfrac"),
            start,
            end,
        ))
    }

    fn parse_genfrac_thickness(
        &self,
        text: &str,
        start: usize,
        end: usize,
    ) -> Result<Option<f64>, InputError> {
        if text.is_empty() {
            return Ok(None);
        }
        let (number, unit) = if let Some(number) = text.strip_suffix("em") {
            (number, "em")
        } else if let Some(number) = text.strip_suffix("pt") {
            (number, "pt")
        } else if let Some(number) = text.strip_suffix("mu") {
            (number, "mu")
        } else {
            (text, "em")
        };
        let parsed = number
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && *value >= 0.0);
        let Some(value) = parsed else {
            return Err(self.invalid_argument(
                "genfrac",
                "thickness",
                format!("invalid \\genfrac thickness \"{text}\""),
                start,
                end,
            ));
        };
        let em = match unit {
            "em" => value,
            "pt" => value / 10.0,
            "mu" => value / 18.0,
            _ => value,
        };
        if !(em.is_finite() && em >= 0.0) {
            return Err(self.invalid_argument(
                "genfrac",
                "thickness",
                format!("invalid \\genfrac thickness \"{text}\""),
                start,
                end,
            ));
        }
        Ok(Some(em))
    }

    fn parse_genfrac_style(
        &self,
        text: &str,
        start: usize,
        end: usize,
    ) -> Result<GenfracStyle, InputError> {
        match text {
            "" => Ok(GenfracStyle {
                forced_display: None,
                script_level: None,
            }),
            "0" => Ok(GenfracStyle {
                forced_display: Some(true),
                script_level: None,
            }),
            "1" => Ok(GenfracStyle {
                forced_display: Some(false),
                script_level: None,
            }),
            "2" => Ok(GenfracStyle {
                forced_display: Some(false),
                script_level: Some(1),
            }),
            "3" => Ok(GenfracStyle {
                forced_display: Some(false),
                script_level: Some(2),
            }),
            other => Err(self.unsupported_argument(
                "genfrac",
                "style",
                other,
                format!("unsupported \\genfrac style \"{other}\""),
                start,
                end,
            )),
        }
    }

    fn parse_accent(&mut self, kind: AccentKind, depth: usize) -> Result<Step, InputError> {
        let body = self.parse_argument(self.ctx, depth + 1)?;
        Ok(Step::Atom(Some(ParsedAtom {
            expr: Expr::Accent {
                base: Box::new(body),
                kind,
            },
            class: AtomClass::Ord,
        })))
    }

    fn parse_substack_rows(&mut self, raw: &str, depth: usize) -> Result<Expr, InputError> {
        let rows = split_environment_source(raw);
        let mut parsed_rows = Vec::new();
        for row in rows {
            let mut cells = Vec::new();
            for cell in row {
                let trimmed = cell.text.trim();
                if trimmed.is_empty() {
                    cells.push(Expr::Row { atoms: Vec::new() });
                    continue;
                }
                let ctx = ParseCtx {
                    display: false,
                    script_level: self.ctx.script_level,
                };
                let expr =
                    self.parse_cell(trimmed, self.base + self.at + cell.offset, ctx, depth)?;
                cells.push(expr);
            }
            if !cells.is_empty() {
                parsed_rows.push(cells);
            }
        }
        Ok(Expr::Environment {
            kind: EnvKind::Substack,
            cols: Vec::new(),
            rows: parsed_rows,
        })
    }

    fn parse_cell(
        &mut self,
        cell: &str,
        base: usize,
        ctx: ParseCtx,
        depth: usize,
    ) -> Result<Expr, InputError> {
        if depth as u64 > self.limits.max_recursion_depth {
            return Err(self.resource(LimitKind::RecursionDepth, self.limits.max_recursion_depth));
        }
        let mut parser = Parser::new(
            self.full,
            cell,
            base,
            self.limits,
            ctx,
            self.extensions,
            self.registry,
            self.span_map,
            self.partial,
        );
        let expr = parser.parse_sequence(None, false, true, false, depth)?;
        if parser.at < parser.src.len() {
            let ch = parser.peek().unwrap_or('?');
            return Err(parser.err(format!("unexpected \"{ch}\""), parser.at));
        }
        self.incomplete.extend(parser.incomplete);
        Ok(expr)
    }

    fn parse_environment(
        &mut self,
        command_start: usize,
        depth: usize,
    ) -> Result<Expr, InputError> {
        let name = self.parse_raw_group()?.trim().to_string();
        if name.is_empty() {
            if self.partial && self.at_input_end() {
                return Ok(self.empty_expr(self.at));
            }
            return Err(self.err("empty environment name", self.at));
        }
        let mut alignments: Vec<Align> = Vec::new();
        let mut aligned_at_columns: Option<usize> = None;
        let mut incomplete_array_spec = false;
        let mut incomplete_aligned_at_spec = false;
        let kind = match name.as_str() {
            "matrix" => EnvKind::Matrix {
                left: None,
                right: None,
            },
            "pmatrix" => EnvKind::Matrix {
                left: Some('('),
                right: Some(')'),
            },
            "bmatrix" => EnvKind::Matrix {
                left: Some('['),
                right: Some(']'),
            },
            "Bmatrix" => EnvKind::Matrix {
                left: Some('{'),
                right: Some('}'),
            },
            "vmatrix" => EnvKind::Matrix {
                left: Some('|'),
                right: Some('|'),
            },
            "Vmatrix" => EnvKind::Matrix {
                left: Some('‖'),
                right: Some('‖'),
            },
            "array" => {
                let marks_before = self.incomplete.len();
                let spec = self.parse_raw_group()?;
                let spec_incomplete = self.incomplete.len() > marks_before;
                incomplete_array_spec = spec_incomplete;
                alignments = if spec_incomplete && spec.trim().is_empty() {
                    Vec::new()
                } else {
                    match parse_array_spec(&spec) {
                        Ok(alignments) => alignments,
                        Err(_) if spec_incomplete => Vec::new(),
                        Err(message) => return Err(self.err(message, self.at)),
                    }
                };
                EnvKind::Array
            }
            "cases" => EnvKind::Cases { display: false },
            "dcases" => EnvKind::Cases { display: true },
            "aligned" | "align" | "align*" | "split" => EnvKind::Aligned,
            "alignedat" => {
                let marks_before = self.incomplete.len();
                let raw = self.parse_raw_group()?.trim().to_string();
                let raw_incomplete = self.incomplete.len() > marks_before;
                let parsed = raw.parse::<i32>();
                let columns = match parsed {
                    Ok(columns) if (1..=32).contains(&columns) => columns,
                    _ if raw_incomplete && raw.is_empty() => {
                        incomplete_aligned_at_spec = true;
                        1
                    }
                    _ => {
                        return Err(self.err("\\begin{alignedat} expects a column count", self.at));
                    }
                };
                aligned_at_columns = Some(columns as usize);
                EnvKind::AlignedAt {
                    columns: columns as usize,
                }
            }
            "gathered" | "gather" | "gather*" => EnvKind::Gathered,
            other => {
                if self.partial && self.source_at_input_end() && is_environment_prefix(other) {
                    return Ok(self.empty_expr(self.at));
                }
                return Err(self.err(format!("unsupported environment: {other}"), self.at));
            }
        };
        let body_start = self.at;
        let scanned = self.scan_environment(&name, body_start)?;
        let (body_end, after_end, end_complete) =
            if let Some((body_end, after_end, complete)) = scanned {
                (body_end, after_end, complete)
            } else if self.partial && self.source_at_input_end() {
                let end = self.src.len();
                self.mark(
                    "unclosed_environment",
                    format!("unclosed \\begin{{{name}}} before end of input"),
                    command_start,
                    end,
                );
                (end, end, false)
            } else {
                return Err(self.err(format!("unclosed \\begin{{{name}}}"), body_start));
            };
        if !end_complete && scanned.is_some() {
            self.mark(
                "unclosed_environment",
                format!("unclosed \\begin{{{name}}} before end of input"),
                command_start,
                self.src.len(),
            );
        }
        let unclosed = !end_complete;
        let kind = if unclosed {
            match kind {
                EnvKind::Matrix { left, .. } => EnvKind::Matrix { left, right: None },
                other => other,
            }
        } else {
            kind
        };
        let content = self.src[body_start..body_end].to_string();
        self.at = after_end;
        let row_sources = split_environment_source(&content);
        let aligned = matches!(kind, EnvKind::Aligned | EnvKind::AlignedAt { .. });
        let gathered = matches!(kind, EnvKind::Gathered);
        let display_cases = matches!(kind, EnvKind::Cases { display: true });
        let cell_ctx = ParseCtx {
            display: self.ctx.display && (aligned || gathered || display_cases),
            script_level: self.ctx.script_level,
        };
        let mut rows: Vec<Vec<Expr>> = Vec::new();
        for row in row_sources {
            let mut cells = Vec::new();
            for cell in row {
                let trimmed = cell.text.trim();
                if trimmed.is_empty() {
                    cells.push(Expr::Row { atoms: Vec::new() });
                    continue;
                }
                let base = self.base + body_start + cell.offset;
                let expr = self.parse_cell(&cell.text, base, cell_ctx, depth)?;
                cells.push(expr);
            }
            rows.push(cells);
        }
        let columns = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        if let EnvKind::Array = kind
            && !incomplete_array_spec
            && columns > alignments.len()
        {
            return Err(self.err("array column spec has fewer columns than a row", body_start));
        }
        if let Some(limit) = aligned_at_columns
            && !incomplete_aligned_at_spec
            && columns > limit * 2
        {
            return Err(self.err(
                "alignedat row has more columns than its column count",
                body_start,
            ));
        }
        Ok(Expr::Environment {
            kind,
            cols: alignments,
            rows,
        })
    }

    fn scan_environment(
        &self,
        name: &str,
        from: usize,
    ) -> Result<Option<(usize, usize, bool)>, InputError> {
        let bytes = self.src.as_bytes();
        let mut at = from;
        let mut nested = 0usize;
        while at < bytes.len() {
            if bytes[at] == b'\\' {
                if nested == 0
                    && self.partial
                    && self.source_at_input_end()
                    && is_incomplete_environment_end(&self.src[at..], name)
                {
                    return Ok(Some((at, self.src.len(), false)));
                }
                if let Some(close) = command_group_end(self.src, at, "\\begin") {
                    let nested_name = self.src[at + 7..close].trim();
                    if nested_name.is_empty() {
                        return Err(self.err("empty environment name", at));
                    }
                    nested += 1;
                    at = close + 1;
                    continue;
                }
                if let Some(close) = command_group_end(self.src, at, "\\end") {
                    let end_name = self.src[at + 5..close].trim();
                    if nested == 0 {
                        if end_name != name {
                            return Err(self.err(
                                format!("\\begin{{{name}}} ended by \\end{{{end_name}}}"),
                                at,
                            ));
                        }
                        return Ok(Some((at, close + 1, true)));
                    }
                    nested -= 1;
                    at = close + 1;
                    continue;
                }
                at += 1;
                if at < bytes.len() {
                    let ch = self.src[at..].chars().next().unwrap_or(' ');
                    at += ch.len_utf8();
                }
                continue;
            }
            at += self.src[at..].chars().next().map_or(1, char::len_utf8);
        }
        Ok(None)
    }
}

fn is_incomplete_environment_end(rest: &str, expected: &str) -> bool {
    let rest = rest.trim_end();
    let Some(after_slash) = rest.strip_prefix('\\') else {
        return false;
    };
    if after_slash.is_empty() {
        return false;
    }
    if "end".starts_with(after_slash) {
        return true;
    }
    let Some(after_end) = after_slash.strip_prefix("end") else {
        return false;
    };
    if after_end.is_empty() {
        return true;
    }
    let Some(name_part) = after_end.strip_prefix('{') else {
        return false;
    };
    if name_part.contains('}') {
        return false;
    }
    let name_part = name_part.trim();
    name_part.is_empty() || expected.starts_with(name_part)
}

struct GenfracStyle {
    forced_display: Option<bool>,
    script_level: Option<u8>,
}

struct Cell {
    text: String,
    offset: usize,
}

fn command_group_end(src: &str, at: usize, command: &str) -> Option<usize> {
    if !src[at..].starts_with(command) {
        return None;
    }
    if at > 0 {
        let mut slashes = 0usize;
        let mut index = at;
        while index > 0 && src.as_bytes()[index - 1] == b'\\' {
            slashes += 1;
            index -= 1;
        }
        if slashes % 2 == 1 {
            return None;
        }
    }
    let open = at + command.len();
    if src.as_bytes().get(open) != Some(&b'{') {
        return None;
    }
    src[open + 1..].find('}').map(|offset| open + 1 + offset)
}

fn split_environment_source(source: &str) -> Vec<Vec<Cell>> {
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    let mut row: Vec<Cell> = Vec::new();
    let mut cell_start = 0usize;
    let mut braces = 0i32;
    let mut nested = 0usize;
    let mut at = 0usize;
    let bytes = source.as_bytes();
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            if source[at..].starts_with("\\\\") && braces == 0 && nested == 0 {
                row.push(Cell {
                    text: source[cell_start..at].to_string(),
                    offset: cell_start,
                });
                rows.push(std::mem::take(&mut row));
                at += 2;
                if at < bytes.len()
                    && source.as_bytes()[at] == b'['
                    && let Some(offset) = source[at..].find(']')
                {
                    at += offset + 1;
                }
                cell_start = at;
                continue;
            }
            if braces == 0 && source[at..].starts_with("\\begin") {
                nested += 1;
                at += 6;
                continue;
            }
            if braces == 0 && source[at..].starts_with("\\end") {
                nested = nested.saturating_sub(1);
                at += 4;
                continue;
            }
            at += 1;
            if at < bytes.len() {
                let ch = source[at..].chars().next().unwrap_or(' ');
                at += ch.len_utf8();
            }
            continue;
        }
        let ch = source[at..].chars().next().unwrap_or(' ');
        if ch == '{' {
            braces += 1;
        } else if ch == '}' {
            braces = (braces - 1).max(0);
        } else if ch == '&' && braces == 0 && nested == 0 {
            row.push(Cell {
                text: source[cell_start..at].to_string(),
                offset: cell_start,
            });
            at += 1;
            cell_start = at;
            continue;
        }
        at += ch.len_utf8();
    }
    row.push(Cell {
        text: source[cell_start..].to_string(),
        offset: cell_start,
    });
    rows.push(row);
    while rows.len() > 1
        && rows
            .last()
            .is_some_and(|last| last.iter().all(|cell| cell.text.trim().is_empty()))
    {
        rows.pop();
    }
    rows
}

fn parse_array_spec(spec: &str) -> Result<Vec<Align>, String> {
    let mut alignments = Vec::new();
    for ch in spec.chars().filter(|ch| !ch.is_whitespace()) {
        match ch {
            '|' | ':' => {}
            'l' => alignments.push(Align::Left),
            'c' => alignments.push(Align::Center),
            'r' => alignments.push(Align::Right),
            _ => return Err(format!("unsupported array column spec \"{spec}\"")),
        }
    }
    if alignments.is_empty() {
        return Err(format!("array column spec \"{spec}\" has no columns"));
    }
    Ok(alignments)
}

fn is_environment_prefix(prefix: &str) -> bool {
    const ENVIRONMENTS: &[&str] = &[
        "matrix",
        "pmatrix",
        "bmatrix",
        "Bmatrix",
        "vmatrix",
        "Vmatrix",
        "array",
        "cases",
        "dcases",
        "aligned",
        "align",
        "align*",
        "split",
        "alignedat",
        "gathered",
        "gather",
        "gather*",
    ];
    ENVIRONMENTS
        .iter()
        .any(|environment| environment.len() > prefix.len() && environment.starts_with(prefix))
}

fn is_parser_command_prefix(prefix: &str) -> bool {
    const COMMANDS: &[&str] = &[
        "over",
        "choose",
        "atop",
        "frac",
        "dfrac",
        "tfrac",
        "binom",
        "dbinom",
        "tbinom",
        "cfrac",
        "genfrac",
        "sqrt",
        "begin",
        "end",
        "operator",
        "operatorname",
        "text",
        "textrm",
        "textnormal",
        "mbox",
        "textup",
        "textbf",
        "textit",
        "texttt",
        "mathrm",
        "mathbf",
        "mathit",
        "mathsf",
        "mathtt",
        "mathbb",
        "mathcal",
        "mathscr",
        "mathfrak",
        "boldsymbol",
        "lang",
        "rang",
        "left",
        "right",
        "middle",
        "overline",
        "underline",
        "bar",
        "vec",
        "dot",
        "ddot",
        "dddot",
        "hat",
        "widehat",
        "tilde",
        "widetilde",
        "acute",
        "grave",
        "breve",
        "check",
        "mathring",
        "overrightarrow",
        "overleftarrow",
        "overleftrightarrow",
        "overbrace",
        "underbrace",
        "overset",
        "underset",
        "stackrel",
        "boxed",
        "fbox",
        "colorbox",
        "cancel",
        "bcancel",
        "xcancel",
        "phantom",
        "hphantom",
        "vphantom",
        "smash",
        "pmod",
        "bmod",
        "substack",
        "mathord",
        "mathbin",
        "mathrel",
        "mathopen",
        "mathclose",
        "mathpunct",
        "mathinner",
        "color",
        "textcolor",
        "limits",
        "nolimits",
        "displaystyle",
        "textstyle",
        "scriptstyle",
        "scriptscriptstyle",
        "quad",
        "qquad",
        "big",
        "Big",
        "bigg",
        "Bigg",
    ];
    COMMANDS
        .iter()
        .any(|command| command.len() > prefix.len() && command.starts_with(prefix))
}

fn parse_style_command(command: &str, ctx: ParseCtx) -> Option<(bool, u8)> {
    match command {
        "displaystyle" => Some((true, ctx.script_level)),
        "textstyle" => Some((false, ctx.script_level)),
        "scriptstyle" => Some((false, ctx.script_level.max(1))),
        "scriptscriptstyle" => Some((false, ctx.script_level.max(2))),
        _ => None,
    }
}

fn atom_class_from_role(role: MathRole) -> AtomClass {
    match role {
        MathRole::Ordinary => AtomClass::Ord,
        MathRole::Operator => AtomClass::Op,
        MathRole::Binary => AtomClass::Bin,
        MathRole::Relation => AtomClass::Rel,
        MathRole::Opening => AtomClass::Open,
        MathRole::Closing => AtomClass::Close,
        MathRole::Punctuation => AtomClass::Punct,
        MathRole::Fence | MathRole::Inner => AtomClass::Inner,
    }
}

fn is_ascii_delimiter(ch: char) -> bool {
    matches!(
        ch,
        '(' | ')' | '[' | ']' | '{' | '}' | '|' | '/' | '<' | '>'
    )
}

fn expand_text_commands(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let mut name = String::new();
        while let Some(&next) = chars.peek() {
            if next.is_ascii_alphabetic() {
                name.push(next);
                chars.next();
            } else {
                break;
            }
        }
        if !name.is_empty() {
            if let Some(value) = vocabulary::text_symbol(&name) {
                out.push_str(value);
            } else {
                out.push('\\');
                out.push_str(&name);
            }
        } else if let Some(next) = chars.next() {
            if next.is_ascii_whitespace() {
                out.push(' ');
            } else {
                out.push('\\');
                out.push(next);
            }
        } else {
            out.push('\\');
        }
    }
    out
}

fn single_char(symbol: &str) -> Option<char> {
    let mut chars = symbol.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        None
    } else {
        Some(first)
    }
}

fn command_symbol_style(ch: char) -> MathStyle {
    if ('\u{0370}'..='\u{03FF}').contains(&ch) && ch.is_lowercase() {
        MathStyle::Italic
    } else {
        MathStyle::Roman
    }
}

fn symbol_expr(ch: char) -> Expr {
    let mapped = if ch == '-' { '−' } else { ch };
    let style = if mapped.is_ascii_alphabetic() {
        MathStyle::Italic
    } else {
        MathStyle::Roman
    };
    Expr::Symbol {
        ch: mapped,
        class: vocabulary::char_class(mapped),
        style,
    }
}

fn settle_bin_classes(atoms: &mut [ParsedAtom]) {
    let neighbour = |from: usize, step: isize, atoms: &[ParsedAtom]| -> Option<AtomClass> {
        let mut index = from as isize;
        while index >= 0 && (index as usize) < atoms.len() {
            let atom = &atoms[index as usize];
            if !atom.expr.is_space() {
                return Some(atom.class);
            }
            index += step;
        }
        None
    };
    for index in 0..atoms.len() {
        if atoms[index].class != AtomClass::Bin || atoms[index].expr.is_space() {
            continue;
        }
        let before = neighbour(index.wrapping_sub(1), -1, atoms);
        let after = neighbour(index + 1, 1, atoms);
        let unary = matches!(
            before,
            None | Some(AtomClass::Bin)
                | Some(AtomClass::Op)
                | Some(AtomClass::Rel)
                | Some(AtomClass::Open)
                | Some(AtomClass::Punct)
        );
        let dangling = matches!(
            after,
            None | Some(AtomClass::Rel) | Some(AtomClass::Close) | Some(AtomClass::Punct)
        );
        if unary || dangling {
            atoms[index].class = AtomClass::Ord;
        }
    }
}

fn finish_row(atoms: Vec<ParsedAtom>) -> Expr {
    let mut out = Vec::with_capacity(atoms.len());
    for atom in atoms {
        if atom.expr.class() != atom.class {
            out.push(Expr::Class {
                class: atom.class,
                body: Box::new(atom.expr),
            });
        } else {
            out.push(atom.expr);
        }
    }
    Expr::Row { atoms: out }
}
