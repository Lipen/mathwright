//! TeX command vocabulary: symbol table, atom classes, accent glyphs and color names.

use mathwright_ir::{IrColor as Color, MathRole};

use super::ir::AtomClass;
use super::symbol_battery::{
    ADDITIONAL_BIN_CHARS, ADDITIONAL_REL_CHARS, ADDITIONAL_SYMBOLS, SYMBOL_CLASS_OVERRIDES,
    TEXT_SYMBOLS,
};

/// Binary operator characters (spacing class `Bin`).
pub const BIN_CHARS: &str = "+−-±∓×÷·∗⋆∘∪∩∧∨⊕⊗∖△";
/// Relation characters (spacing class `Rel`).
pub const REL_CHARS: &str = "=<>≤≥≈≠≡∼≃≅∝≪≫→←↔⇒⇐⇔⟶⟵⟷⟸⟹⟺↦↑↓↕⇑⇓↪↩⇌∈∉∋⊂⊆⊃⊇⊊⊋∣∥⊥⊢⊨";
/// Punctuation characters (spacing class `Punct`).
pub const PUNCT_CHARS: &str = ",;:";
/// Opening delimiter characters (spacing class `Open`).
pub const OPEN_CHARS: &str = "([{⟨⌊⌈";
/// Closing delimiter characters (spacing class `Close`).
pub const CLOSE_CHARS: &str = ")]}⟩⌋⌉";

/// Classifies a rendered character.
pub fn char_class(ch: char) -> AtomClass {
    match ch {
        '−' => AtomClass::Bin,
        ':' | ';' | ',' => AtomClass::Punct,
        '⨀' => AtomClass::Op,
        '|' => AtomClass::Ord,
        _ if REL_CHARS.contains(ch) || ADDITIONAL_REL_CHARS.contains(ch) => AtomClass::Rel,
        _ if BIN_CHARS.contains(ch) || ADDITIONAL_BIN_CHARS.contains(ch) => AtomClass::Bin,
        _ if PUNCT_CHARS.contains(ch) => AtomClass::Punct,
        _ if OPEN_CHARS.contains(ch) => AtomClass::Open,
        _ if CLOSE_CHARS.contains(ch) => AtomClass::Close,
        _ => AtomClass::Ord,
    }
}

/// Returns a command-specific spacing class when a glyph has multiple TeX meanings.
pub fn symbol_class(name: &str) -> Option<AtomClass> {
    SYMBOL_CLASS_OVERRIDES.iter().find_map(|(command, class)| {
        (*command == name).then_some(match *class {
            "Rel" => AtomClass::Rel,
            "Bin" => AtomClass::Bin,
            "Open" => AtomClass::Open,
            "Close" => AtomClass::Close,
            "Punct" => AtomClass::Punct,
            "Inner" => AtomClass::Inner,
            _ => AtomClass::Ord,
        })
    })
}

/// Returns the neutral spacing role for one rendered TeX glyph.
pub fn glyph_role(glyph: char) -> MathRole {
    match char_class(glyph) {
        AtomClass::Ord => MathRole::Ordinary,
        AtomClass::Op => MathRole::Operator,
        AtomClass::Bin => MathRole::Binary,
        AtomClass::Rel => MathRole::Relation,
        AtomClass::Open => MathRole::Opening,
        AtomClass::Close => MathRole::Closing,
        AtomClass::Punct => MathRole::Punctuation,
        AtomClass::Inner => MathRole::Inner,
    }
}

/// Returns whether `prefix` is a strict prefix of a known TeX command name.
pub fn is_command_prefix(prefix: &str) -> bool {
    const NAMES: &[&str] = &[
        "lbrace",
        "rbrace",
        "lvert",
        "rvert",
        "lVert",
        "rVert",
        "langle",
        "rangle",
        "lfloor",
        "rfloor",
        "lceil",
        "rceil",
        "lbrack",
        "rbrack",
        "lgroup",
        "rgroup",
        "llbracket",
        "rrbracket",
        "backslash",
        "setminus",
        "uparrow",
        "downarrow",
        "updownarrow",
        "Uparrow",
        "Downarrow",
        "sum",
        "prod",
        "coprod",
        "bigcup",
        "bigcap",
        "bigoplus",
        "bigotimes",
        "bigvee",
        "bigwedge",
        "biguplus",
        "bigsqcup",
        "int",
        "iint",
        "iiint",
        "oint",
        "lim",
        "limsup",
        "liminf",
        "max",
        "min",
        "sup",
        "inf",
        "det",
        "gcd",
        "ker",
        "sin",
        "cos",
        "tan",
        "cot",
        "sec",
        "csc",
        "arcsin",
        "arccos",
        "arctan",
        "sinh",
        "cosh",
        "tanh",
        "coth",
        "log",
        "ln",
        "lg",
        "exp",
        "arg",
        "dim",
        "deg",
        "hom",
        "Pr",
        "hat",
        "tilde",
        "vec",
        "overbrace",
        "underbrace",
        "acute",
        "grave",
        "breve",
        "check",
        "mathring",
        "quad",
        "qquad",
        "big",
        "Big",
        "bigg",
        "Bigg",
    ];
    NAMES
        .iter()
        .any(|name| name.len() > prefix.len() && name.starts_with(prefix))
        || SYMBOLS_TABLE
            .iter()
            .chain(ADDITIONAL_SYMBOLS.iter())
            .chain(TEXT_SYMBOLS.iter())
            .any(|(name, _)| name.len() > prefix.len() && name.starts_with(prefix))
}

/// Returns one canonical TeX command name that renders a single glyph.
///
/// Existing commands win over additional aliases, and each table is sorted by
/// command name, so the result is deterministic.
pub fn symbol_command(glyph: char) -> Option<&'static str> {
    let matches = |(name, value): &(&'static str, &'static str)| {
        let mut chars = value.chars();
        (chars.next() == Some(glyph) && chars.next().is_none()).then_some(*name)
    };
    SYMBOLS_TABLE.iter().find_map(matches).or_else(|| {
        ADDITIONAL_SYMBOLS
            .iter()
            .filter(|(_, value)| !value.is_ascii())
            .find_map(matches)
    })
}

/// Returns a canonical TeX delimiter token for a single delimiter glyph.
///
/// The returned token is accepted after `\left`, `\right`, `\middle` and
/// the `\big` command family.
pub fn delimiter_source(glyph: char) -> Option<&'static str> {
    match glyph {
        '(' => Some("("),
        ')' => Some(")"),
        '[' => Some("["),
        ']' => Some("]"),
        '⟮' => Some("\\lgroup"),
        '⟯' => Some("\\rgroup"),
        '⟦' => Some("\\llbracket"),
        '⟧' => Some("\\rrbracket"),
        '|' => Some("|"),
        '/' => Some("/"),
        '<' => Some("<"),
        '>' => Some(">"),
        '{' => Some("\\{"),
        '}' => Some("\\}"),
        '‖' => Some("\\Vert"),
        '⟨' => Some("\\langle"),
        '⟩' => Some("\\rangle"),
        '⌊' => Some("\\lfloor"),
        '⌋' => Some("\\rfloor"),
        '⌈' => Some("\\lceil"),
        '⌉' => Some("\\rceil"),
        '\\' => Some("\\backslash"),
        '∖' => Some("\\setminus"),
        '↑' => Some("\\uparrow"),
        '↓' => Some("\\downarrow"),
        '↕' => Some("\\updownarrow"),
        '⇑' => Some("\\Uparrow"),
        '⇓' => Some("\\Downarrow"),
        _ => None,
    }
}

/// Returns one canonical TeX command name for a glyph and operator role.
pub fn symbol_command_for_role(glyph: char, role: MathRole) -> Option<&'static str> {
    for table in [SYMBOLS_TABLE, ADDITIONAL_SYMBOLS] {
        for &(name, value) in table {
            let mut chars = value.chars();
            if chars.next() != Some(glyph) || chars.next().is_some() {
                continue;
            }
            let class = if table == ADDITIONAL_SYMBOLS {
                symbol_class(name).unwrap_or_else(|| char_class(glyph))
            } else {
                char_class(glyph)
            };
            if glyph_role_from_class(class) == role {
                return Some(name);
            }
        }
    }
    None
}

fn glyph_role_from_class(class: AtomClass) -> MathRole {
    match class {
        AtomClass::Ord => MathRole::Ordinary,
        AtomClass::Op => MathRole::Operator,
        AtomClass::Bin => MathRole::Binary,
        AtomClass::Rel => MathRole::Relation,
        AtomClass::Open => MathRole::Opening,
        AtomClass::Close => MathRole::Closing,
        AtomClass::Punct => MathRole::Punctuation,
        AtomClass::Inner => MathRole::Inner,
    }
}

/// Returns whether `prefix` is a strict prefix of a known TeX delimiter name.
pub(crate) fn is_delimiter_prefix(prefix: &str) -> bool {
    const NAMES: &[&str] = &[
        "{",
        "}",
        "|",
        "vert",
        "lvert",
        "rvert",
        "Vert",
        "lVert",
        "rVert",
        "langle",
        "lang",
        "rangle",
        "rang",
        "lfloor",
        "rfloor",
        "lceil",
        "rceil",
        "lbrack",
        "rbrack",
        "lgroup",
        "rgroup",
        "llbracket",
        "rrbracket",
        "backslash",
        "setminus",
        "uparrow",
        "downarrow",
        "updownarrow",
        "Uparrow",
        "Downarrow",
    ];
    NAMES
        .iter()
        .any(|name| name.len() > prefix.len() && name.starts_with(prefix))
}

/// Returns whether `text` is a strict prefix of a supported TeX color value.
pub(crate) fn is_color_prefix(text: &str) -> bool {
    const NAMES: &[&str] = &[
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
    let text = text.trim().to_ascii_lowercase();
    if text.is_empty() {
        return true;
    }
    if NAMES.iter().any(|name| name.starts_with(&text)) {
        return true;
    }
    let hex = text.strip_prefix('#').unwrap_or(&text);
    if hex.len() > 8 {
        return false;
    }
    hex.chars().all(|ch| ch.is_ascii_hexdigit())
}

/// Maps a TeX delimiter command name to its rendered glyph.
pub fn delimiter_glyph(name: &str) -> Option<char> {
    match name {
        "{" | "lbrace" => Some('{'),
        "}" | "rbrace" => Some('}'),
        "|" => Some('‖'),
        "vert" | "lvert" | "rvert" => Some('|'),
        "Vert" | "lVert" | "rVert" => Some('‖'),
        "langle" | "lang" => Some('⟨'),
        "rangle" | "rang" => Some('⟩'),
        "lfloor" => Some('⌊'),
        "rfloor" => Some('⌋'),
        "lceil" => Some('⌈'),
        "rceil" => Some('⌉'),
        "lbrack" => Some('['),
        "rbrack" => Some(']'),
        "lgroup" => Some('⟮'),
        "rgroup" => Some('⟯'),
        "llbracket" => Some('⟦'),
        "rrbracket" => Some('⟧'),
        "backslash" => Some('\\'),
        "setminus" => Some('∖'),
        "uparrow" => Some('↑'),
        "downarrow" => Some('↓'),
        "updownarrow" => Some('↕'),
        "Uparrow" => Some('⇑'),
        "Downarrow" => Some('⇓'),
        _ => None,
    }
}

/// Sorted command-to-glyph table.
pub static SYMBOLS_TABLE: &[(&str, &str)] = &[
    ("#", "#"),
    ("$", "$"),
    ("%", "%"),
    ("&", "&"),
    ("Delta", "Δ"),
    ("Downarrow", "⇓"),
    ("Gamma", "Γ"),
    ("Lambda", "Λ"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("Longleftarrow", "⟸"),
    ("Longleftrightarrow", "⟺"),
    ("Longrightarrow", "⟹"),
    ("Omega", "Ω"),
    ("Phi", "Φ"),
    ("Pi", "Π"),
    ("Psi", "Ψ"),
    ("Rightarrow", "⇒"),
    ("Sigma", "Σ"),
    ("Theta", "Θ"),
    ("Uparrow", "⇑"),
    ("Upsilon", "Υ"),
    ("Vert", "‖"),
    ("Xi", "Ξ"),
    ("_", "_"),
    ("aleph", "ℵ"),
    ("alpha", "α"),
    ("angle", "∠"),
    ("approx", "≈"),
    ("ast", "∗"),
    ("backslash", "\\"),
    ("because", "∵"),
    ("beta", "β"),
    ("bigcap", "⋂"),
    ("bigcup", "⋃"),
    ("bigoplus", "⨁"),
    ("bigotimes", "⨂"),
    ("bigsqcup", "⨆"),
    ("biguplus", "⨄"),
    ("bigvee", "⋁"),
    ("bigwedge", "⋀"),
    ("bot", "⊥"),
    ("bullet", "•"),
    ("cap", "∩"),
    ("cdot", "·"),
    ("cdots", "⋯"),
    ("chi", "χ"),
    ("circ", "∘"),
    ("cong", "≅"),
    ("coprod", "∐"),
    ("cup", "∪"),
    ("ddots", "⋱"),
    ("degree", "°"),
    ("delta", "δ"),
    ("div", "÷"),
    ("dots", "…"),
    ("downarrow", "↓"),
    ("ell", "ℓ"),
    ("emptyset", "∅"),
    ("epsilon", "ϵ"),
    ("equiv", "≡"),
    ("eta", "η"),
    ("exists", "∃"),
    ("forall", "∀"),
    ("gamma", "γ"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("gets", "←"),
    ("gg", "≫"),
    ("hbar", "ℏ"),
    ("hookleftarrow", "↩"),
    ("hookrightarrow", "↪"),
    ("iff", "⇔"),
    ("iiint", "∭"),
    ("iint", "∬"),
    ("implies", "⇒"),
    ("in", "∈"),
    ("infty", "∞"),
    ("int", "∫"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lVert", "‖"),
    ("lambda", "λ"),
    ("land", "∧"),
    ("lang", "⟨"),
    ("langle", "⟨"),
    ("lbrace", "{"),
    ("lceil", "⌈"),
    ("ldots", "…"),
    ("le", "≤"),
    ("leftarrow", "←"),
    ("leftrightarrow", "↔"),
    ("leq", "≤"),
    ("lfloor", "⌊"),
    ("ll", "≪"),
    ("lnot", "¬"),
    ("longleftarrow", "⟵"),
    ("longleftrightarrow", "⟷"),
    ("longrightarrow", "⟶"),
    ("lor", "∨"),
    ("lvert", "|"),
    ("mapsto", "↦"),
    ("mid", "|"),
    ("models", "⊨"),
    ("mp", "∓"),
    ("mu", "μ"),
    ("nabla", "∇"),
    ("ne", "≠"),
    ("neg", "¬"),
    ("neq", "≠"),
    ("ni", "∋"),
    ("notin", "∉"),
    ("nu", "ν"),
    ("oint", "∮"),
    ("omega", "ω"),
    ("omicron", "ο"),
    ("oplus", "⊕"),
    ("otimes", "⊗"),
    ("parallel", "∥"),
    ("partial", "∂"),
    ("perp", "⊥"),
    ("phi", "ϕ"),
    ("pi", "π"),
    ("pm", "±"),
    ("prime", "′"),
    ("prod", "∏"),
    ("propto", "∝"),
    ("psi", "ψ"),
    ("rVert", "‖"),
    ("rang", "⟩"),
    ("rangle", "⟩"),
    ("rbrace", "}"),
    ("rceil", "⌉"),
    ("rfloor", "⌋"),
    ("rho", "ρ"),
    ("rightarrow", "→"),
    ("rightleftharpoons", "⇌"),
    ("rvert", "|"),
    ("setminus", "∖"),
    ("sigma", "σ"),
    ("sim", "∼"),
    ("simeq", "≃"),
    ("star", "⋆"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("subsetneq", "⊊"),
    ("sum", "∑"),
    ("supset", "⊃"),
    ("supseteq", "⊇"),
    ("supsetneq", "⊋"),
    ("tau", "τ"),
    ("therefore", "∴"),
    ("theta", "θ"),
    ("times", "×"),
    ("to", "→"),
    ("top", "⊤"),
    ("triangle", "△"),
    ("uparrow", "↑"),
    ("updownarrow", "↕"),
    ("upsilon", "υ"),
    ("varepsilon", "ε"),
    ("varnothing", "∅"),
    ("varphi", "φ"),
    ("varpi", "ϖ"),
    ("varrho", "ϱ"),
    ("varsigma", "ς"),
    ("vartheta", "ϑ"),
    ("vdash", "⊢"),
    ("vdots", "⋮"),
    ("vee", "∨"),
    ("vert", "|"),
    ("wedge", "∧"),
    ("xi", "ξ"),
    ("zeta", "ζ"),
    ("{", "{"),
    ("|", "‖"),
    ("}", "}"),
];

/// Iterates over all math symbol commands and their glyphs.
pub fn all_symbols() -> impl Iterator<Item = (&'static str, &'static str)> {
    SYMBOLS_TABLE
        .iter()
        .chain(ADDITIONAL_SYMBOLS.iter())
        .copied()
}

/// Looks up a command name in the symbol tables.
pub fn symbol(name: &str) -> Option<&'static str> {
    for table in [SYMBOLS_TABLE, ADDITIONAL_SYMBOLS] {
        if let Ok(index) = table.binary_search_by(|(key, _)| (*key).cmp(name)) {
            return Some(table[index].1);
        }
    }
    None
}

/// Looks up a text-mode TeX command by name.
pub fn text_symbol(name: &str) -> Option<&'static str> {
    TEXT_SYMBOLS
        .binary_search_by(|(key, _)| (*key).cmp(name))
        .ok()
        .map(|index| TEXT_SYMBOLS[index].1)
}

/// Returns the shortest canonical text command for one glyph.
pub fn text_command(glyph: char) -> Option<&'static str> {
    TEXT_SYMBOLS
        .iter()
        .filter(|(_, value)| {
            let mut chars = value.chars();
            chars.next() == Some(glyph) && chars.next().is_none()
        })
        .min_by_key(|(name, _)| (name.len(), *name))
        .map(|(name, _)| *name)
}

/// Large operators displayed above and below their limits in display style.
pub fn is_large_operator(name: &str) -> bool {
    matches!(
        name,
        "sum"
            | "prod"
            | "coprod"
            | "bigcup"
            | "bigcap"
            | "bigoplus"
            | "bigotimes"
            | "bigvee"
            | "bigwedge"
            | "biguplus"
            | "bigsqcup"
            | "bigodot"
    )
}

/// Integral operators (limits suppressed by default) mapped to their glyph.
pub fn integral_operator(name: &str) -> Option<&'static str> {
    match name {
        "int" | "intop" | "smallint" => Some("∫"),
        "iint" => Some("∬"),
        "iiint" => Some("∭"),
        "oint" => Some("∮"),
        "oiint" => Some("∯"),
        "oiiint" => Some("∰"),
        _ => None,
    }
}

/// Limit-style operators with default limits in display style mapped to display text.
pub fn limit_operator(name: &str) -> Option<&'static str> {
    match name {
        "lim" => Some("lim"),
        "limsup" => Some("lim sup"),
        "liminf" => Some("lim inf"),
        "max" => Some("max"),
        "min" => Some("min"),
        "sup" => Some("sup"),
        "inf" => Some("inf"),
        "det" => Some("det"),
        "gcd" => Some("gcd"),
        "ker" => Some("ker"),
        _ => None,
    }
}

/// Function names rendered upright with class `Op`.
pub fn function_operator(name: &str) -> Option<&'static str> {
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

/// Accent glyph characters keyed by canonical accent name.
pub fn accent_glyph(name: &str) -> Option<char> {
    match name {
        "hat" => Some('\u{0302}'),
        "tilde" => Some('\u{0303}'),
        "vec" => Some('\u{20D7}'),
        "overbrace" => Some('\u{23DE}'),
        "underbrace" => Some('\u{23DF}'),
        "acute" => Some('\u{0301}'),
        "grave" => Some('\u{0300}'),
        "breve" => Some('\u{0306}'),
        "check" => Some('\u{030C}'),
        "mathring" => Some('\u{030A}'),
        _ => None,
    }
}

/// Parses a KaTeX-style color name or hex literal.
pub fn parse_color(spec: &str) -> Option<Color> {
    let text = spec.trim();
    let named = match text.to_ascii_lowercase().as_str() {
        "black" => Some(Color::rgb(0x00, 0x00, 0x00)),
        "white" => Some(Color::rgb(0xFF, 0xFF, 0xFF)),
        "red" => Some(Color::rgb(0xFF, 0x00, 0x00)),
        "green" => Some(Color::rgb(0x00, 0x80, 0x00)),
        "blue" => Some(Color::rgb(0x00, 0x00, 0xFF)),
        "cyan" => Some(Color::rgb(0x00, 0xFF, 0xFF)),
        "magenta" => Some(Color::rgb(0xFF, 0x00, 0xFF)),
        "yellow" => Some(Color::rgb(0xFF, 0xFF, 0x00)),
        "gray" | "grey" => Some(Color::rgb(0x80, 0x80, 0x80)),
        "darkgray" => Some(Color::rgb(0xA9, 0xA9, 0xA9)),
        "lightgray" => Some(Color::rgb(0xD3, 0xD3, 0xD3)),
        "orange" => Some(Color::rgb(0xFF, 0xA5, 0x00)),
        "purple" => Some(Color::rgb(0x80, 0x00, 0x80)),
        "brown" => Some(Color::rgb(0xA5, 0x2A, 0x2A)),
        "lime" => Some(Color::rgb(0x00, 0xFF, 0x00)),
        "olive" => Some(Color::rgb(0x80, 0x80, 0x00)),
        "navy" => Some(Color::rgb(0x00, 0x00, 0x80)),
        "teal" => Some(Color::rgb(0x00, 0x80, 0x80)),
        "maroon" => Some(Color::rgb(0x80, 0x00, 0x00)),
        "pink" => Some(Color::rgb(0xFF, 0xC0, 0xCB)),
        "violet" => Some(Color::rgb(0xEE, 0x82, 0xEE)),
        "indigo" => Some(Color::rgb(0x4B, 0x00, 0x82)),
        "gold" => Some(Color::rgb(0xFF, 0xD7, 0x00)),
        "silver" => Some(Color::rgb(0xC0, 0xC0, 0xC0)),
        "aqua" => Some(Color::rgb(0x00, 0xFF, 0xFF)),
        "fuchsia" => Some(Color::rgb(0xFF, 0x00, 0xFF)),
        _ => None,
    };
    named.or_else(|| Color::parse_hex(text))
}

/// Horizontal spacing factor in `em` for spacing commands and control symbols.
pub fn spacing_factor(command: &str) -> Option<f64> {
    match command {
        "," => Some(3.0 / 18.0),
        ":" => Some(4.0 / 18.0),
        ";" => Some(5.0 / 18.0),
        "!" => Some(-3.0 / 18.0),
        " " => Some(1.0 / 3.0),
        "quad" => Some(1.0),
        "qquad" => Some(2.0),
        "~" => Some(1.0 / 3.0),
        _ => None,
    }
}

/// Scale factor for `\big` family commands.
pub fn big_delimiter_scale(base: &str) -> Option<f64> {
    match base {
        "big" => Some(1.2),
        "Big" => Some(1.8),
        "bigg" => Some(2.4),
        "Bigg" => Some(3.0),
        _ => None,
    }
}
