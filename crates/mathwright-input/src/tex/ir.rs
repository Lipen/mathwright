//! Internal TeX parser AST mapping into canonical Math IR.

#![allow(dead_code)]

use mathwright_ir::{BreakHint, IrColor as Color, SourceSpan, StrikeKind, TextStyle};

/// TeX-frontend alphabet style, internal to the TeX parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MathStyle {
    /// Unstyled lookup.
    Base,
    /// Upright roman.
    Roman,
    /// Bold.
    Bold,
    /// Bold italic.
    BoldItalic,
    /// Italic.
    Italic,
    /// Blackboard bold.
    Blackboard,
    /// Calligraphic.
    Calligraphic,
    /// Fraktur.
    Fraktur,
    /// Script.
    Script,
    /// Sans serif.
    SansSerif,
    /// Typewriter.
    Typewriter,
}

/// TeX atom spacing class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AtomClass {
    /// Ordinary atom.
    Ord,
    /// Large operator or function name.
    Op,
    /// Binary operator.
    Bin,
    /// Relation.
    Rel,
    /// Opening delimiter.
    Open,
    /// Closing delimiter.
    Close,
    /// Punctuation.
    Punct,
    /// Inner atom.
    Inner,
}

/// Kind of fraction.
#[derive(Clone, Debug, PartialEq)]
pub enum FracKind {
    /// `\frac`: rule thickness from `MATH`, style from context.
    Normal,
    /// `\dfrac`: forced display style.
    Display,
    /// `\tfrac`: forced text style.
    Text,
    /// `\over`: infix fraction with a rule.
    Above,
    /// `\atop`: infix fraction without a rule.
    Atop,
    /// `\choose`: infix fraction without a rule, wrapped in parentheses.
    Choose,
    /// `\binom`: combination without a rule, wrapped in parentheses.
    Binom,
    /// `\dbinom`: display-style combination.
    DisplayBinom,
    /// `\tbinom`: text-style combination.
    TextBinom,
    /// Generic fraction with an explicit rule thickness and delimiters.
    Genfrac {
        /// Whether a fraction rule is drawn.
        bar: bool,
        /// Rule thickness in `em`, `None` uses the `MATH` constant.
        rule_thickness: Option<f64>,
        /// Left delimiter.
        left: Option<char>,
        /// Right delimiter.
        right: Option<char>,
        /// Forced display or text style for the fraction.
        forced_display: Option<bool>,
    },
}

/// Script placement override from `\limits` and `\nolimits`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LimitsMode {
    /// Decide from the base operator and the current display style.
    #[default]
    Auto,
    /// Always place scripts above and below the base.
    Forced,
    /// Always place scripts as superscript and subscript.
    Suppressed,
}

/// Delimiter size selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DelimSize {
    /// Stretch to the body height or width.
    Auto,
    /// Fixed scale relative to the base size.
    Fixed(f64),
}

/// Delimiter specification.
#[derive(Clone, Debug, PartialEq)]
pub struct DelimSpec {
    /// Delimiter glyph, `None` for `\left.` and `\right.`.
    pub glyph: Option<char>,
    /// Size selection.
    pub size: DelimSize,
}

impl DelimSpec {
    /// Creates an automatic delimiter.
    pub fn auto(glyph: Option<char>) -> Self {
        Self {
            glyph,
            size: DelimSize::Auto,
        }
    }

    /// Creates a fixed-scale delimiter.
    pub fn fixed(glyph: char, scale: f64) -> Self {
        Self {
            glyph: Some(glyph),
            size: DelimSize::Fixed(scale),
        }
    }
}

/// Accent and over/under decoration kinds.
#[derive(Clone, Debug, PartialEq)]
pub enum AccentKind {
    /// Accent glyph placed above the base.
    Above(char),
    /// Accent glyph placed below the base.
    Below(char),
    /// Accent glyph stretched horizontally to the base width.
    StretchAbove(char),
    /// Accent glyph stretched horizontally below the base.
    StretchBelow(char),
    /// Full-width rule above the base.
    Overline,
    /// Full-width rule below the base.
    Underline,
    /// Short rule above the base (`\bar`).
    Bar,
    /// Vector arrow above the base.
    Vec,
    /// One, two or three dots above the base.
    Dot {
        /// Number of dots in `1..=3`.
        count: u8,
    },
}

/// Column alignment in environments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// Left aligned.
    Left,
    /// Centered.
    Center,
    /// Right aligned.
    Right,
}

/// Environment kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvKind {
    /// Matrix with optional surrounding delimiters.
    Matrix {
        /// Left delimiter.
        left: Option<char>,
        /// Right delimiter.
        right: Option<char>,
    },
    /// `array` with an explicit column specification.
    Array,
    /// `cases` or `dcases`.
    Cases {
        /// Whether the environment forces display style.
        display: bool,
    },
    /// `aligned`, `align`, `align*`, `split`.
    Aligned,
    /// `alignedat` with a column pair count.
    AlignedAt {
        /// Number of column pairs.
        columns: usize,
    },
    /// `gathered`, `gather`, `gather*`.
    Gathered,
    /// `substack`.
    Substack,
}

/// Phantom visibility mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhantomMode {
    /// Invisible with both width and height.
    Full,
    /// Invisible with width only.
    Horizontal,
    /// Invisible with height only.
    Vertical,
}

/// Smash mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmashMode {
    /// Smash both ascent and descent.
    Both,
    /// Smash ascent only.
    Top,
    /// Smash descent only.
    Bottom,
}

/// Middle delimiter with the body segment that follows it.
#[derive(Clone, Debug, PartialEq)]
pub struct DelimMiddle {
    /// Delimiter specification.
    pub delim: DelimSpec,
    /// Body segment after the delimiter.
    pub body: Box<Expr>,
}

/// Math expression tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// Single glyph atom.
    Symbol {
        /// Character to render.
        ch: char,
        /// Spacing class.
        class: AtomClass,
        /// Font style.
        style: MathStyle,
    },
    /// Horizontal sequence of atoms.
    Row {
        /// Atoms in order.
        atoms: Vec<Expr>,
    },
    /// Fraction with the given kind.
    Frac {
        /// Numerator.
        num: Box<Expr>,
        /// Denominator.
        den: Box<Expr>,
        /// Fraction kind.
        kind: FracKind,
        /// Explicit numerator and denominator alignment.
        align: Option<Align>,
    },
    /// Radical with an optional degree.
    Radical {
        /// Optional degree (`\sqrt[n]`).
        degree: Option<Box<Expr>>,
        /// Radicand.
        body: Box<Expr>,
    },
    /// Base with optional superscript and subscript.
    Scripts {
        /// Base expression.
        base: Box<Expr>,
        /// Superscript.
        sup: Option<Box<Expr>>,
        /// Subscript.
        sub: Option<Box<Expr>>,
        /// Explicit limits override.
        limits: LimitsMode,
    },
    /// Single-glyph large operator (`\sum`, `\int`, ...).
    BigOp {
        /// Operator glyph.
        op: char,
        /// Whether limits are placed above and below in display style by default.
        default_limits: bool,
    },
    /// Named upright operator (`\sin`, `\lim`, `\operatorname`, `\bmod`).
    OpName {
        /// Operator text.
        name: String,
        /// Whether limits are placed above and below in display style by default.
        default_limits: bool,
        /// Spacing class.
        class: AtomClass,
    },
    /// Stretchable delimiter pair around a body.
    Delim {
        /// Left delimiter.
        left: DelimSpec,
        /// Body before the first middle delimiter.
        body: Box<Expr>,
        /// Right delimiter.
        right: DelimSpec,
        /// Middle delimiters with the following body segments.
        middle: Vec<DelimMiddle>,
    },
    /// Standalone delimiter with a fixed size (`\big`, `\Big`, ...).
    FixedDelim {
        /// Delimiter glyph.
        glyph: char,
        /// Scale relative to base size.
        scale: f64,
        /// Spacing class.
        class: AtomClass,
    },
    /// Accent, overline or underline over a base.
    Accent {
        /// Base expression.
        base: Box<Expr>,
        /// Accent kind.
        kind: AccentKind,
    },
    /// Overbrace or underbrace with a semantic annotation slot.
    Brace {
        /// Braced body.
        body: Box<Expr>,
        /// Annotation, normally supplied through scripts.
        annotation: Option<Box<Expr>>,
        /// Whether the brace is above the body.
        over: bool,
    },
    /// Text run shaped through HarfRust.
    Text {
        /// Text content.
        value: String,
        /// Requested text style.
        style: TextStyle,
    },
    /// Font style applied to a subexpression.
    FontStyle {
        /// Body expression.
        body: Box<Expr>,
        /// Requested math style.
        style: MathStyle,
    },
    /// Explicit style switch affecting the rest of its group.
    SizeMode {
        /// Body expression.
        body: Box<Expr>,
        /// Whether display style is active.
        display: bool,
        /// Script level (`0`, `1` or `2`).
        script_level: u8,
    },
    /// Explicit horizontal space in `em`.
    Space {
        /// Width in `em`.
        em: f64,
    },
    /// Matrix-like environment.
    Environment {
        /// Environment kind.
        kind: EnvKind,
        /// Column alignments.
        cols: Vec<Align>,
        /// Rows of cells.
        rows: Vec<Vec<Expr>>,
    },
    /// Annotation above a base (`\overset`, `\stackrel`).
    Overset {
        /// Annotation expression.
        over: Box<Expr>,
        /// Base expression.
        body: Box<Expr>,
        /// Spacing class.
        class: AtomClass,
    },
    /// Annotation below a base (`\underset`).
    Underset {
        /// Annotation expression.
        under: Box<Expr>,
        /// Base expression.
        body: Box<Expr>,
        /// Spacing class.
        class: AtomClass,
    },
    /// Frame around an expression.
    Boxed {
        /// Framed expression.
        body: Box<Expr>,
    },
    /// Background fill behind an expression.
    ColorBox {
        /// Background color.
        color: Color,
        /// Boxed expression.
        body: Box<Expr>,
    },
    /// Diagonal strike through an expression.
    Cancel {
        /// Struck expression.
        body: Box<Expr>,
        /// Stroke pattern.
        kind: StrikeKind,
    },
    /// Invisible box preserving dimensions.
    Phantom {
        /// Hidden expression.
        body: Box<Expr>,
        /// Visibility mode.
        mode: PhantomMode,
    },
    /// Zeroed ascent or descent.
    Smash {
        /// Body expression.
        body: Box<Expr>,
        /// Smash mode.
        mode: SmashMode,
    },
    /// Zero-width math lap (`\mathclap`, `\mathllap`, `\mathrlap`).
    Lap {
        /// Body expression.
        body: Box<Expr>,
        /// Alignment around the current horizontal position.
        align: Align,
    },
    /// Stretchy arrow with labels above and optionally below.
    StretchyArrow {
        /// Arrow glyph.
        symbol: char,
        /// Label above the arrow.
        above: Box<Expr>,
        /// Optional label below the arrow.
        below: Option<Box<Expr>>,
    },
    /// Explicit color applied to a subexpression.
    Color {
        /// Color.
        color: Color,
        /// Body expression.
        body: Box<Expr>,
    },
    /// Explicit spacing class override (`\mathbin` and friends).
    Class {
        /// Forced class.
        class: AtomClass,
        /// Body expression.
        body: Box<Expr>,
    },
    /// Explicit line-break hint attached to the next atom.
    BreakBefore {
        /// Break control.
        hint: BreakHint,
        /// Decorated expression.
        body: Box<Expr>,
    },
    /// Source span wrapper around a newly parsed construct.
    Spanned {
        /// Original byte span in the input.
        span: SourceSpan,
        /// Wrapped expression.
        body: Box<Expr>,
    },
}

impl Expr {
    /// Returns the spacing class of this expression.
    pub fn class(&self) -> AtomClass {
        match self {
            Expr::Symbol { class, .. } => *class,
            Expr::Row { .. } => AtomClass::Ord,
            Expr::Frac { .. } => AtomClass::Inner,
            Expr::Radical { .. } => AtomClass::Ord,
            Expr::Scripts { base, .. } => base.class(),
            Expr::BigOp { .. } => AtomClass::Op,
            Expr::OpName { class, .. } => *class,
            Expr::Delim { .. } => AtomClass::Inner,
            Expr::FixedDelim { class, .. } => *class,
            Expr::Accent { .. } => AtomClass::Ord,
            Expr::Brace { .. } => AtomClass::Ord,
            Expr::Text { .. } => AtomClass::Ord,
            Expr::FontStyle { body, .. } => body.class(),
            Expr::SizeMode { body, .. } => body.class(),
            Expr::Space { .. } => AtomClass::Ord,
            Expr::Environment { .. } => AtomClass::Ord,
            Expr::Overset { class, .. } => *class,
            Expr::Underset { class, .. } => *class,
            Expr::Boxed { .. } => AtomClass::Ord,
            Expr::ColorBox { .. } => AtomClass::Ord,
            Expr::Cancel { .. } => AtomClass::Ord,
            Expr::Phantom { .. } => AtomClass::Ord,
            Expr::Smash { .. } => AtomClass::Ord,
            Expr::Lap { .. } => AtomClass::Ord,
            Expr::StretchyArrow { .. } => AtomClass::Rel,
            Expr::Color { body, .. } => body.class(),
            Expr::Class { class, .. } => *class,
            Expr::BreakBefore { body, .. } => body.class(),
            Expr::Spanned { body, .. } => body.class(),
        }
    }

    /// Returns `true` when scripts default to limits placement in display style.
    pub fn default_limits(&self) -> bool {
        match self {
            Expr::BigOp { default_limits, .. } => *default_limits,
            Expr::OpName {
                default_limits,
                class: AtomClass::Op,
                ..
            } => *default_limits,
            Expr::Brace { .. } => true,
            Expr::FontStyle { body, .. } => body.default_limits(),
            Expr::SizeMode { body, .. } => body.default_limits(),
            Expr::Class { body, .. } => body.default_limits(),
            Expr::BreakBefore { body, .. } => body.default_limits(),
            Expr::Spanned { body, .. } => body.default_limits(),
            _ => false,
        }
    }

    /// Returns `true` when the expression is an explicit space atom.
    pub fn is_space(&self) -> bool {
        match self {
            Expr::Space { .. } => true,
            Expr::BreakBefore { body, .. } => body.is_space(),
            Expr::Spanned { body, .. } => body.is_space(),
            _ => false,
        }
    }
}
