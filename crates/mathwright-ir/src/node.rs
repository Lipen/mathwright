//! Canonical semantic nodes for Math IR.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Stable identifier of a node inside one Math IR document.
pub type NodeId = u32;

/// Named extension attributes attached to a node or document.
pub type Extensions = BTreeMap<String, serde_json::Value>;

/// Range of bytes in the original input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSpan {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

impl SourceSpan {
    /// Creates a span, rejecting reversed ranges.
    pub fn new(start: usize, end: usize) -> Option<Self> {
        (start <= end).then_some(Self { start, end })
    }
}

/// Neutral spacing and semantic role of a mathematical token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathRole {
    /// Ordinary atom.
    Ordinary,
    /// Operator or function name.
    Operator,
    /// Binary operator.
    Binary,
    /// Relation.
    Relation,
    /// Opening delimiter.
    Opening,
    /// Closing delimiter.
    Closing,
    /// Punctuation.
    Punctuation,
    /// Fence or stretchable delimiter.
    Fence,
    /// Inner expression.
    Inner,
}

/// Neutral mathematical alphabet variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathVariant {
    /// Normal upright or default math style.
    Normal,
    /// Italic math style.
    Italic,
    /// Bold.
    Bold,
    /// Bold italic.
    BoldItalic,
    /// Calligraphic (chancery) script.
    Calligraphic,
    /// Script (roundhand) style.
    Script,
    /// Bold script.
    BoldScript,
    /// Fraktur.
    Fraktur,
    /// Bold fraktur.
    BoldFraktur,
    /// Double struck.
    DoubleStruck,
    /// Sans serif.
    SansSerif,
    /// Bold sans serif.
    SansSerifBold,
    /// Monospace.
    Monospace,
}

/// Neutral style of a text run inside a formula.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TextStyle {
    /// Bold text requested.
    pub bold: bool,
    /// Italic text requested.
    pub italic: bool,
    /// Monospace text requested.
    pub mono: bool,
}

impl TextStyle {
    /// Unstyled text.
    pub const NORMAL: Self = Self {
        bold: false,
        italic: false,
        mono: false,
    };
}

/// Explicit line-break control attached to a Math IR node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakHint {
    /// A break before the decorated node is forbidden.
    Forbidden,
    /// A break before the decorated node is allowed as an ordinary break.
    Allowed,
}

/// Explicitness of limits placement on scripts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitsPlacement {
    /// Decide from the base and display style.
    #[default]
    Auto,
    /// Always place limits above and below.
    Forced,
    /// Always place limits as superscript and subscript.
    Suppressed,
}

/// Delimiter size selection.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DelimiterSize {
    /// Stretch to fit the body.
    Auto,
    /// Fixed scale relative to the base size.
    Fixed(f64),
    /// Relative scale against the natural body-aware delimiter height.
    Relative(f64),
}

/// Delimiter glyph in a fenced expression.
///
/// Geometry and size selection live in [`Presentation::delimiter_size`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelimiterSpec {
    /// Delimiter glyph, or `None` for an invisible delimiter.
    pub glyph: Option<char>,
}

impl DelimiterSpec {
    /// Creates a delimiter with the given glyph.
    pub fn new(glyph: Option<char>) -> Self {
        Self { glyph }
    }
}

/// Accent, overline, underline or brace decoration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentSpec {
    /// Accent glyph above the base.
    Above(char),
    /// Accent glyph below the base.
    Below(char),
    /// Stretched accent glyph above the base.
    StretchAbove(char),
    /// Stretched accent glyph below the base.
    StretchBelow(char),
    /// Full-width rule above the base.
    Overline,
    /// Full-width rule below the base.
    Underline,
    /// Short rule above the base.
    Bar,
    /// Vector arrow above the base.
    ArrowAbove,
    /// One, two or three dots above the base.
    Dots {
        /// Number of dots in `1..=3`.
        count: u8,
    },
}

/// Column alignment in grid-like structures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alignment {
    /// Left aligned.
    Left,
    /// Centered.
    Center,
    /// Right aligned.
    Right,
}

/// Grid or environment kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GridKind {
    /// Matrix with optional surrounding delimiters.
    Matrix {
        /// Left delimiter.
        left: Option<char>,
        /// Right delimiter.
        right: Option<char>,
    },
    /// Array with explicit column specification.
    Array,
    /// Cases with optional display style.
    Cases {
        /// Whether display style is forced.
        display: bool,
    },
    /// Aligned or split expression.
    Aligned,
    /// Aligned with a fixed number of column pairs.
    AlignedAt {
        /// Number of column pairs.
        columns: usize,
    },
    /// Gathered expression.
    Gathered,
    /// Substacks.
    Substack,
}

/// Delimiter and following body inside a fenced expression after `\middle`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FencedMiddle {
    /// Middle delimiter.
    pub delimiter: DelimiterSpec,
    /// Body following the delimiter up to the next delimiter or right fence.
    pub body: Box<IrNode>,
}

/// Stroke pattern for a diagonal strike.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrikeKind {
    /// Single diagonal from the top left to the bottom right.
    #[default]
    Single,
    /// Single diagonal from the bottom left to the top right.
    Reverse,
    /// Both crossing diagonals.
    Cross,
}

fn default_true() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

fn is_default_strike_kind(kind: &StrikeKind) -> bool {
    *kind == StrikeKind::Single
}

/// Phantom visibility mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhantomMode {
    /// Hide width and height.
    Full,
    /// Hide width only.
    Horizontal,
    /// Hide height only.
    Vertical,
}

/// Smash mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmashMode {
    /// Smash ascent and descent.
    Both,
    /// Smash ascent only.
    Top,
    /// Smash descent only.
    Bottom,
}

/// Color in the IR, independent of rendering backends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IrColor {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

impl IrColor {
    /// Opaque black.
    pub const BLACK: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };

    /// Builds a color from RGBA channels.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Builds an opaque color from RGB channels.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Parses `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA` (the leading `#` is optional).
    pub fn parse_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        let nibble = |ch: u8| -> Option<u8> {
            match ch {
                b'0'..=b'9' => Some(ch - b'0'),
                b'a'..=b'f' => Some(ch - b'a' + 10),
                b'A'..=b'F' => Some(ch - b'A' + 10),
                _ => None,
            }
        };
        let bytes = hex.as_bytes();
        let expand = |bytes: &[u8]| -> Option<[u8; 4]> {
            match bytes {
                [a, b, c] => Some([nibble(*a)? * 17, nibble(*b)? * 17, nibble(*c)? * 17, 255]),
                [a, b, c, d] => Some([
                    nibble(*a)? * 17,
                    nibble(*b)? * 17,
                    nibble(*c)? * 17,
                    nibble(*d)? * 17,
                ]),
                [a, b, c, d, e, f] => Some([
                    nibble(*a)? * 16 + nibble(*b)?,
                    nibble(*c)? * 16 + nibble(*d)?,
                    nibble(*e)? * 16 + nibble(*f)?,
                    255,
                ]),
                [a, b, c, d, e, f, g, h] => Some([
                    nibble(*a)? * 16 + nibble(*b)?,
                    nibble(*c)? * 16 + nibble(*d)?,
                    nibble(*e)? * 16 + nibble(*f)?,
                    nibble(*g)? * 16 + nibble(*h)?,
                ]),
                _ => None,
            }
        };
        let [r, g, b, a] = expand(bytes)?;
        Some(Self { r, g, b, a })
    }
}

/// Non-structural presentation hints attached to any node.
///
/// Fields are optional and only meaningful for the node kinds documented on each
/// field. Consumers ignore hints that do not apply to the node they decorate.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Presentation {
    /// Display style hint. For `Fraction` it is the explicit display/text style
    /// override; for other nodes it is advisory style context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<bool>,
    /// Script level hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_level: Option<u8>,
    /// Explicit color hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<IrColor>,
    /// Explicit size multiplier hint. For `Delimiter` it is the fixed scale
    /// relative to the base size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// Stretchability hint for delimiters and accents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stretch: Option<bool>,
    /// Limits placement hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<LimitsPlacement>,
    /// Fraction rule visibility hint. `None` means the default rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar: Option<bool>,
    /// Alignment hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Alignment>,
    /// Alphabet variant hint for subtree styling. Per-atom alphabet variants
    /// remain semantic fields on `Identifier`, `Number` and `Operator`;
    /// `Style`/`SizeMode`/`Color` nodes stay the explicit style primitives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<MathVariant>,
    /// Cramped style hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cramped: Option<bool>,
    /// Explicit fraction rule thickness in `em`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f64>,
    /// Delimiter size selection for `Fenced` (applies to left, right and middle
    /// delimiters). `None` means automatic stretching.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delimiter_size: Option<DelimiterSize>,
    /// Whether a standalone `Delimiter` stretches horizontally.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizontal: Option<bool>,
    /// Accent glyph scale relative to the default accent size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_scale: Option<f64>,
    /// Text run shaping style for `Text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_style: Option<TextStyle>,
    /// Grid row gap in `em`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_gap: Option<f64>,
    /// Grid column gap in `em`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_gap: Option<f64>,
    /// Whether a `Cases` grid draws its brace on the right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverse: Option<bool>,
    /// Relative diagonal length percentage for `Strike`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_percent: Option<f64>,
    /// Extra diagonal length in `em` for `Strike`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_em: Option<f64>,
    /// Whether a `Strike` diagonal is inverted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inverted: Option<bool>,
    /// Whether a `Strike` draws crossing diagonals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross: Option<bool>,
    /// Explicit `Strike` angle in degrees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<f64>,
    /// Explicit `Strike` stroke width in `em`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    /// Explicit break control before this node, overriding automatic break priorities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_before: Option<BreakHint>,
    /// Explicit `Strike` stroke color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<IrColor>,
}

/// Semantics of one Math IR node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum NodeKind {
    /// Horizontal sequence of nodes.
    Row {
        /// Children in order.
        children: Vec<IrNode>,
    },
    /// Variable, function or symbolic identifier.
    Identifier {
        /// Identifier text.
        text: String,
        /// Alphabet variant.
        variant: MathVariant,
        /// Spacing role.
        role: MathRole,
    },
    /// Numeric literal.
    Number {
        /// Number text.
        text: String,
        /// Alphabet variant.
        variant: MathVariant,
        /// Spacing role.
        role: MathRole,
    },
    /// Operator, punctuation or other mathematical token.
    Operator {
        /// Token text.
        symbol: String,
        /// Alphabet variant.
        variant: MathVariant,
        /// Spacing role.
        role: MathRole,
    },
    /// Fraction or stacked expression.
    ///
    /// Rule visibility, rule thickness, alignment and display style live in
    /// [`Presentation`]. Binomial-style delimiters are expressed by composing
    /// this node inside a [`NodeKind::Fenced`] node.
    Fraction {
        /// Numerator.
        numerator: Box<IrNode>,
        /// Denominator.
        denominator: Box<IrNode>,
    },
    /// Radical with optional degree.
    Radical {
        /// Radicand.
        radicand: Box<IrNode>,
        /// Optional degree.
        degree: Option<Box<IrNode>>,
    },
    /// Base with superscript and/or subscript.
    Scripts {
        /// Base node.
        base: Box<IrNode>,
        /// Superscript.
        superscript: Option<Box<IrNode>>,
        /// Subscript.
        subscript: Option<Box<IrNode>>,
        /// Limits placement override.
        limits: LimitsPlacement,
    },
    /// Large operator such as a sum or integral.
    LargeOperator {
        /// Operator glyph.
        symbol: char,
        /// Whether limits are placed above and below in display style by default.
        limits_default: bool,
    },
    /// Named upright operator.
    OperatorName {
        /// Operator name.
        name: String,
        /// Whether limits are placed above and below in display style by default.
        limits_default: bool,
        /// Spacing role.
        role: MathRole,
    },
    /// Stretchable delimiter pair around a body.
    Fenced {
        /// Left delimiter.
        left: DelimiterSpec,
        /// Body before the first middle delimiter.
        body: Box<IrNode>,
        /// Right delimiter.
        right: DelimiterSpec,
        /// Middle delimiters with the body segments following them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        middle: Vec<FencedMiddle>,
    },
    /// Standalone delimiter with fixed geometry.
    ///
    /// Scale and orientation live in [`Presentation::size`] and
    /// [`Presentation::horizontal`].
    Delimiter {
        /// Delimiter glyph.
        glyph: char,
        /// Spacing role.
        role: MathRole,
    },
    /// Accent, overline or underline over a base.
    Accent {
        /// Base expression.
        base: Box<IrNode>,
        /// Accent kind.
        accent: AccentSpec,
    },
    /// Overbrace or underbrace with optional annotation.
    Brace {
        /// Braced body.
        body: Box<IrNode>,
        /// Optional annotation.
        annotation: Option<Box<IrNode>>,
        /// Whether the brace is above the body.
        over: bool,
    },
    /// Text run shaped inside a formula.
    ///
    /// Shaping style lives in [`Presentation::text_style`].
    Text {
        /// Text content.
        text: String,
    },
    /// Explicit alphabet style applied to a subtree.
    Style {
        /// Body.
        body: Box<IrNode>,
        /// Alphabet variant.
        variant: MathVariant,
    },
    /// Explicit display and script level switch.
    SizeMode {
        /// Body.
        body: Box<IrNode>,
        /// Whether display style is active.
        display: bool,
        /// Script level (`0`, `1` or `2`).
        script_level: u8,
        /// Whether cramped style is active.
        #[serde(default)]
        cramped: bool,
    },
    /// Explicit horizontal space in `em`.
    Space {
        /// Width in `em`.
        em: f64,
    },
    /// Matrix-like grid.
    ///
    /// Spacing gaps and the cases direction hint live in [`Presentation`].
    Grid {
        /// Grid kind.
        kind: GridKind,
        /// Column alignments.
        columns: Vec<Alignment>,
        /// Rows of cells.
        rows: Vec<Vec<IrNode>>,
        /// Augmentation line boundary in columns, shared by matrix and array
        /// environments.
        #[serde(default)]
        augment: Option<u32>,
    },
    /// Annotation above a base.
    Over {
        /// Annotation.
        annotation: Box<IrNode>,
        /// Base.
        base: Box<IrNode>,
        /// Spacing role.
        role: MathRole,
    },
    /// Annotation below a base.
    Under {
        /// Annotation.
        annotation: Box<IrNode>,
        /// Base.
        base: Box<IrNode>,
        /// Spacing role.
        role: MathRole,
    },
    /// Frame or background box around an expression.
    Frame {
        /// Framed expression.
        body: Box<IrNode>,
        /// Optional background fill drawn behind the body.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        background: Option<IrColor>,
        /// Optional inner padding in base `em`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        padding: Option<f64>,
        /// Whether a border stroke is drawn.
        #[serde(default = "default_true", skip_serializing_if = "is_true")]
        border: bool,
    },
    /// Diagonal strike through an expression.
    ///
    /// Geometry and styling options live in [`Presentation`].
    Strike {
        /// Struck expression.
        body: Box<IrNode>,
        /// Semantic stroke pattern.
        #[serde(default, skip_serializing_if = "is_default_strike_kind")]
        kind: StrikeKind,
    },
    /// Invisible box preserving dimensions.
    Phantom {
        /// Hidden expression.
        body: Box<IrNode>,
        /// Visibility mode.
        mode: PhantomMode,
    },
    /// Zeroed ascent or descent.
    Smash {
        /// Body expression.
        body: Box<IrNode>,
        /// Smash mode.
        mode: SmashMode,
    },
    /// Zero-width math lap with alignment around the current horizontal position.
    Lap {
        /// Body expression.
        body: Box<IrNode>,
        /// Horizontal alignment around the insertion point.
        align: Alignment,
    },
    /// Stretchy arrow with labels above and optionally below.
    StretchyArrow {
        /// Arrow glyph.
        symbol: char,
        /// Label above the arrow.
        above: Box<IrNode>,
        /// Optional label below the arrow.
        below: Option<Box<IrNode>>,
    },
    /// Explicit color applied to a subtree.
    Color {
        /// Color.
        color: IrColor,
        /// Body.
        body: Box<IrNode>,
    },
    /// Base with optional corner or limit attachments.
    Attach {
        /// Base expression.
        base: Box<IrNode>,
        /// Top centered attachment.
        #[serde(default)]
        top: Option<Box<IrNode>>,
        /// Bottom centered attachment.
        #[serde(default)]
        bottom: Option<Box<IrNode>>,
        /// Top-left corner attachment.
        #[serde(default)]
        top_left: Option<Box<IrNode>>,
        /// Bottom-left corner attachment.
        #[serde(default)]
        bottom_left: Option<Box<IrNode>>,
        /// Top-right corner attachment.
        #[serde(default)]
        top_right: Option<Box<IrNode>>,
        /// Bottom-right corner attachment.
        #[serde(default)]
        bottom_right: Option<Box<IrNode>>,
    },
    /// Middle delimiter that stretches to its surrounding group height.
    Middle {
        /// Delimiter glyph.
        glyph: char,
    },
    /// Explicit spacing role override.
    RoleOverride {
        /// Forced spacing role.
        role: MathRole,
        /// Body.
        body: Box<IrNode>,
    },
    /// Semantic grouping without geometry.
    Group {
        /// Group body.
        body: Box<IrNode>,
    },
}

/// One node with metadata and presentation hints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IrNode {
    /// Stable node identifier within the document.
    pub id: NodeId,
    /// Semantic node kind.
    pub kind: NodeKind,
    /// Presentation hints.
    #[serde(default)]
    pub presentation: Presentation,
    /// Original source span, when available.
    #[serde(default)]
    pub span: Option<SourceSpan>,
    /// Extension attributes.
    #[serde(default)]
    pub extensions: Extensions,
}

impl IrNode {
    /// Creates a node with no presentation hints, span or extensions.
    pub fn new(id: NodeId, kind: NodeKind) -> Self {
        Self {
            id,
            kind,
            presentation: Presentation::default(),
            span: None,
            extensions: Extensions::new(),
        }
    }

    /// Returns the semantic spacing role of this node.
    pub fn role(&self) -> MathRole {
        match &self.kind {
            NodeKind::Identifier { role, .. }
            | NodeKind::Number { role, .. }
            | NodeKind::Operator { role, .. }
            | NodeKind::OperatorName { role, .. }
            | NodeKind::Over { role, .. }
            | NodeKind::Under { role, .. }
            | NodeKind::RoleOverride { role, .. } => *role,
            NodeKind::LargeOperator { .. } => MathRole::Operator,
            NodeKind::StretchyArrow { .. } => MathRole::Relation,
            NodeKind::Fraction { .. } | NodeKind::Fenced { .. } => MathRole::Inner,
            NodeKind::Delimiter { role, .. } => *role,
            NodeKind::Scripts { base, .. } => base.role(),
            NodeKind::Style { body, .. }
            | NodeKind::SizeMode { body, .. }
            | NodeKind::Color { body, .. }
            | NodeKind::Group { body } => body.role(),
            NodeKind::Attach { base, .. } => base.role(),
            _ => MathRole::Ordinary,
        }
    }

    /// Returns whether limits default to above/below placement in display style.
    pub fn default_limits(&self) -> bool {
        match &self.kind {
            NodeKind::LargeOperator { limits_default, .. } => *limits_default,
            NodeKind::OperatorName {
                limits_default,
                role: MathRole::Operator,
                ..
            } => *limits_default,
            NodeKind::Brace { .. } => true,
            NodeKind::Style { body, .. }
            | NodeKind::SizeMode { body, .. }
            | NodeKind::RoleOverride { body, .. } => body.default_limits(),
            NodeKind::Attach { base, .. } => base.default_limits(),
            _ => false,
        }
    }

    /// Returns true when this node is an explicit space.
    pub fn is_space(&self) -> bool {
        matches!(self.kind, NodeKind::Space { .. })
    }

    /// Visits this node and all descendants in preorder.
    pub fn visit<'a>(&'a self, visitor: &mut impl FnMut(&'a IrNode)) {
        visitor(self);
        self.visit_children(&mut |child| child.visit(visitor));
    }

    /// Visits direct children in order.
    pub fn visit_children<'a>(&'a self, visitor: &mut impl FnMut(&'a IrNode)) {
        match &self.kind {
            NodeKind::Row { children } => {
                for child in children {
                    visitor(child);
                }
            }
            NodeKind::Fraction {
                numerator,
                denominator,
                ..
            } => {
                visitor(numerator);
                visitor(denominator);
            }
            NodeKind::Radical { radicand, degree } => {
                visitor(radicand);
                if let Some(degree) = degree {
                    visitor(degree);
                }
            }
            NodeKind::Scripts {
                base,
                superscript,
                subscript,
                ..
            } => {
                visitor(base);
                if let Some(superscript) = superscript {
                    visitor(superscript);
                }
                if let Some(subscript) = subscript {
                    visitor(subscript);
                }
            }
            NodeKind::Attach {
                base,
                top,
                bottom,
                top_left,
                bottom_left,
                top_right,
                bottom_right,
            } => {
                visitor(base);
                for child in [top, bottom, top_left, bottom_left, top_right, bottom_right]
                    .into_iter()
                    .flatten()
                {
                    visitor(child);
                }
            }
            NodeKind::Fenced { body, middle, .. } => {
                visitor(body);
                for part in middle {
                    visitor(&part.body);
                }
            }
            NodeKind::Accent { base: body, .. }
            | NodeKind::Style { body, .. }
            | NodeKind::SizeMode { body, .. }
            | NodeKind::Frame { body, .. }
            | NodeKind::Strike { body, .. }
            | NodeKind::Phantom { body, .. }
            | NodeKind::Smash { body, .. }
            | NodeKind::Color { body, .. }
            | NodeKind::RoleOverride { body, .. }
            | NodeKind::Group { body } => visitor(body),
            NodeKind::Brace {
                body, annotation, ..
            } => {
                visitor(body);
                if let Some(annotation) = annotation {
                    visitor(annotation);
                }
            }
            NodeKind::Lap { body, .. } => visitor(body),
            NodeKind::StretchyArrow { above, below, .. } => {
                visitor(above);
                if let Some(below) = below {
                    visitor(below);
                }
            }
            NodeKind::Grid { rows, .. } => {
                for row in rows {
                    for cell in row {
                        visitor(cell);
                    }
                }
            }
            NodeKind::Over {
                annotation, base, ..
            }
            | NodeKind::Under {
                annotation, base, ..
            } => {
                visitor(annotation);
                visitor(base);
            }
            NodeKind::Identifier { .. }
            | NodeKind::Number { .. }
            | NodeKind::Operator { .. }
            | NodeKind::LargeOperator { .. }
            | NodeKind::OperatorName { .. }
            | NodeKind::Delimiter { .. }
            | NodeKind::Middle { .. }
            | NodeKind::Text { .. }
            | NodeKind::Space { .. } => {}
        }
    }
}
