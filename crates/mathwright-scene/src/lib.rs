//! Scene v1, the device-independent math layout contract.
//!
//! A [`Scene`] is the only interface between layout (`mathwright-core`) and render backends.
//! It carries glyph ids (opaque to this crate), rules and vector paths in `em` units of the
//! base font size, with the baseline at `y = 0` and the y axis pointing up.
//!
//! Layout never depends on scale or color: backends multiply by `px_per_em` and substitute a
//! default color wherever an item carries `color: None`.
//!
//! Serialization is versioned. The binary wire format is
//! `b"MWSC" || u32(version)` (little-endian) `|| postcard(Scene)`.
//! JSON serialization (used for golden tests and debugging) is the bare `serde_json` encoding
//! of the same schema with fields in declaration order.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::fmt;
use std::ops::Range;
use std::sync::Arc;

/// Magic prefix of the binary wire format.
pub const SCENE_MAGIC: [u8; 4] = *b"MWSC";

/// Current Scene schema version.
pub const SCENE_FORMAT_VERSION: u32 = 2;

/// Opaque font identifier assigned by the owning engine's font set.
pub type FontId = u32;

/// Straight (non-premultiplied) RGBA color.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

impl Color {
    /// Opaque black.
    pub const BLACK: Color = Color {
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

    /// Packs the color as `0xRRGGBBAA`.
    pub const fn to_u32(self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | self.a as u32
    }

    /// Unpacks a color from `0xRRGGBBAA`.
    pub const fn from_u32(value: u32) -> Self {
        Self {
            r: (value >> 24) as u8,
            g: (value >> 16) as u8,
            b: (value >> 8) as u8,
            a: value as u8,
        }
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

    /// Returns the color as normalized floats in `[0, 1]`.
    pub fn to_unit(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }

    /// Returns `#RRGGBB` or `#RRGGBBAA` (when alpha is not 255).
    pub fn to_css_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

/// Display list in `em` units.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Schema version, always [`SCENE_FORMAT_VERSION`] for freshly laid-out scenes.
    pub version: u32,
    /// Total advance width in `em`, always `>= 0`.
    pub width: f64,
    /// Height above the baseline in `em`, always `>= 0`.
    pub ascent: f64,
    /// Depth below the baseline in `em`, always `>= 0`.
    pub descent: f64,
    /// Paint items in stable layout order (left-to-right, bottom-up within a node).
    pub items: Vec<SceneItem>,
    /// Semantic groups.
    /// Each range indexes `items`.
    pub groups: Vec<SceneGroup>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::empty()
    }
}

impl Scene {
    /// Creates an empty scene (valid for empty input).
    pub fn empty() -> Self {
        Self {
            version: SCENE_FORMAT_VERSION,
            width: 0.0,
            ascent: 0.0,
            descent: 0.0,
            items: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// Returns an iterator over glyph items.
    pub fn glyphs(&self) -> impl Iterator<Item = &GlyphItem> {
        self.items.iter().filter_map(|item| match item {
            SceneItem::Glyph(glyph) => Some(glyph),
            _ => None,
        })
    }

    /// Validates the backend-independent schema invariants (finite numbers, non-negative
    /// extents, glyph sizes in `(0, 8]`, group ranges within `items`).
    ///
    /// Glyph ids cannot be checked without a font.
    /// Backends validate them against their font set and return an error instead of panicking.
    pub fn validate(&self) -> Result<(), SceneError> {
        let finite = |name: &str, value: f64| -> Result<(), SceneError> {
            if value.is_finite() {
                Ok(())
            } else {
                Err(SceneError::new(format!("{name} is not finite")))
            }
        };
        finite("width", self.width)?;
        finite("ascent", self.ascent)?;
        finite("descent", self.descent)?;
        if self.width < 0.0 {
            return Err(SceneError::new(format!(
                "width must be >= 0, got {}",
                self.width
            )));
        }
        if self.ascent < 0.0 {
            return Err(SceneError::new(format!(
                "ascent must be >= 0, got {}",
                self.ascent
            )));
        }
        if self.descent < 0.0 {
            return Err(SceneError::new(format!(
                "descent must be >= 0, got {}",
                self.descent
            )));
        }
        for (index, item) in self.items.iter().enumerate() {
            match item {
                SceneItem::Glyph(glyph) => {
                    finite(&format!("items[{index}].x"), glyph.x)?;
                    finite(&format!("items[{index}].y"), glyph.y)?;
                    finite(&format!("items[{index}].size"), glyph.size)?;
                    if !(glyph.size > 0.0 && glyph.size <= 8.0) {
                        return Err(SceneError::new(format!(
                            "items[{index}].size must be in (0, 8], got {}",
                            glyph.size
                        )));
                    }
                }
                SceneItem::Rule(rule) => {
                    finite(&format!("items[{index}].x"), rule.x)?;
                    finite(&format!("items[{index}].y_top"), rule.y_top)?;
                    finite(&format!("items[{index}].width"), rule.width)?;
                    finite(&format!("items[{index}].thickness"), rule.thickness)?;
                    if rule.width < 0.0 || rule.thickness < 0.0 {
                        return Err(SceneError::new(format!(
                            "items[{index}] rule has negative width or thickness"
                        )));
                    }
                }
                SceneItem::Path(path) => {
                    for cmd in &path.cmds {
                        for value in cmd.coordinates() {
                            finite(&format!("items[{index}].path"), value)?;
                        }
                    }
                    if let Some(stroke) = &path.stroke {
                        finite(&format!("items[{index}].stroke.width"), stroke.width)?;
                    }
                }
            }
        }
        for (index, group) in self.groups.iter().enumerate() {
            if group.range.start > group.range.end || group.range.end > self.items.len() {
                return Err(SceneError::new(format!(
                    "groups[{index}] range {}..{} is out of bounds for {} items",
                    group.range.start,
                    group.range.end,
                    self.items.len()
                )));
            }
        }
        Ok(())
    }
}

/// One paint primitive.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum SceneItem {
    /// A glyph outline addressed by glyph id.
    Glyph(GlyphItem),
    /// An axis-aligned filled rectangle (fraction bar, overline, boxed frame edge).
    Rule(RuleItem),
    /// Vector path (`\cancel`, decorative strokes).
    Path(PathItem),
}

/// A glyph placed at `(x, y)` in `em`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphItem {
    /// Font identifier in the owning engine's font set.
    pub font: FontId,
    /// Glyph id inside that font (size variants often have no Unicode mapping).
    pub glyph: u32,
    /// Glyph origin x in `em` from the left edge of the scene.
    pub x: f64,
    /// Glyph origin y in `em` from the baseline with up positive.
    pub y: f64,
    /// Glyph scale relative to the base size (`1.0` base, `0.8` script, ...).
    pub size: f64,
    /// Explicit color, where `None` means the backend default color.
    pub color: Option<Color>,
}

/// A filled rectangle extending downward from `y_top` by `thickness`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct RuleItem {
    /// Left edge in `em`.
    pub x: f64,
    /// Top edge in `em`.
    pub y_top: f64,
    /// Width in `em`.
    pub width: f64,
    /// Thickness in `em`.
    pub thickness: f64,
    /// Explicit color, where `None` means the backend default color.
    pub color: Option<Color>,
}

/// A vector path with optional fill and stroke.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct PathItem {
    /// Typed path commands (not strings).
    pub cmds: Vec<PathCmd>,
    /// Fill color.
    /// `None` leaves the path unfilled unless a stroke is present.
    pub fill: Option<Color>,
    /// Optional stroke.
    pub stroke: Option<Stroke>,
}

/// Typed path command in `em`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCmd {
    /// Move to `(x, y)`.
    M(f64, f64),
    /// Line to `(x, y)`.
    L(f64, f64),
    /// Quadratic Bézier: control `[cx, cy]`, end `[x, y]`.
    Q([f64; 4]),
    /// Cubic Bézier: controls `[c1x, c1y]`, `[c2x, c2y]`, end `[x, y]`.
    C([f64; 6]),
    /// Close the current subpath.
    Z,
}

impl PathCmd {
    /// Returns the coordinates of the command (empty for [`PathCmd::Z`]).
    pub fn coordinates(&self) -> Vec<f64> {
        match self {
            PathCmd::M(x, y) | PathCmd::L(x, y) => vec![*x, *y],
            PathCmd::Q(values) => values.to_vec(),
            PathCmd::C(values) => values.to_vec(),
            PathCmd::Z => Vec::new(),
        }
    }

    /// Returns the end point of the command, when it has one.
    pub fn end_point(&self) -> Option<(f64, f64)> {
        match self {
            PathCmd::M(x, y) | PathCmd::L(x, y) => Some((*x, *y)),
            PathCmd::Q(values) => Some((values[2], values[3])),
            PathCmd::C(values) => Some((values[4], values[5])),
            PathCmd::Z => None,
        }
    }
}

/// Stroke style with round caps and joins.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// Stroke width in `em`.
    pub width: f64,
    /// Explicit stroke color, where `None` means the backend default or inherited color.
    pub color: Option<Color>,
}

/// Semantic grouping of a contiguous item range.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct SceneGroup {
    /// Range of indices into [`Scene::items`].
    pub range: Range<usize>,
    /// Semantic kind.
    pub kind: GroupKind,
    /// Original TeX source of this group, when known.
    pub tex: Option<Arc<str>>,
}

/// Semantic kind of a [`SceneGroup`].
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// Horizontal row.
    Row,
    /// Fraction.
    Fraction,
    /// Radical.
    Radical,
    /// Superscript / subscript scripts.
    Scripts,
    /// Delimiter (stretchable or fixed).
    Delim,
    /// Accent or brace annotation.
    Accent,
    /// Environment (matrix, cases, aligned, ...).
    Environment,
    /// Text run.
    Text,
    /// Large operator or function name.
    Op,
}

/// Output format for [`serialize`].
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneFormat {
    /// Deterministic binary wire format: magic + version + postcard payload.
    Postcard,
    /// `serde_json` encoding of the bare `Scene` (golden tests and debugging).
    Json,
}

/// Scene serialization or validation error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneError {
    message: String,
}

impl SceneError {
    /// Creates an error with the given message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SceneError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SceneError {}

#[cfg(feature = "serde")]
mod wire {
    use super::*;

    /// Serializes a scene in the requested format.
    pub fn serialize(scene: &Scene, format: SceneFormat) -> Result<Vec<u8>, SceneError> {
        scene.validate()?;
        match format {
            SceneFormat::Postcard => {
                let payload = postcard::to_allocvec(scene)
                    .map_err(|error| SceneError::new(format!("postcard encode: {error}")))?;
                let mut out = Vec::with_capacity(8 + payload.len());
                out.extend_from_slice(&SCENE_MAGIC);
                out.extend_from_slice(&SCENE_FORMAT_VERSION.to_le_bytes());
                out.extend_from_slice(&payload);
                Ok(out)
            }
            SceneFormat::Json => serde_json::to_vec(scene)
                .map_err(|error| SceneError::new(format!("json encode: {error}"))),
        }
    }

    /// Serializes a scene as a pretty-printed JSON string (for golden files).
    pub fn serialize_json_pretty(scene: &Scene) -> Result<String, SceneError> {
        scene.validate()?;
        serde_json::to_string_pretty(scene)
            .map_err(|error| SceneError::new(format!("json encode: {error}")))
    }

    /// Deserializes a scene, auto-detecting the binary wire format by its magic prefix and
    /// otherwise parsing JSON. Validates schema invariants on success.
    pub fn deserialize(bytes: &[u8]) -> Result<Scene, SceneError> {
        let scene = if bytes.starts_with(&SCENE_MAGIC) {
            if bytes.len() < 8 {
                return Err(SceneError::new("truncated scene header"));
            }
            let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
            let payload = upgrade(&bytes[8..], version)?;
            postcard::from_bytes::<Scene>(&payload)
                .map_err(|error| SceneError::new(format!("postcard decode: {error}")))?
        } else {
            serde_json::from_slice::<Scene>(bytes)
                .map_err(|error| SceneError::new(format!("json decode: {error}")))?
        };
        if scene.version != SCENE_FORMAT_VERSION {
            return Err(SceneError::new(format!(
                "scene version {} does not match supported version {}",
                scene.version, SCENE_FORMAT_VERSION
            )));
        }
        scene.validate()?;
        Ok(scene)
    }

    #[derive(serde::Deserialize)]
    struct SceneV1 {
        version: u32,
        width: f64,
        ascent: f64,
        descent: f64,
        items: Vec<SceneItemV1>,
        groups: Vec<SceneGroup>,
    }

    #[derive(serde::Deserialize)]
    enum SceneItemV1 {
        Glyph(GlyphItem),
        Rule(RuleItem),
        Path(PathItemV1),
    }

    #[derive(serde::Deserialize)]
    struct PathItemV1 {
        cmds: Vec<PathCmd>,
        fill: Option<Color>,
        stroke: Option<StrokeV1>,
    }

    #[derive(serde::Deserialize)]
    struct StrokeV1 {
        width: f64,
        color: Color,
    }

    fn upgrade_v1(payload: &[u8]) -> Result<Vec<u8>, SceneError> {
        let legacy: SceneV1 = postcard::from_bytes(payload)
            .map_err(|error| SceneError::new(format!("postcard v1 decode: {error}")))?;
        if legacy.version != 1 {
            return Err(SceneError::new(format!(
                "scene v1 payload declares version {}",
                legacy.version
            )));
        }
        let items = legacy
            .items
            .into_iter()
            .map(|item| match item {
                SceneItemV1::Glyph(glyph) => SceneItem::Glyph(glyph),
                SceneItemV1::Rule(rule) => SceneItem::Rule(rule),
                SceneItemV1::Path(path) => SceneItem::Path(PathItem {
                    cmds: path.cmds,
                    fill: path.fill,
                    stroke: path.stroke.map(|stroke| Stroke {
                        width: stroke.width,
                        color: Some(stroke.color),
                    }),
                }),
            })
            .collect();
        let scene = Scene {
            version: SCENE_FORMAT_VERSION,
            width: legacy.width,
            ascent: legacy.ascent,
            descent: legacy.descent,
            items,
            groups: legacy.groups,
        };
        postcard::to_allocvec(&scene)
            .map_err(|error| SceneError::new(format!("postcard v2 encode: {error}")))
    }

    /// Upgrades a postcard payload from `version` to [`SCENE_FORMAT_VERSION`].
    pub fn upgrade(payload: &[u8], version: u32) -> Result<Vec<u8>, SceneError> {
        match version {
            0 => Err(SceneError::new("unsupported scene version 0")),
            1 => upgrade_v1(payload),
            2 => Ok(payload.to_vec()),
            other => Err(SceneError::new(format!(
                "unsupported future scene version {other}"
            ))),
        }
    }
}

#[cfg(feature = "serde")]
pub use wire::{deserialize, serialize, serialize_json_pretty, upgrade};

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn sample_scene() -> Scene {
        Scene {
            version: SCENE_FORMAT_VERSION,
            width: 2.5,
            ascent: 1.25,
            descent: 0.5,
            items: vec![
                SceneItem::Glyph(GlyphItem {
                    font: 0,
                    glyph: 42,
                    x: 0.1,
                    y: 0.0,
                    size: 1.0,
                    color: None,
                }),
                SceneItem::Rule(RuleItem {
                    x: 0.0,
                    y_top: 0.4,
                    width: 2.5,
                    thickness: 0.04,
                    color: Some(Color::rgb(0x11, 0x22, 0x33)),
                }),
                SceneItem::Path(PathItem {
                    cmds: vec![
                        PathCmd::M(0.0, 0.0),
                        PathCmd::L(1.0, 1.0),
                        PathCmd::Q([0.5, 0.25, 1.0, 0.5]),
                        PathCmd::C([0.1, 0.2, 0.3, 0.4, 0.5, 0.6]),
                        PathCmd::Z,
                    ],
                    fill: Some(Color::BLACK),
                    stroke: Some(Stroke {
                        width: 0.06,
                        color: Some(Color::rgba(0, 0, 0, 128)),
                    }),
                }),
            ],
            groups: vec![
                SceneGroup {
                    range: 0..1,
                    kind: GroupKind::Fraction,
                    tex: Some(Arc::from(r"\frac{a}{b}")),
                },
                SceneGroup {
                    range: 1..3,
                    kind: GroupKind::Row,
                    tex: None,
                },
            ],
        }
    }

    #[test]
    fn postcard_wire_layout_and_roundtrip() {
        let scene = sample_scene();
        let bytes = serialize(&scene, SceneFormat::Postcard).unwrap();
        assert_eq!(&bytes[0..4], b"MWSC");
        assert_eq!(&bytes[4..8], &SCENE_FORMAT_VERSION.to_le_bytes());
        let decoded = deserialize(&bytes).unwrap();
        assert_eq!(decoded, scene);
        let bytes_again = serialize(&decoded, SceneFormat::Postcard).unwrap();
        assert_eq!(
            bytes, bytes_again,
            "postcard roundtrip must be bit-identical"
        );
    }

    #[test]
    fn json_roundtrip() {
        let scene = sample_scene();
        let bytes = serialize(&scene, SceneFormat::Json).unwrap();
        let decoded = deserialize(&bytes).unwrap();
        assert_eq!(decoded, scene);
    }

    #[test]
    fn empty_scene_is_valid() {
        let scene = Scene::empty();
        scene.validate().unwrap();
        let bytes = serialize(&scene, SceneFormat::Postcard).unwrap();
        assert_eq!(deserialize(&bytes).unwrap(), scene);
    }

    #[test]
    fn rejects_bad_invariants() {
        let mut scene = sample_scene();
        scene.width = -1.0;
        assert!(scene.validate().is_err());

        let mut scene = sample_scene();
        scene.ascent = f64::NAN;
        assert!(scene.validate().is_err());

        let mut scene = sample_scene();
        if let SceneItem::Glyph(glyph) = &mut scene.items[0] {
            glyph.size = 9.0;
        }
        assert!(scene.validate().is_err());

        let mut scene = sample_scene();
        scene.groups[0].range = 0..10;
        assert!(scene.validate().is_err());
    }

    #[derive(serde::Serialize)]
    struct LegacyStroke {
        width: f64,
        color: Color,
    }

    #[derive(serde::Serialize)]
    struct LegacyPathItem {
        cmds: Vec<PathCmd>,
        fill: Option<Color>,
        stroke: Option<LegacyStroke>,
    }

    #[derive(serde::Serialize)]
    #[allow(dead_code)]
    enum LegacySceneItem {
        Glyph(GlyphItem),
        Rule(RuleItem),
        Path(LegacyPathItem),
    }

    #[derive(serde::Serialize)]
    struct LegacyScene {
        version: u32,
        width: f64,
        ascent: f64,
        descent: f64,
        items: Vec<LegacySceneItem>,
        groups: Vec<SceneGroup>,
    }

    #[test]
    fn upgrades_v1_scene_stroke_colors() {
        let legacy = LegacyScene {
            version: 1,
            width: 1.0,
            ascent: 1.0,
            descent: 0.0,
            items: vec![LegacySceneItem::Path(LegacyPathItem {
                cmds: vec![PathCmd::M(0.0, 0.0), PathCmd::L(1.0, 1.0)],
                fill: None,
                stroke: Some(LegacyStroke {
                    width: 0.1,
                    color: Color::BLACK,
                }),
            })],
            groups: Vec::new(),
        };
        let payload = postcard::to_allocvec(&legacy).unwrap();
        let mut bytes = Vec::from(SCENE_MAGIC);
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&payload);
        let scene = deserialize(&bytes).unwrap();
        assert_eq!(scene.version, SCENE_FORMAT_VERSION);
        match &scene.items[0] {
            SceneItem::Path(path) => {
                let stroke = path.stroke.as_ref().unwrap();
                assert_eq!(stroke.width, 0.1);
                assert_eq!(stroke.color, Some(Color::BLACK));
            }
            _ => panic!("expected path item"),
        }
    }

    #[test]
    fn rejects_future_version() {
        let scene = sample_scene();
        let mut bytes = serialize(&scene, SceneFormat::Postcard).unwrap();
        bytes[4..8].copy_from_slice(&999u32.to_le_bytes());
        assert!(deserialize(&bytes).is_err());
    }

    #[test]
    fn color_hex_parsing() {
        assert_eq!(Color::parse_hex("#abc"), Some(Color::rgb(0xaa, 0xbb, 0xcc)));
        assert_eq!(
            Color::parse_hex("#112233"),
            Some(Color::rgb(0x11, 0x22, 0x33))
        );
        assert_eq!(
            Color::parse_hex("11223344"),
            Some(Color::rgba(0x11, 0x22, 0x33, 0x44))
        );
        assert_eq!(Color::parse_hex("#12"), None);
        assert_eq!(
            Color::from_u32(0x11223344),
            Color::rgba(0x11, 0x22, 0x33, 0x44)
        );
        assert_eq!(Color::rgba(0x11, 0x22, 0x33, 0x44).to_u32(), 0x11223344);
    }

    fn finite() -> impl Strategy<Value = f64> {
        prop_oneof![Just(0.0), (-100.0f64..100.0)].prop_filter("finite", |v| v.is_finite())
    }

    fn arbitrary_scene() -> impl Strategy<Value = Scene> {
        let glyph = (
            0u32..10,
            finite(),
            finite(),
            0.01f64..8.0,
            prop::option::of(Just(Color::BLACK)),
        )
            .prop_map(|(glyph, x, y, size, color)| {
                SceneItem::Glyph(GlyphItem {
                    font: 0,
                    glyph,
                    x,
                    y,
                    size,
                    color,
                })
            });
        let rule = (
            finite(),
            finite(),
            0.0f64..10.0,
            0.0f64..1.0,
            prop::option::of(Just(Color::BLACK)),
        )
            .prop_map(|(x, y_top, width, thickness, color)| {
                SceneItem::Rule(RuleItem {
                    x,
                    y_top,
                    width,
                    thickness,
                    color,
                })
            });
        let path = (0.0f64..5.0, finite(), finite()).prop_map(|(a, b, c)| {
            SceneItem::Path(PathItem {
                cmds: vec![PathCmd::M(a, b), PathCmd::L(b, c), PathCmd::Z],
                fill: Some(Color::BLACK),
                stroke: None,
            })
        });
        let item = prop_oneof![glyph, rule, path];
        (
            0.0f64..10.0,
            0.0f64..10.0,
            0.0f64..10.0,
            prop::collection::vec(item, 0..12),
        )
            .prop_map(|(width, ascent, descent, items)| {
                let groups = if items.is_empty() {
                    Vec::new()
                } else {
                    vec![SceneGroup {
                        range: 0..items.len(),
                        kind: GroupKind::Row,
                        tex: None,
                    }]
                };
                Scene {
                    version: SCENE_FORMAT_VERSION,
                    width,
                    ascent,
                    descent,
                    items,
                    groups,
                }
            })
    }

    proptest! {
        #[test]
        fn postcard_roundtrip_is_bitwise(scene in arbitrary_scene()) {
            let bytes = serialize(&scene, SceneFormat::Postcard).unwrap();
            let decoded = deserialize(&bytes).unwrap();
            prop_assert_eq!(&decoded, &scene);
            prop_assert_eq!(serialize(&decoded, SceneFormat::Postcard).unwrap(), bytes);
        }

        #[test]
        fn json_roundtrip_preserves_scene(scene in arbitrary_scene()) {
            let bytes = serialize(&scene, SceneFormat::Json).unwrap();
            let decoded = deserialize(&bytes).unwrap();
            prop_assert_eq!(decoded, scene);
        }
    }
}
