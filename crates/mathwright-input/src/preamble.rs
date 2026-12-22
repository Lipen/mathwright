//! Bounded TeX preamble macro definitions and expansion.
//!
//! The preamble is a separate input from the formula body.
//! It supports `\newcommand`, `\renewcommand`, `\providecommand`, simple sequential
//! `\def` parameter lists and `\DeclareMathOperator`/`\DeclareMathOperator*`.
//! Macro expansion is deterministic, bounded by `InputLimits`, and maps expanded source
//! bytes back to the original formula spans.

use std::collections::BTreeMap;

use mathwright_ir::SourceSpan;

use crate::contract::InputFormat;
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits};

#[derive(Clone, Debug, PartialEq, Eq)]
struct MacroDef {
    arity: usize,
    body: String,
}

/// Compiled TeX preamble with validated macro definitions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preamble {
    macros: BTreeMap<String, MacroDef>,
    fingerprint: u64,
}

impl Default for Preamble {
    fn default() -> Self {
        Self::empty()
    }
}

impl Preamble {
    /// Creates an empty preamble.
    pub fn empty() -> Self {
        let mut result = Self {
            macros: BTreeMap::new(),
            fingerprint: 0,
        };
        result.fingerprint = result.compute_fingerprint();
        result
    }

    /// Parses a bounded TeX preamble.
    pub fn parse(source: &str, limits: &InputLimits) -> Result<Self, InputError> {
        limits.check_input_bytes(source.len()).map_err(|error| {
            if error.format.is_none() {
                error.with_format(InputFormat::Tex)
            } else {
                error
            }
        })?;
        let masked = mask_tex_comments(source);
        let mut parser = PreambleParser {
            source: &masked,
            pos: 0,
            macros: BTreeMap::new(),
        };
        parser.parse_all()?;
        let mut preamble = Self {
            macros: parser.macros,
            fingerprint: 0,
        };
        preamble.fingerprint = preamble.compute_fingerprint();
        Ok(preamble)
    }

    /// Returns a deterministic fingerprint of the compiled macro table.
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// Returns whether the preamble defines no macros.
    pub fn is_empty(&self) -> bool {
        self.macros.is_empty()
    }

    fn compute_fingerprint(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        mix(&mut hash, b"preamble\0");
        for (name, definition) in &self.macros {
            mix(&mut hash, name.as_bytes());
            mix(&mut hash, b"\0");
            mix(&mut hash, &(definition.arity as u64).to_le_bytes());
            mix(&mut hash, definition.body.as_bytes());
            mix(&mut hash, b"\0");
        }
        hash
    }

    pub(crate) fn expand(
        &self,
        tex: &str,
        limits: &InputLimits,
    ) -> Result<ExpandedTex, InputError> {
        let input = Fragment::from_original(tex);
        let mut output = Fragment::new();
        self.expand_fragment(input, limits, 0, &mut output)
            .map_err(add_tex_format)?;
        Ok(ExpandedTex {
            text: output.text,
            origins: output.origins,
            original_len: tex.len(),
        })
    }

    fn expand_fragment(
        &self,
        input: Fragment,
        limits: &InputLimits,
        depth: u64,
        output: &mut Fragment,
    ) -> Result<(), InputError> {
        let mut index = 0;
        while index < input.text.len() {
            let ch = input.text[index..].chars().next().unwrap_or('\0');
            let ch_len = ch.len_utf8();
            if ch != '\\' {
                output.push_slice(
                    &input.text[index..index + ch_len],
                    &input.origins[index..index + ch_len],
                );
                index += ch_len;
                check_expanded_limit(output.text.len(), limits)?;
                continue;
            }
            let command_start = index;
            let mut name_end = index + 1;
            while name_end < input.text.len() {
                let next = input.text[name_end..].chars().next().unwrap_or('\0');
                if next.is_ascii_alphabetic() {
                    name_end += next.len_utf8();
                } else {
                    break;
                }
            }
            if name_end == index + 1 {
                let end = if name_end < input.text.len() {
                    let next = input.text[name_end..].chars().next().unwrap_or('\0');
                    name_end + next.len_utf8()
                } else {
                    name_end
                };
                output.push_slice(&input.text[index..end], &input.origins[index..end]);
                index = end;
                check_expanded_limit(output.text.len(), limits)?;
                continue;
            }
            let name = &input.text[index + 1..name_end];
            let Some(definition) = self.macros.get(name) else {
                output.push_slice(
                    &input.text[index..name_end],
                    &input.origins[index..name_end],
                );
                index = name_end;
                check_expanded_limit(output.text.len(), limits)?;
                continue;
            };
            if depth >= limits.max_recursion_depth {
                return Err(InputError::limit_actual(
                    InputLimitKind::RecursionDepth,
                    limits.max_recursion_depth,
                    depth + 1,
                ));
            }
            let mut position = name_end;
            let mut arguments = Vec::with_capacity(definition.arity);
            for argument_index in 0..definition.arity {
                position = skip_ascii_space(&input.text, position);
                if position >= input.text.len() {
                    return Err(input_error_at(
                        &input,
                        command_start,
                        position,
                        "parse",
                        format!("missing argument {} for macro \\{name}", argument_index + 1),
                    ));
                }
                let (argument, next) = parse_argument(&input, position, name, argument_index + 1)?;
                arguments.push(argument);
                position = next;
            }
            let invocation = input.span_for_range(command_start, position);
            let mut body = Fragment::new();
            let mut body_index = 0;
            while body_index < definition.body.len() {
                let body_ch = definition.body[body_index..].chars().next().unwrap_or('\0');
                let body_len = body_ch.len_utf8();
                if body_ch == '#' {
                    let digit_end = body_index + 1;
                    if digit_end < definition.body.len() {
                        let digit_ch = definition.body[digit_end..].chars().next().unwrap_or('\0');
                        if let Some(digit) = digit_ch.to_digit(10) {
                            let argument_index = digit as usize;
                            if argument_index == 0 || argument_index > arguments.len() {
                                return Err(input_error_at(
                                    &input,
                                    command_start,
                                    position,
                                    "parse",
                                    format!(
                                        "macro \\{name} references missing argument #{argument_index}"
                                    ),
                                ));
                            }
                            let argument = arguments[argument_index - 1].clone();
                            body.push_fragment(&argument);
                            body_index = digit_end + digit_ch.len_utf8();
                            continue;
                        }
                    }
                    body.push_bytes_mapped(
                        &definition.body.as_bytes()[body_index..body_index + body_len],
                        invocation,
                    );
                    body_index += body_len;
                    continue;
                }
                body.push_bytes_mapped(
                    &definition.body.as_bytes()[body_index..body_index + body_len],
                    invocation,
                );
                body_index += body_len;
            }
            self.expand_fragment(body, limits, depth + 1, output)?;
            index = position;
        }
        Ok(())
    }
}

/// Expanded TeX source and byte-level mapping back to the original formula.
#[derive(Clone, Debug)]
pub(crate) struct ExpandedTex {
    pub(crate) text: String,
    origins: Vec<SourceSpan>,
    original_len: usize,
}

impl ExpandedTex {
    pub(crate) fn map_span(&self, span: SourceSpan) -> SourceSpan {
        if self.origins.is_empty() {
            let point = self.original_len;
            return SourceSpan {
                start: point,
                end: point,
            };
        }
        let len = self.origins.len();
        let start = if span.start < len {
            self.origins[span.start].start
        } else {
            self.origins[len - 1].end
        };
        let end = if span.end > span.start {
            let index = span.end.saturating_sub(1).min(len - 1);
            self.origins[index].end.max(start)
        } else {
            start
        };
        SourceSpan { start, end }
    }

    pub(crate) fn map_error(&self, mut error: InputError) -> InputError {
        if let Some(span) = error.span {
            error.span = Some(self.map_span(span));
        }
        error
    }
}

#[derive(Clone, Debug, Default)]
struct Fragment {
    text: String,
    origins: Vec<SourceSpan>,
}

impl Fragment {
    fn new() -> Self {
        Self::default()
    }

    fn from_original(text: &str) -> Self {
        let origins = (0..text.len())
            .map(|index| SourceSpan {
                start: index,
                end: index + 1,
            })
            .collect();
        Self {
            text: text.to_string(),
            origins,
        }
    }

    fn push_slice(&mut self, text: &str, origins: &[SourceSpan]) {
        self.text.push_str(text);
        self.origins.extend_from_slice(origins);
    }

    fn push_bytes_mapped(&mut self, bytes: &[u8], origin: SourceSpan) {
        if let Ok(text) = std::str::from_utf8(bytes) {
            self.text.push_str(text);
        } else {
            for byte in bytes {
                self.text.push(char::from(*byte));
            }
        }
        self.origins
            .extend(std::iter::repeat_n(origin, bytes.len()));
    }

    fn push_fragment(&mut self, fragment: &Fragment) {
        self.text.push_str(&fragment.text);
        self.origins.extend_from_slice(&fragment.origins);
    }

    fn slice(&self, start: usize, end: usize) -> Self {
        Self {
            text: self.text[start..end].to_string(),
            origins: self.origins[start..end].to_vec(),
        }
    }

    fn span_for_range(&self, start: usize, end: usize) -> SourceSpan {
        if self.origins.is_empty() {
            return SourceSpan { start: 0, end: 0 };
        }
        let len = self.origins.len();
        let start_origin = if start < len {
            self.origins[start].start
        } else {
            self.origins[len - 1].end
        };
        let end_origin = if end > start {
            let index = end.saturating_sub(1).min(len - 1);
            self.origins[index].end.max(start_origin)
        } else {
            start_origin
        };
        SourceSpan {
            start: start_origin,
            end: end_origin,
        }
    }
}

fn parse_argument(
    input: &Fragment,
    start: usize,
    macro_name: &str,
    argument_index: usize,
) -> Result<(Fragment, usize), InputError> {
    let text = &input.text;
    let first = text[start..].chars().next().unwrap_or('\0');
    if first == '{' {
        let mut depth = 1usize;
        let mut index = start + 1;
        while index < text.len() {
            let ch = text[index..].chars().next().unwrap_or('\0');
            let ch_len = ch.len_utf8();
            if ch == '\\' && index + 1 < text.len() {
                let next = text[index + 1..].chars().next().unwrap_or('\0');
                if next == '{' || next == '}' {
                    index += 1 + next.len_utf8();
                    continue;
                }
                index += 1;
                continue;
            }
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    let argument = input.slice(start + 1, index);
                    return Ok((argument, index + 1));
                }
            }
            index += ch_len;
        }
        return Err(input_error_at(
            input,
            start,
            text.len(),
            "parse",
            format!("unclosed argument {argument_index} for macro \\{macro_name}"),
        ));
    }
    if first == '\\' {
        let mut end = start + 1;
        while end < text.len() {
            let next = text[end..].chars().next().unwrap_or('\0');
            if next.is_ascii_alphabetic() {
                end += next.len_utf8();
            } else {
                break;
            }
        }
        if end == start + 1 && end < text.len() {
            let next = text[end..].chars().next().unwrap_or('\0');
            end += next.len_utf8();
        }
        return Ok((input.slice(start, end), end));
    }
    let end = start + first.len_utf8();
    Ok((input.slice(start, end), end))
}

fn input_error_at(
    input: &Fragment,
    start: usize,
    end: usize,
    code: &str,
    message: impl Into<String>,
) -> InputError {
    let span = input.span_for_range(start, end);
    InputError::new(code, message).with_span(span)
}

fn skip_ascii_space(text: &str, mut position: usize) -> usize {
    while position < text.len() {
        let ch = text[position..].chars().next().unwrap_or('\0');
        if ch.is_ascii_whitespace() {
            position += ch.len_utf8();
        } else {
            break;
        }
    }
    position
}

fn check_expanded_limit(len: usize, limits: &InputLimits) -> Result<(), InputError> {
    if len as u64 > limits.max_input_bytes {
        return Err(InputError::limit_actual(
            InputLimitKind::InputBytes,
            limits.max_input_bytes,
            len as u64,
        ));
    }
    Ok(())
}

fn add_tex_format(error: InputError) -> InputError {
    if error.format.is_none() {
        error.with_format(InputFormat::Tex)
    } else {
        error
    }
}

fn mix(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

fn mask_tex_comments(source: &str) -> String {
    let mut bytes = source.as_bytes().to_vec();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            index += 1;
            if index < bytes.len() {
                let next = source[index..].chars().next().unwrap_or('\0');
                index += next.len_utf8();
            }
            continue;
        }
        if bytes[index] == b'%' {
            while index < bytes.len() && bytes[index] != b'\n' {
                bytes[index] = b' ';
                index += 1;
            }
            continue;
        }
        index += 1;
    }
    String::from_utf8(bytes).unwrap_or_else(|_| source.to_string())
}

struct PreambleParser<'a> {
    source: &'a str,
    pos: usize,
    macros: BTreeMap<String, MacroDef>,
}

enum NewCommandMode {
    New,
    Renew,
    Provide,
}

impl<'a> PreambleParser<'a> {
    fn parse_all(&mut self) -> Result<(), InputError> {
        loop {
            self.skip_space();
            if self.pos >= self.source.len() {
                return Ok(());
            }
            let command_start = self.pos;
            let command = self.read_backslash_command()?;
            match command.as_str() {
                "newcommand" => self.parse_new_command(NewCommandMode::New)?,
                "renewcommand" => self.parse_new_command(NewCommandMode::Renew)?,
                "providecommand" => self.parse_new_command(NewCommandMode::Provide)?,
                "def" => self.parse_def()?,
                "DeclareMathOperator" => self.parse_declare_operator()?,
                other => {
                    return Err(self.error(
                        "unsupported",
                        format!("unsupported preamble command: \\{other}"),
                        command_start,
                        self.pos,
                    ));
                }
            }
        }
    }

    fn skip_space(&mut self) {
        self.pos = skip_ascii_space(self.source, self.pos);
    }

    fn read_backslash_command(&mut self) -> Result<String, InputError> {
        let start = self.pos;
        if self.source.as_bytes().get(self.pos) != Some(&b'\\') {
            return Err(self.error("parse", "expected a TeX command in preamble", start, start));
        }
        self.pos += 1;
        let name_start = self.pos;
        while self.pos < self.source.len() {
            let ch = self.source[self.pos..].chars().next().unwrap_or('\0');
            if ch.is_ascii_alphabetic() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        if self.pos == name_start {
            return Err(self.error(
                "parse",
                "expected a command name in preamble",
                start,
                self.pos,
            ));
        }
        Ok(self.source[name_start..self.pos].to_string())
    }

    fn parse_target_command(&mut self) -> Result<String, InputError> {
        self.skip_space();
        if self.peek() == Some('{') {
            self.pos += 1;
            self.skip_space();
            let start = self.pos;
            let command = self.read_backslash_command()?;
            self.skip_space();
            if self.peek() != Some('}') {
                return Err(self.error("parse", "expected '}' after macro name", start, self.pos));
            }
            self.pos += 1;
            Ok(command)
        } else {
            self.read_backslash_command()
        }
    }

    fn parse_new_command(&mut self, mode: NewCommandMode) -> Result<(), InputError> {
        if self.peek() == Some('*') {
            self.pos += 1;
        }
        let name = self.parse_target_command()?;
        self.skip_space();
        let mut arity = 0usize;
        if self.peek() == Some('[') {
            let start = self.pos;
            self.pos += 1;
            self.skip_space();
            let count_start = self.pos;
            while self.pos < self.source.len() {
                let ch = self.source[self.pos..].chars().next().unwrap_or('\0');
                if ch.is_ascii_digit() {
                    self.pos += ch.len_utf8();
                } else {
                    break;
                }
            }
            let count_text = &self.source[count_start..self.pos];
            if count_text.is_empty() || count_text.len() > 1 {
                return Err(self.error("parse", "invalid macro argument count", start, self.pos));
            }
            arity = count_text.parse::<usize>().map_err(|_| {
                self.error("parse", "invalid macro argument count", start, self.pos)
            })?;
            self.skip_space();
            if self.peek() != Some(']') {
                return Err(self.error(
                    "parse",
                    "expected ']' after argument count",
                    start,
                    self.pos,
                ));
            }
            self.pos += 1;
            self.skip_space();
            if self.peek() == Some('[') {
                return Err(self.error(
                    "unsupported",
                    "optional default macro arguments are not supported",
                    self.pos,
                    self.pos + 1,
                ));
            }
        }
        let (body, body_start, body_end) = self.read_group()?;
        validate_placeholders(&body, arity)
            .map_err(|message| self.error("parse", message, body_start, body_end))?;
        match mode {
            NewCommandMode::New => {
                if self.macros.contains_key(&name) {
                    return Err(self.error(
                        "invalid_argument",
                        format!("macro \\{name} is already defined"),
                        body_start,
                        body_end,
                    ));
                }
                self.macros.insert(name, MacroDef { arity, body });
            }
            NewCommandMode::Renew => {
                if !self.macros.contains_key(&name) {
                    return Err(self.error(
                        "invalid_argument",
                        format!("macro \\{name} is not defined"),
                        body_start,
                        body_end,
                    ));
                }
                self.macros.insert(name, MacroDef { arity, body });
            }
            NewCommandMode::Provide => {
                self.macros.entry(name).or_insert(MacroDef { arity, body });
            }
        }
        Ok(())
    }

    fn parse_def(&mut self) -> Result<(), InputError> {
        self.skip_space();
        let name = self.read_backslash_command()?;
        let mut arity = 0usize;
        loop {
            self.skip_space();
            match self.peek() {
                Some('{') => break,
                Some('#') => {
                    let start = self.pos;
                    self.pos += 1;
                    if self.pos >= self.source.len() {
                        return Err(self.error(
                            "parse",
                            "missing parameter number",
                            start,
                            self.pos,
                        ));
                    }
                    let digit_ch = self.source[self.pos..].chars().next().unwrap_or('\0');
                    let Some(digit) = digit_ch.to_digit(10) else {
                        return Err(self.error(
                            "parse",
                            "expected parameter digit after '#'",
                            start,
                            self.pos + digit_ch.len_utf8(),
                        ));
                    };
                    self.pos += digit_ch.len_utf8();
                    if digit as usize != arity + 1 || arity >= 9 {
                        return Err(self.error(
                            "unsupported",
                            "only sequential #1..#n \\def parameters are supported",
                            start,
                            self.pos,
                        ));
                    }
                    arity += 1;
                }
                Some(_) => {
                    let start = self.pos;
                    let ch = self.source[self.pos..].chars().next().unwrap_or('\0');
                    self.pos += ch.len_utf8();
                    return Err(self.error(
                        "unsupported",
                        "delimited \\def parameters are not supported",
                        start,
                        self.pos,
                    ));
                }
                None => {
                    return Err(self.error(
                        "parse",
                        "expected '{' after \\def parameters",
                        self.pos,
                        self.pos,
                    ));
                }
            }
        }
        let (body, body_start, body_end) = self.read_group()?;
        validate_placeholders(&body, arity)
            .map_err(|message| self.error("parse", message, body_start, body_end))?;
        self.macros.insert(name, MacroDef { arity, body });
        Ok(())
    }

    fn parse_declare_operator(&mut self) -> Result<(), InputError> {
        let starred = if self.peek() == Some('*') {
            self.pos += 1;
            true
        } else {
            false
        };
        let name = self.parse_target_command()?;
        self.skip_space();
        let (operator, body_start, body_end) = self.read_group()?;
        if operator.contains('#') {
            return Err(self.error(
                "invalid_argument",
                "operator names must not contain macro parameters",
                body_start,
                body_end,
            ));
        }
        let trim_end = operator.trim_end();
        let body = if starred {
            format!("\\operatorname*{{{trim_end}}}")
        } else {
            format!("\\operatorname{{{trim_end}}}")
        };
        if self.macros.contains_key(&name) {
            return Err(self.error(
                "invalid_argument",
                format!("macro \\{name} is already defined"),
                body_start,
                body_end,
            ));
        }
        self.macros.insert(name, MacroDef { arity: 0, body });
        Ok(())
    }

    fn read_group(&mut self) -> Result<(String, usize, usize), InputError> {
        self.skip_space();
        let open = self.pos;
        if self.peek() != Some('{') {
            return Err(self.error("parse", "expected '{'", open, open));
        }
        self.pos += 1;
        let content_start = self.pos;
        let mut depth = 1usize;
        while self.pos < self.source.len() {
            let ch = self.source[self.pos..].chars().next().unwrap_or('\0');
            let ch_len = ch.len_utf8();
            if ch == '\\' && self.pos + 1 < self.source.len() {
                let next = self.source[self.pos + 1..].chars().next().unwrap_or('\0');
                if next == '{' || next == '}' {
                    self.pos += 1 + next.len_utf8();
                    continue;
                }
                self.pos += 1;
                continue;
            }
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    let content = self.source[content_start..self.pos].to_string();
                    let content_end = self.pos;
                    self.pos += 1;
                    return Ok((content, content_start, content_end));
                }
            }
            self.pos += ch_len;
        }
        Err(self.error("parse", "unclosed '{' in preamble", open, self.pos))
    }

    fn peek(&self) -> Option<char> {
        self.source[self.pos..].chars().next()
    }

    fn error(
        &self,
        code: &str,
        message: impl Into<String>,
        start: usize,
        end: usize,
    ) -> InputError {
        let start = start.min(self.source.len());
        let end = end.max(start).min(self.source.len());
        InputError::new(code, message)
            .with_span(SourceSpan { start, end })
            .with_format(InputFormat::Tex)
    }
}

fn validate_placeholders(body: &str, arity: usize) -> Result<(), String> {
    let mut index = 0;
    while index < body.len() {
        let ch = body[index..].chars().next().unwrap_or('\0');
        if ch != '#' {
            index += ch.len_utf8();
            continue;
        }
        index += 1;
        let next = body[index..].chars().next().unwrap_or('\0');
        let Some(digit) = next.to_digit(10) else {
            return Err("macro parameter must be followed by a digit".to_string());
        };
        if digit == 0 || digit as usize > arity {
            return Err(format!(
                "macro parameter #{digit} is outside declared arity {arity}"
            ));
        }
        index += next.len_utf8();
    }
    Ok(())
}
