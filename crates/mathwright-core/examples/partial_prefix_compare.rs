//! Benchmark-only comparison of stateless and stateful prefix parsing prototypes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::match_same_arms,
    clippy::collapsible_if,
    clippy::needless_return
)]

use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_partial_with_format};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

const CORPUS: &[(InputFormat, &str)] = &[
    (InputFormat::Tex, r"\frac{a+b}{c}"),
    (InputFormat::Tex, r"\sqrt[3]{x^2 + y}"),
    (InputFormat::Tex, r"\left( \frac{a}{b} \right)"),
    (
        InputFormat::Tex,
        r"\begin{aligned} a &= b \\ c &= d \end{aligned}",
    ),
    (
        InputFormat::Tex,
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
    ),
    (InputFormat::Tex, r"\sum_{i=1}^n i^2"),
    (InputFormat::Tex, r"\int_0^1 x\,dx"),
    (InputFormat::Tex, r"\hat{x} + \overline{y}"),
    (InputFormat::Tex, r"\left\{ x \middle| x > 0 \right\}"),
    (InputFormat::Tex, r"\binom{n}{k}"),
    (
        InputFormat::Tex,
        r"\begin{cases} x & x > 0 \\ -x & x \le 0 \end{cases}",
    ),
    (InputFormat::Tex, r"\frac{\partial f}{\partial x}"),
    (InputFormat::TypstMath, "frac(a + b, c)"),
    (InputFormat::TypstMath, "root(3, x^2 + y)"),
    (InputFormat::TypstMath, "lr((frac(a, b)))"),
    (InputFormat::TypstMath, "mat(a, b; c, d)"),
    (InputFormat::TypstMath, "mat(delim: \"[\", a, b; c, d)"),
    (InputFormat::TypstMath, "vec(a, b, c)"),
    (InputFormat::TypstMath, "cases(x, x > 0; -x, x <= 0)"),
    (InputFormat::TypstMath, "sum_(i = 1)^n i^2"),
    (InputFormat::TypstMath, "integral_0^1 x^2"),
    (InputFormat::TypstMath, "hat(x) + overline(y)"),
    (InputFormat::TypstMath, "attach(Pi, t: alpha, b: beta)"),
    (InputFormat::TypstMath, "display(frac(1, 2))"),
];

const TEX_COMMANDS: &[&str] = &[
    "frac", "sqrt", "left", "right", "middle", "begin", "end", "sum", "int", "partial", "cdot",
    "hat", "overline", "text", "mathbb", "binom", "le", "in", "over",
];

const TEX_COMPLETE_COMMANDS: &[&str] = &["sum", "int", "partial", "cdot", "le", "in", "over"];

const TYPST_FUNCTIONS: &[&str] = &[
    "frac", "sqrt", "root", "lr", "mat", "vec", "cases", "hat", "overline", "attach", "display",
];

const TYPST_COMPLETE_NAMES: &[&str] = &["alpha", "beta", "Pi", "sum", "integral", "in", "delta"];

const TYPST_ATTACH_OPTIONS: &[&str] = &["t", "b", "tl", "bl", "tr", "br"];

fn prefixes(source: &str) -> impl Iterator<Item = &str> {
    source
        .char_indices()
        .map(|(index, _)| &source[..index])
        .chain(std::iter::once(source))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScanStatus {
    Complete,
    Incomplete,
    Error,
}

fn stateless_status(format: InputFormat, prefix: &str) -> ScanStatus {
    match parse_partial_with_format(
        prefix.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    ) {
        Ok(parsed) if parsed.complete => ScanStatus::Complete,
        Ok(_) => ScanStatus::Incomplete,
        Err(_) => ScanStatus::Error,
    }
}

#[derive(Clone, Copy, Debug)]
enum DelimRole {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, Debug)]
enum TexCmdKind {
    Plain,
    Sqrt,
}

#[derive(Debug)]
enum TexFrame {
    Brace,
    Bracket,
    Left,
    Env(String),
    Cmd {
        kind: TexCmdKind,
        remaining: u8,
        optional_seen: bool,
    },
    EnvName {
        begin: bool,
        opened: bool,
        buf: String,
    },
}

struct TexScanner {
    frames: Vec<TexFrame>,
    cmd_buf: String,
    in_command: bool,
    pending_delim: Option<DelimRole>,
    delim_backslash: bool,
    pending_script: bool,
    error: bool,
}

impl TexScanner {
    fn new() -> Self {
        Self {
            frames: Vec::new(),
            cmd_buf: String::new(),
            in_command: false,
            pending_delim: None,
            delim_backslash: false,
            pending_script: false,
            error: false,
        }
    }

    fn push(&mut self, chunk: &str) {
        for ch in chunk.chars() {
            self.push_char(ch);
        }
    }

    fn push_char(&mut self, ch: char) {
        if self.error {
            return;
        }
        if self.pending_delim.is_some() {
            if ch.is_whitespace() {
                return;
            }
            if ch == '\\' && !self.delim_backslash {
                self.delim_backslash = true;
                return;
            }
            self.delim_backslash = false;
            let role = self.pending_delim.take().unwrap();
            match role {
                DelimRole::Left => self.frames.push(TexFrame::Left),
                DelimRole::Middle => {
                    if !self
                        .frames
                        .iter()
                        .any(|frame| matches!(frame, TexFrame::Left))
                    {
                        self.error = true;
                    }
                }
                DelimRole::Right => {
                    if !self
                        .frames
                        .iter()
                        .any(|frame| matches!(frame, TexFrame::Left))
                    {
                        self.error = true;
                    } else {
                        while let Some(frame) = self.frames.pop() {
                            if matches!(frame, TexFrame::Left) {
                                break;
                            }
                        }
                    }
                }
            }
            return;
        }
        if self.in_command {
            if self.cmd_buf.is_empty() {
                if ch.is_alphabetic() {
                    self.cmd_buf.push(ch);
                    return;
                }
                let name = ch.to_string();
                self.in_command = false;
                self.finish_command(&name);
                return;
            }
            if ch.is_alphabetic() {
                self.cmd_buf.push(ch);
                return;
            }
            let name = std::mem::take(&mut self.cmd_buf);
            self.in_command = false;
            self.finish_command(&name);
            if self.error {
                return;
            }
            if self.pending_delim.is_some() {
                self.push_char(ch);
                return;
            }
        }
        if ch.is_whitespace() {
            return;
        }
        if ch == '\\' {
            self.in_command = true;
            self.cmd_buf.clear();
            return;
        }
        if self.pending_script {
            if ch == '{' {
                self.pending_script = false;
                self.frames.push(TexFrame::Brace);
                return;
            }
            if ch == '\\' {
                self.pending_script = false;
                self.in_command = true;
                self.cmd_buf.clear();
                return;
            }
            if ch == '^' || ch == '_' {
                self.pending_script = true;
                return;
            }
            self.pending_script = false;
            return;
        }
        match ch {
            '^' | '_' => self.pending_script = true,
            '{' => {
                if let Some(TexFrame::EnvName { opened, .. }) = self.frames.last_mut() {
                    if !*opened {
                        *opened = true;
                        return;
                    }
                }
                self.frames.push(TexFrame::Brace);
            }
            '}' => self.close_brace(),
            '[' => {
                if matches!(
                    self.frames.last(),
                    Some(TexFrame::Cmd {
                        kind: TexCmdKind::Sqrt,
                        optional_seen: false,
                        ..
                    })
                ) {
                    self.frames.push(TexFrame::Bracket);
                }
            }
            ']' => {
                if matches!(self.frames.last(), Some(TexFrame::Bracket)) {
                    self.frames.pop();
                    if let Some(TexFrame::Cmd {
                        kind: TexCmdKind::Sqrt,
                        optional_seen,
                        ..
                    }) = self.frames.last_mut()
                    {
                        *optional_seen = true;
                    }
                }
            }
            _ => {
                if let Some(TexFrame::EnvName {
                    opened: true, buf, ..
                }) = self.frames.last_mut()
                {
                    buf.push(ch);
                }
            }
        }
    }

    fn close_brace(&mut self) {
        let Some(top) = self.frames.pop() else {
            self.error = true;
            return;
        };
        match top {
            TexFrame::Brace => {
                if let Some(TexFrame::Cmd { remaining, .. }) = self.frames.last_mut() {
                    if *remaining > 1 {
                        *remaining -= 1;
                    } else {
                        self.frames.pop();
                    }
                }
            }
            TexFrame::EnvName {
                begin,
                opened: true,
                buf,
            } => {
                if begin {
                    self.frames.push(TexFrame::Env(buf));
                } else {
                    match self.frames.pop() {
                        Some(TexFrame::Env(name)) if name == buf => {}
                        _ => self.error = true,
                    }
                }
            }
            _ => self.error = true,
        }
    }

    fn finish_command(&mut self, name: &str) {
        match name {
            "frac" | "binom" => self.frames.push(TexFrame::Cmd {
                kind: TexCmdKind::Plain,
                remaining: 2,
                optional_seen: false,
            }),
            "hat" | "overline" | "text" | "mathbb" => self.frames.push(TexFrame::Cmd {
                kind: TexCmdKind::Plain,
                remaining: 1,
                optional_seen: false,
            }),
            "sqrt" => self.frames.push(TexFrame::Cmd {
                kind: TexCmdKind::Sqrt,
                remaining: 1,
                optional_seen: false,
            }),
            "left" => self.pending_delim = Some(DelimRole::Left),
            "middle" => self.pending_delim = Some(DelimRole::Middle),
            "right" => self.pending_delim = Some(DelimRole::Right),
            "begin" => self.frames.push(TexFrame::EnvName {
                begin: true,
                opened: false,
                buf: String::new(),
            }),
            "end" => self.frames.push(TexFrame::EnvName {
                begin: false,
                opened: false,
                buf: String::new(),
            }),
            name if TEX_COMPLETE_COMMANDS.contains(&name) => {}
            "," | "\\" | "{" | "}" => {}
            "" => {}
            _ => self.error = true,
        }
    }

    fn retained_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<Self>()
            + self.frames.capacity() * std::mem::size_of::<TexFrame>()
            + self.cmd_buf.capacity();
        for frame in &self.frames {
            if let TexFrame::Env(name) = frame {
                bytes += name.capacity();
            } else if let TexFrame::EnvName { buf, .. } = frame {
                bytes += buf.capacity();
            }
        }
        bytes
    }

    fn status(&self) -> ScanStatus {
        if self.error {
            return ScanStatus::Error;
        }
        if self.in_command {
            if self.cmd_buf.is_empty() {
                return ScanStatus::Incomplete;
            }
            let name = self.cmd_buf.as_str();
            if TEX_COMPLETE_COMMANDS.contains(&name) {
                // Valid no-arg command at EOF.
            } else if name == "middle" || name == "end" {
                return ScanStatus::Error;
            } else if name == "frac"
                || name == "binom"
                || name == "hat"
                || name == "overline"
                || name == "text"
                || name == "mathbb"
                || name == "sqrt"
                || name == "left"
                || name == "right"
                || name == "begin"
                || TEX_COMMANDS.iter().any(|command| command.starts_with(name))
            {
                return ScanStatus::Incomplete;
            } else {
                return ScanStatus::Error;
            }
        }
        if self.pending_delim.is_some() {
            if self.delim_backslash {
                return ScanStatus::Error;
            }
            if matches!(self.pending_delim, Some(DelimRole::Middle)) {
                return ScanStatus::Error;
            }
            return ScanStatus::Incomplete;
        }
        if self.pending_script {
            return ScanStatus::Incomplete;
        }
        if let Some(TexFrame::EnvName { begin, .. }) = self.frames.last() {
            if !begin {
                return ScanStatus::Error;
            }
            return ScanStatus::Incomplete;
        }
        if !self.frames.is_empty() {
            return ScanStatus::Incomplete;
        }
        ScanStatus::Complete
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallName {
    Mat,
    Attach,
    Other,
}

#[derive(Debug)]
enum TypFrame {
    Paren { call: Option<CallName> },
    Bracket,
    Brace,
}

struct PendingOption {
    attach: bool,
    has_space: bool,
    value_started: bool,
}

struct TypstScanner {
    frames: Vec<TypFrame>,
    name: String,
    in_string: bool,
    string_has_content: bool,
    string_escape: bool,
    pending_script: bool,
    pending_option: Option<PendingOption>,
    attach_value: bool,
    error: bool,
}

impl TypstScanner {
    fn new() -> Self {
        Self {
            frames: Vec::new(),
            name: String::new(),
            in_string: false,
            string_has_content: false,
            string_escape: false,
            pending_script: false,
            pending_option: None,
            attach_value: false,
            error: false,
        }
    }

    fn push(&mut self, chunk: &str) {
        for ch in chunk.chars() {
            self.push_char(ch);
        }
    }

    fn top_call(&self) -> Option<CallName> {
        match self.frames.last() {
            Some(TypFrame::Paren { call }) => *call,
            _ => None,
        }
    }

    fn push_char(&mut self, ch: char) {
        if self.error {
            return;
        }
        if self.in_string {
            if self.string_escape {
                self.string_escape = false;
                self.string_has_content = true;
                return;
            }
            if ch == '\\' {
                self.string_escape = true;
            } else if ch == '"' {
                self.in_string = false;
                self.string_has_content = false;
                if self.pending_option.is_some() {
                    self.pending_option = None;
                }
            } else {
                self.string_has_content = true;
            }
            return;
        }
        if let Some(option) = self.pending_option.as_mut() {
            if ch.is_whitespace() {
                option.has_space = true;
                return;
            }
            if option.attach {
                self.pending_option = None;
                self.attach_value = true;
            } else {
                if !option.value_started && ch == '"' {
                    self.in_string = true;
                    self.string_has_content = false;
                    self.string_escape = false;
                    return;
                }
                self.error = true;
                return;
            }
        }
        if !self.name.is_empty() {
            if ch.is_alphabetic() {
                self.name.push(ch);
                return;
            }
            if ch == ':' && self.name == "delim" && self.top_call() == Some(CallName::Mat) {
                self.name.clear();
                self.pending_option = Some(PendingOption {
                    attach: false,
                    has_space: false,
                    value_started: false,
                });
                return;
            }
            let name = std::mem::take(&mut self.name);
            if self.finish_name(&name, Some(ch)) {
                if self.error {
                    return;
                }
                if ch == '(' {
                    return;
                }
            } else {
                return;
            }
        }
        if ch.is_whitespace() {
            return;
        }
        if ch.is_alphabetic() {
            self.name.push(ch);
            if self.pending_script {
                self.pending_script = false;
            }
            return;
        }
        if self.pending_script {
            if ch == '(' {
                self.pending_script = false;
                self.frames.push(TypFrame::Paren { call: None });
                return;
            }
            if ch == '{' {
                self.pending_script = false;
                self.frames.push(TypFrame::Brace);
                return;
            }
            if ch == '^' || ch == '_' {
                return;
            }
            self.pending_script = false;
            return;
        }
        match ch {
            '"' => {
                self.in_string = true;
                self.string_has_content = false;
                self.string_escape = false;
            }
            ',' if self.top_call() == Some(CallName::Attach) => {
                self.attach_value = false;
            }
            '^' | '_' => self.pending_script = true,
            '(' => {
                if self.pending_option.is_some() {
                    self.error = true;
                } else {
                    self.frames.push(TypFrame::Paren { call: None });
                }
            }
            ')' => {
                if matches!(self.frames.last(), Some(TypFrame::Paren { .. })) {
                    self.frames.pop();
                } else {
                    self.error = true;
                }
            }
            '[' => self.frames.push(TypFrame::Bracket),
            ']' => {
                if matches!(self.frames.last(), Some(TypFrame::Bracket)) {
                    self.frames.pop();
                } else {
                    self.error = true;
                }
            }
            '{' => self.frames.push(TypFrame::Brace),
            '}' => {
                if matches!(self.frames.last(), Some(TypFrame::Brace)) {
                    self.frames.pop();
                } else {
                    self.error = true;
                }
            }
            _ => {}
        }
    }

    fn finish_name(&mut self, name: &str, lookahead: Option<char>) -> bool {
        let single = name.chars().count() == 1;
        let complete = single || TYPST_COMPLETE_NAMES.contains(&name);
        let function = TYPST_FUNCTIONS.contains(&name);
        if lookahead == Some(':') {
            if name == "delim" && self.top_call() == Some(CallName::Mat) {
                self.pending_option = Some(PendingOption {
                    attach: false,
                    has_space: false,
                    value_started: false,
                });
                return true;
            }
            if TYPST_ATTACH_OPTIONS.contains(&name) && self.top_call() == Some(CallName::Attach) {
                self.pending_option = Some(PendingOption {
                    attach: true,
                    has_space: false,
                    value_started: false,
                });
                return true;
            }
            self.error = true;
            return false;
        }
        if function && lookahead == Some('(') {
            let call = match name {
                "mat" => Some(CallName::Mat),
                "attach" => Some(CallName::Attach),
                _ => Some(CallName::Other),
            };
            self.pending_script = false;
            self.frames.push(TypFrame::Paren { call });
            return true;
        }
        if complete {
            return true;
        }
        self.error = true;
        false
    }

    fn retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.frames.capacity() * std::mem::size_of::<TypFrame>()
            + self.name.capacity()
    }

    fn status(&self) -> ScanStatus {
        if self.error {
            return ScanStatus::Error;
        }
        if self.in_string {
            if self.string_has_content {
                return ScanStatus::Incomplete;
            }
            return ScanStatus::Error;
        }
        if let Some(option) = &self.pending_option {
            if option.attach {
                return ScanStatus::Incomplete;
            }
            return ScanStatus::Error;
        }
        if !self.name.is_empty() {
            let name = self.name.as_str();
            if name.chars().count() == 1 {
                if self.top_call() == Some(CallName::Attach)
                    && !self.attach_value
                    && TYPST_ATTACH_OPTIONS
                        .iter()
                        .any(|option| option.starts_with(name))
                {
                    return ScanStatus::Error;
                }
            } else if TYPST_COMPLETE_NAMES.contains(&name) {
            } else if TYPST_FUNCTIONS.contains(&name) {
                if matches!(name, "mat" | "vec" | "cases") {
                    return ScanStatus::Error;
                }
                return ScanStatus::Incomplete;
            } else if TYPST_FUNCTIONS
                .iter()
                .chain(TYPST_COMPLETE_NAMES.iter())
                .any(|known| known.starts_with(name))
            {
                return ScanStatus::Incomplete;
            } else {
                return ScanStatus::Error;
            }
        }
        if self.pending_script {
            return ScanStatus::Incomplete;
        }
        if !self.frames.is_empty() {
            return ScanStatus::Incomplete;
        }
        ScanStatus::Complete
    }
}

enum Scanner {
    Tex(TexScanner),
    Typst(TypstScanner),
}

impl Scanner {
    fn new(format: InputFormat) -> Self {
        match format {
            InputFormat::Tex => Self::Tex(TexScanner::new()),
            InputFormat::TypstMath => Self::Typst(TypstScanner::new()),
            other => panic!("unsupported corpus format: {other:?}"),
        }
    }

    fn push(&mut self, chunk: &str) {
        match self {
            Self::Tex(scanner) => scanner.push(chunk),
            Self::Typst(scanner) => scanner.push(chunk),
        }
    }

    fn status(&self) -> ScanStatus {
        match self {
            Self::Tex(scanner) => scanner.status(),
            Self::Typst(scanner) => scanner.status(),
        }
    }

    fn retained_bytes(&self) -> usize {
        match self {
            Self::Tex(scanner) => scanner.retained_bytes(),
            Self::Typst(scanner) => scanner.retained_bytes(),
        }
    }
}

fn compare_statuses() -> (usize, usize) {
    let mut total = 0usize;
    let mut mismatches = 0usize;
    for (format, source) in CORPUS {
        let mut scanner = Scanner::new(*format);
        let mut previous = 0usize;
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            scanner.push(&source[previous..index]);
            previous = index;
            let prefix = &source[..index];
            let expected = stateless_status(*format, prefix);
            let actual = scanner.status();
            total += 1;
            if expected != actual {
                mismatches += 1;
                println!(
                    "MISMATCH {format:?} {prefix:?}: stateless={expected:?} stateful={actual:?}"
                );
            }
        }
    }
    (total, mismatches)
}

fn percentile(sorted: &[u64], numerator: usize, denominator: usize) -> u64 {
    let index = (sorted.len().saturating_sub(1) * numerator) / denominator;
    sorted[index]
}

fn detailed_stats() {
    let mut complete = 0usize;
    let mut incomplete = 0usize;
    let mut errors = 0usize;
    let mut marker_codes: BTreeMap<String, usize> = BTreeMap::new();
    let mut error_codes: BTreeMap<String, usize> = BTreeMap::new();
    for (format, source) in CORPUS {
        for prefix in prefixes(source) {
            match parse_partial_with_format(
                prefix.as_bytes(),
                *format,
                &ParseOptions::default(),
                &InputLimits::default(),
            ) {
                Ok(parsed) => {
                    if parsed.complete {
                        complete += 1;
                    } else {
                        incomplete += 1;
                    }
                    for part in parsed.incomplete {
                        *marker_codes.entry(part.code).or_default() += 1;
                    }
                }
                Err(error) => {
                    errors += 1;
                    *error_codes.entry(error.code).or_default() += 1;
                }
            }
        }
    }
    println!(
        "details: complete={complete} incomplete={incomplete} errors={errors} marker_total={}",
        marker_codes.values().sum::<usize>()
    );
    println!("marker_codes={marker_codes:?}");
    println!("error_codes={error_codes:?}");
}

fn benchmark() {
    const REPS: usize = 200;
    let updates = CORPUS
        .iter()
        .map(|(_, source)| source.chars().count() + 1)
        .sum::<usize>();
    assert_eq!(updates, 575);

    let mut complete = 0usize;
    let mut incomplete = 0usize;
    let mut errors = 0usize;
    let mut stateless_reparsed_bytes = 0u64;
    let mut full_bytes = 0u64;
    for (format, source) in CORPUS {
        full_bytes += source.len() as u64;
        for prefix in prefixes(source) {
            stateless_reparsed_bytes += prefix.len() as u64;
            match stateless_status(*format, prefix) {
                ScanStatus::Complete => complete += 1,
                ScanStatus::Incomplete => incomplete += 1,
                ScanStatus::Error => errors += 1,
            }
        }
    }

    let mut stateful_retained_max = 0usize;
    let mut stateful_scanned_bytes = 0u64;
    for (format, source) in CORPUS {
        let mut scanner = Scanner::new(*format);
        let mut previous = 0usize;
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let chunk = &source[previous..index];
            previous = index;
            stateful_scanned_bytes += chunk.len() as u64;
            scanner.push(chunk);
            stateful_retained_max = stateful_retained_max.max(scanner.retained_bytes());
        }
    }

    // Warm up both arms.
    for _ in 0..10 {
        for (format, source) in CORPUS {
            for prefix in prefixes(source) {
                black_box(stateless_status(*format, prefix));
            }
            let mut scanner = Scanner::new(*format);
            let mut previous = 0usize;
            for (index, _) in source
                .char_indices()
                .chain(std::iter::once((source.len(), '\0')))
            {
                scanner.push(&source[previous..index]);
                previous = index;
                black_box(scanner.status());
            }
        }
    }

    let mut stateless_samples = Vec::with_capacity(updates * REPS);
    let start = Instant::now();
    for _ in 0..REPS {
        for (format, source) in CORPUS {
            for prefix in prefixes(source) {
                let call_start = Instant::now();
                let status = stateless_status(*format, prefix);
                let elapsed = call_start.elapsed();
                black_box(status);
                stateless_samples.push(elapsed.as_nanos() as u64);
            }
        }
    }
    let stateless_total_ns = start.elapsed().as_nanos() as u64;

    let mut stateful_samples = Vec::with_capacity(updates * REPS);
    let start = Instant::now();
    for _ in 0..REPS {
        for (format, source) in CORPUS {
            let mut scanner = Scanner::new(*format);
            let mut previous = 0usize;
            for (index, _) in source
                .char_indices()
                .chain(std::iter::once((source.len(), '\0')))
            {
                let chunk = &source[previous..index];
                previous = index;
                let call_start = Instant::now();
                scanner.push(chunk);
                let status = scanner.status();
                let elapsed = call_start.elapsed();
                black_box(status);
                stateful_samples.push(elapsed.as_nanos() as u64);
            }
        }
    }
    let stateful_total_ns = start.elapsed().as_nanos() as u64;

    stateless_samples.sort_unstable();
    stateful_samples.sort_unstable();
    let calls = (updates * REPS) as u64;

    println!("updates={updates} reps={REPS} calls={calls}");
    println!("statuses: complete={complete} incomplete={incomplete} errors={errors}");
    println!(
        "bytes per pass: stateless_reparsed={stateless_reparsed_bytes} stateful_scanned={stateful_scanned_bytes} full_source={full_bytes} ratio={:.2}",
        stateless_reparsed_bytes as f64 / stateful_scanned_bytes as f64
    );
    println!("stateful_retained_bytes_max={stateful_retained_max}");
    println!(
        "stateless: p50={}ns p95={}ns p99={}ns max={}ns mean_batch={:.1}ns",
        percentile(&stateless_samples, 50, 100),
        percentile(&stateless_samples, 95, 100),
        percentile(&stateless_samples, 99, 100),
        stateless_samples.last().copied().unwrap_or(0),
        stateless_total_ns as f64 / calls as f64
    );
    println!(
        "stateful: p50={}ns p95={}ns p99={}ns max={}ns mean_batch={:.1}ns",
        percentile(&stateful_samples, 50, 100),
        percentile(&stateful_samples, 95, 100),
        percentile(&stateful_samples, 99, 100),
        stateful_samples.last().copied().unwrap_or(0),
        stateful_total_ns as f64 / calls as f64
    );
    println!(
        "speedup mean_batch={:.1}x p50={:.1}x p95={:.1}x",
        (stateless_total_ns as f64 / calls as f64) / (stateful_total_ns as f64 / calls as f64),
        percentile(&stateless_samples, 50, 100) as f64
            / percentile(&stateful_samples, 50, 100) as f64,
        percentile(&stateless_samples, 95, 100) as f64
            / percentile(&stateful_samples, 95, 100) as f64
    );
}

fn main() {
    let (total, mismatches) = compare_statuses();
    println!("statuses: total={total} mismatches={mismatches}");
    assert_eq!(
        mismatches, 0,
        "stateful prototype must match stateless statuses"
    );
    detailed_stats();
    benchmark();
}
