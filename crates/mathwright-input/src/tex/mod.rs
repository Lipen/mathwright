//! TeX math subset frontend.

mod convert;
mod ir;
mod parser;
mod symbol_battery;
mod vocabulary;

use mathwright_ir::{MathIrDocument, NodeId, SourceSpan};

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::extension::builtin_registry;
use crate::limits::{InputLimits, validate_ir_limits};
use crate::partial::IncompletePart;
use crate::preamble::Preamble;

pub use vocabulary::{
    all_symbols, delimiter_glyph, delimiter_source, glyph_role, symbol_command,
    symbol_command_for_role, text_command,
};

/// Stable format identifier for TeX.
pub const TEX_INPUT_FORMAT: &str = "tex";
/// Input schema version reported by the TeX frontend.
pub use mathwright_contract::TEX_INPUT_VERSION;

/// Set of built-in math-mode TeX extensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TexExtensions(u8);

impl TexExtensions {
    /// Commands emulating the math-mode surface of `amsmath`.
    pub const AMSMATH: Self = Self(0b001);
    /// Commands emulating fixed math-mode commands from `mathtools`.
    pub const MATHTOOLS: Self = Self(0b010);
    /// Reserved opt-in profile for bounded TeX declarations and macros.
    pub const TEX_DECLARATIONS: Self = Self(0b100);
    /// Default profile enabled by normal TeX parsing.
    pub const DEFAULT: Self = Self(Self::AMSMATH.0 | Self::MATHTOOLS.0);
    /// Strict profile with only base TeX subset commands.
    pub const STRICT: Self = Self(0);
    /// All declared extension identifiers.
    pub const ALL: Self = Self(Self::AMSMATH.0 | Self::MATHTOOLS.0 | Self::TEX_DECLARATIONS.0);

    /// Returns `true` when all flags from `extension` are enabled.
    pub const fn contains(self, extension: Self) -> bool {
        self.0 & extension.0 == extension.0
    }

    /// Returns the union of two extension sets.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` when no extension is enabled.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl Default for TexExtensions {
    fn default() -> Self {
        Self::DEFAULT
    }
}

const SUPPORTED: &[&str] = &[
    "math atoms and operators",
    "fractions and binom",
    "\\cfrac[l|c|r]{num}{den}",
    "\\genfrac{left}{right}{thickness}{style}{num}{den}",
    "scripts and limits",
    "radicals and roots",
    "stretchy delimiters and accents",
    "\\middle inside \\left...\\right",
    "\\lang and \\rang angle delimiters",
    "\\fbox{body} and \\colorbox{color}{body}",
    "\\bcancel{body} and \\xcancel{body}",
    "\\boldsymbol{body} bold italic math style",
    "matrices, arrays, cases and aligned environments",
    "text runs and common font styles",
    "colors, spacing and common TeX commands",
    "amsmath default extensions: stretchy arrows",
    "mathtools default extensions: relation symbols and lap commands",
    "tex-declarations opt-in extension identifier",
    r"preamble macros: \newcommand, \renewcommand, \providecommand, \def and \DeclareMathOperator",
];

const UNSUPPORTED: &[&str] = &[
    "arbitrary TeX programming and catcodes",
    "full LaTeX packages",
    "tex-declarations commands until opt-in support is implemented",
    "file input and code execution",
    "full TeX programming primitives",
    "arbitrary Unicode input outside text runs",
];

const LOSS_CODES: &[&str] = &["unsupported", "parse"];

/// TeX subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct TexFrontend;

impl TexFrontend {
    /// Parses TeX source text with the default extension profile.
    pub fn parse_text(
        tex: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        Self::parse_text_with_extensions(tex, options, limits, TexExtensions::DEFAULT)
    }

    /// Parses TeX source text with an explicit extension profile.
    pub fn parse_text_with_extensions(
        tex: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        extensions: TexExtensions,
    ) -> Result<ParsedInput, InputError> {
        Self::parse_text_with_extensions_and_preamble(
            tex,
            options,
            limits,
            extensions,
            &Preamble::empty(),
        )
    }

    /// Parses TeX source text with an explicit extension profile and preamble.
    pub fn parse_text_with_extensions_and_preamble(
        tex: &str,
        options: &ParseOptions,
        limits: &InputLimits,
        extensions: TexExtensions,
        preamble: &Preamble,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(tex.len())?;
        let expanded = preamble.expand(tex, limits)?;
        let expr = parser::parse_tex_with_display_and_registry(
            &expanded.text,
            limits,
            options.display,
            extensions,
            builtin_registry(),
            Some(&expanded),
        )
        .map_err(|error| expanded.map_error(error))
        .map_err(|error| error.with_format(InputFormat::Tex))?;
        let mut next_id: NodeId = 0;
        let root = convert::expr_to_node(&expr, &mut next_id);
        let mut document = MathIrDocument::new(root)
            .with_format(TEX_INPUT_FORMAT)
            .with_display(options.display);
        if let Some(span) = SourceSpan::new(0, tex.len()) {
            document.expression.span = Some(span);
        }
        crate::contract::populate_source_map(&mut document, InputFormat::Tex);
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::Tex))?;
        document.validate().map_err(|error| {
            InputError::new("ir_invalid", error.message()).with_format(InputFormat::Tex)
        })?;
        Ok(ParsedInput::from_document(
            InputFormat::Tex,
            document,
            Vec::<Loss>::new(),
        ))
    }
}

pub(crate) fn parse_partial_text_with_preamble(
    input: &[u8],
    options: &ParseOptions,
    limits: &InputLimits,
    preamble: &Preamble,
) -> Result<(ParsedInput, Vec<IncompletePart>), InputError> {
    let tex = std::str::from_utf8(input).map_err(|error| {
        InputError::new(
            "invalid_utf8",
            format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
        )
        .with_span(SourceSpan {
            start: error.valid_up_to(),
            end: error.valid_up_to(),
        })
        .with_format(InputFormat::Tex)
    })?;
    limits.check_input_bytes(tex.len())?;
    let expanded = preamble.expand(tex, limits)?;
    let (expr, mut incomplete) = parser::parse_tex_partial_with_display_and_registry(
        &expanded.text,
        limits,
        options.display,
        TexExtensions::DEFAULT,
        builtin_registry(),
        Some(&expanded),
    )
    .map_err(|error| expanded.map_error(error))
    .map_err(|error| error.with_format(InputFormat::Tex))?;
    for part in &mut incomplete {
        if let Some(span) = part.span {
            part.span = Some(expanded.map_span(span));
        }
    }
    let mut next_id: NodeId = 0;
    let root = convert::expr_to_node(&expr, &mut next_id);
    let mut document = MathIrDocument::new(root)
        .with_format(TEX_INPUT_FORMAT)
        .with_display(options.display);
    if let Some(span) = SourceSpan::new(0, tex.len()) {
        document.expression.span = Some(span);
    }
    crate::contract::populate_source_map(&mut document, InputFormat::Tex);
    validate_ir_limits(&document, limits).map_err(|error| error.with_format(InputFormat::Tex))?;
    document.validate().map_err(|error| {
        InputError::new("ir_invalid", error.message()).with_format(InputFormat::Tex)
    })?;
    Ok((
        ParsedInput::from_document(InputFormat::Tex, document, Vec::<Loss>::new()),
        incomplete,
    ))
}

impl Frontend for TexFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::Tex
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::Tex,
            profile: "default, strict, all",
            versions: &[TEX_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unsupported commands and environments are errors",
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
            .with_span(SourceSpan {
                start: error.valid_up_to(),
                end: error.valid_up_to(),
            })
            .with_format(InputFormat::Tex)
        })?;
        Self::parse_text(text, options, limits)
    }

    fn parse_with_preamble(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
        preamble: &Preamble,
    ) -> Result<ParsedInput, InputError> {
        let text = std::str::from_utf8(input).map_err(|error| {
            InputError::new(
                "invalid_utf8",
                format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
            )
            .with_span(SourceSpan {
                start: error.valid_up_to(),
                end: error.valid_up_to(),
            })
            .with_format(InputFormat::Tex)
        })?;
        Self::parse_text_with_extensions_and_preamble(
            text,
            options,
            limits,
            TexExtensions::DEFAULT,
            preamble,
        )
    }
}
