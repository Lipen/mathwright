//! Presentation MathML Core input frontend.

use std::collections::BTreeMap;

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSpec, GridKind, IrColor, IrNode, LimitsPlacement,
    MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, PhantomMode, SmashMode,
    SourceMapEntry, SourceSpan, TextStyle,
};

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the supported MathML subset.
pub const MATHML_INPUT_VERSION: &str = "mathml-core-subset/1";

const SUPPORTED: &[&str] = &[
    "math, mrow, mi, mn, mo, mtext, mspace",
    "mfrac, msqrt, mroot",
    "msup, msub, msubsup, munder, mover, munderover",
    "mtable, mtr, mtd",
    "semantics, annotation",
    "mstyle, mphantom, mpadded, menclose",
    "MathML Core presentation attributes",
];

const UNSUPPORTED: &[&str] = &[
    "CSS and inline style",
    "JavaScript and DOM events",
    "external resources and DTD entities",
    "full MathML content markup",
];

const LOSS_CODES: &[&str] = &[
    "approx_hint",
    "dropped_attribute",
    "defaulted_style",
    "extension_ignored",
];

/// MathML Core subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct MathMlFrontend;

impl MathMlFrontend {
    /// Parses MathML text into canonical Math IR.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(text.len())?;
        let mut parser = XmlParser::new(text, limits);
        let root = parser
            .parse_root()
            .map_err(|error| error.with_format(InputFormat::MathMl))?;
        let mut converter = Converter {
            next_id: 0,
            losses: Vec::new(),
        };
        let (expression, display) = converter
            .convert_math(&root)
            .map_err(|error| error.with_format(InputFormat::MathMl))?;
        let display = root.attr("display") == Some("block") || options.display || display;
        let mut document = MathIrDocument::new(expression)
            .with_input_format(InputFormat::MathMl.as_str())
            .with_display(display);
        document.diagnostics = converter
            .losses
            .iter()
            .map(|loss| loss.to_diagnostic(InputFormat::MathMl))
            .collect();
        document.source_map.push(SourceMapEntry {
            node_id: document.expression.id,
            span: root.span,
            input_format: Some(InputFormat::MathMl.as_str().to_string()),
        });
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::MathMl))?;
        document.validate().map_err(|error| {
            InputError::new("mathml_ir_invalid", error.message()).with_format(InputFormat::MathMl)
        })?;
        let losses = converter.losses;
        Ok(ParsedInput::from_document(
            InputFormat::MathMl,
            document,
            losses,
        ))
    }
}

impl Frontend for MathMlFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::MathMl
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::MathMl,
            versions: &[MATHML_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown elements and attributes are errors",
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
            .with_format(InputFormat::MathMl)
        })?;
        Self::parse_text(text, options, limits)
    }
}

#[derive(Clone, Debug)]
struct Element {
    name: String,
    attrs: BTreeMap<String, String>,
    children: Vec<XmlNode>,
    span: SourceSpan,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    fn text_content(&self) -> Result<String, InputError> {
        let mut out = String::new();
        for child in &self.children {
            match child {
                XmlNode::Text { text, .. } => out.push_str(text),
                XmlNode::Element(element) => {
                    return Err(InputError::new(
                        "mathml_invalid_content",
                        format!(
                            "token element <{}> must not contain <{}>",
                            self.name, element.name
                        ),
                    )
                    .with_path(format!("/{}", self.name)));
                }
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug)]
enum XmlNode {
    Element(Element),
    Text { text: String, span: SourceSpan },
}

impl XmlNode {
    fn as_element(&self) -> Option<&Element> {
        match self {
            XmlNode::Element(element) => Some(element),
            XmlNode::Text { .. } => None,
        }
    }
}

struct XmlParser<'a> {
    source: &'a str,
    at: usize,
    limits: &'a InputLimits,
}

impl<'a> XmlParser<'a> {
    fn new(source: &'a str, limits: &'a InputLimits) -> Self {
        Self {
            source,
            at: 0,
            limits,
        }
    }

    fn parse_root(&mut self) -> Result<Element, InputError> {
        self.skip_prolog()?;
        let root = self.parse_element(0)?;
        self.skip_prolog()?;
        if self.at < self.source.len() {
            return Err(self.error(
                "mathml_trailing_content",
                "unexpected trailing content after <math>",
                self.at,
            ));
        }
        if root.name != "math" {
            return Err(self
                .error(
                    "mathml_root_element",
                    format!("expected <math> root element, found <{}>", root.name),
                    root.span.start,
                )
                .with_path("/"));
        }
        Ok(root)
    }

    fn skip_prolog(&mut self) -> Result<(), InputError> {
        loop {
            self.skip_whitespace();
            if self.rest().starts_with("<?") {
                let Some(end) = self.rest().find("?>") else {
                    return Err(self.error(
                        "mathml_xml",
                        "unterminated processing instruction",
                        self.at,
                    ));
                };
                self.at += end + 2;
                continue;
            }
            if self.rest().starts_with("<!--") {
                let Some(end) = self.rest().find("-->") else {
                    return Err(self.error("mathml_xml", "unterminated comment", self.at));
                };
                self.at += end + 3;
                continue;
            }
            if self.rest().starts_with("<!") {
                return Err(self.error(
                    "mathml_doctype_unsupported",
                    "DOCTYPE and declarations are not supported",
                    self.at,
                ));
            }
            break;
        }
        Ok(())
    }

    fn parse_element(&mut self, depth: u64) -> Result<Element, InputError> {
        if depth > self.limits.max_depth {
            return Err(
                InputError::limit(InputLimitKind::Depth, self.limits.max_depth)
                    .with_format(InputFormat::MathMl),
            );
        }
        if !self.consume("<") {
            return Err(self.error("mathml_xml", "expected element start", self.at));
        }
        let start = self.at.saturating_sub(1);
        let name = self.parse_name()?;
        let mut attrs = BTreeMap::new();
        loop {
            self.skip_whitespace();
            if self.rest().starts_with("/>") {
                self.at += 2;
                return Ok(Element {
                    name,
                    attrs,
                    children: Vec::new(),
                    span: SourceSpan {
                        start,
                        end: self.at,
                    },
                });
            }
            if self.consume(">") {
                break;
            }
            let attr_start = self.at;
            let attr_name = self.parse_name()?;
            self.skip_whitespace();
            if !self.consume("=") {
                return Err(self.error(
                    "mathml_xml",
                    format!("attribute {attr_name:?} is missing '='"),
                    attr_start,
                ));
            }
            self.skip_whitespace();
            let value = self.parse_attribute_value()?;
            if attrs.insert(attr_name.clone(), value).is_some() {
                return Err(self.error(
                    "mathml_duplicate_attribute",
                    format!("duplicate attribute {attr_name:?}"),
                    attr_start,
                ));
            }
        }
        let mut children = Vec::new();
        loop {
            if self.at >= self.source.len() {
                return Err(self.error(
                    "mathml_xml",
                    format!("unterminated <{name}> element"),
                    start,
                ));
            }
            if self.rest().starts_with("</") {
                self.at += 2;
                let close = self.parse_name()?;
                self.skip_whitespace();
                if !self.consume(">") {
                    return Err(self.error("mathml_xml", "unterminated closing tag", self.at));
                }
                if close != name {
                    return Err(self.error(
                        "mathml_xml",
                        format!("closing tag </{close}> does not match <{name}>"),
                        start,
                    ));
                }
                return Ok(Element {
                    name,
                    attrs,
                    children,
                    span: SourceSpan {
                        start,
                        end: self.at,
                    },
                });
            }
            if self.rest().starts_with("<!--") {
                let Some(end) = self.rest().find("-->") else {
                    return Err(self.error("mathml_xml", "unterminated comment", self.at));
                };
                self.at += end + 3;
                continue;
            }
            if self.rest().starts_with("<![CDATA[") {
                let content_start = self.at + 9;
                let Some(end) = self.source[content_start..].find("]]>") else {
                    return Err(self.error("mathml_xml", "unterminated CDATA", self.at));
                };
                let end = content_start + end;
                children.push(XmlNode::Text {
                    text: self.source[content_start..end].to_string(),
                    span: SourceSpan {
                        start: self.at,
                        end: end + 3,
                    },
                });
                self.at = end + 3;
                continue;
            }
            if self.rest().starts_with("<?") {
                let Some(end) = self.rest().find("?>") else {
                    return Err(self.error(
                        "mathml_xml",
                        "unterminated processing instruction",
                        self.at,
                    ));
                };
                self.at += end + 2;
                continue;
            }
            if self.rest().starts_with("<!") {
                return Err(self.error(
                    "mathml_doctype_unsupported",
                    "declarations are not supported",
                    self.at,
                ));
            }
            if self.rest().starts_with('<') {
                let child = self.parse_element(depth + 1)?;
                children.push(XmlNode::Element(child));
                continue;
            }
            let text_start = self.at;
            let Some(tag) = self.rest().find('<') else {
                return Err(self.error(
                    "mathml_xml",
                    format!("unterminated <{name}> element"),
                    start,
                ));
            };
            let raw = &self.source[text_start..text_start + tag];
            let decoded = decode_entities(raw, text_start, self.source)?;
            let keep = !matches!(
                name.as_str(),
                "mrow"
                    | "mfrac"
                    | "msqrt"
                    | "mroot"
                    | "msup"
                    | "msub"
                    | "msubsup"
                    | "munder"
                    | "mover"
                    | "munderover"
                    | "mtable"
                    | "mtr"
                    | "mtd"
                    | "semantics"
                    | "mstyle"
                    | "mphantom"
                    | "mpadded"
                    | "menclose"
                    | "math"
            ) || !decoded.trim().is_empty();
            if keep {
                children.push(XmlNode::Text {
                    text: decoded,
                    span: SourceSpan {
                        start: text_start,
                        end: text_start + tag,
                    },
                });
            }
            self.at += tag;
        }
    }

    fn parse_name(&mut self) -> Result<String, InputError> {
        let start = self.at;
        while let Some(ch) = self.rest().chars().next() {
            if ch.is_ascii_alphanumeric() || matches!(ch, ':' | '_' | '-' | '.') {
                self.at += ch.len_utf8();
            } else {
                break;
            }
        }
        if self.at == start {
            return Err(self.error("mathml_xml", "expected XML name", self.at));
        }
        Ok(self.source[start..self.at].to_string())
    }

    fn parse_attribute_value(&mut self) -> Result<String, InputError> {
        let Some(quote) = self.rest().chars().next() else {
            return Err(self.error("mathml_xml", "missing attribute value", self.at));
        };
        if quote != '"' && quote != '\'' {
            return Err(self.error("mathml_xml", "attribute values must be quoted", self.at));
        }
        self.at += 1;
        let start = self.at;
        let Some(end) = self.rest().find(quote) else {
            return Err(self.error("mathml_xml", "unterminated attribute value", start));
        };
        let raw = &self.source[start..start + end];
        let value = decode_entities(raw, start, self.source)?;
        self.at += end + 1;
        Ok(value)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.rest().chars().next() {
            if ch.is_whitespace() {
                self.at += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn consume(&mut self, token: &str) -> bool {
        if self.rest().starts_with(token) {
            self.at += token.len();
            true
        } else {
            false
        }
    }

    fn rest(&self) -> &'a str {
        &self.source[self.at..]
    }

    fn error(&self, code: &str, message: impl Into<String>, offset: usize) -> InputError {
        InputError::at(code, message, offset, self.source)
    }
}

fn decode_entities(raw: &str, base: usize, source: &str) -> Result<String, InputError> {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut at = 0usize;
    while at < bytes.len() {
        if bytes[at] != b'&' {
            let ch = raw[at..].chars().next().unwrap_or('\0');
            out.push(ch);
            at += ch.len_utf8();
            continue;
        }
        let Some(semi) = raw[at..].find(';') else {
            return Err(InputError::at(
                "mathml_unknown_entity",
                "unterminated XML entity",
                base + at,
                source,
            ));
        };
        let entity = &raw[at + 1..at + semi];
        let decoded = match entity {
            "lt" => '<',
            "gt" => '>',
            "amp" => '&',
            "quot" => '"',
            "apos" => '\'',
            other if other.starts_with("#x") || other.starts_with("#X") => {
                u32::from_str_radix(&other[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(|| {
                        InputError::at(
                            "mathml_unknown_entity",
                            format!("invalid numeric entity &{entity};"),
                            base + at,
                            source,
                        )
                    })?
            }
            other if other.starts_with('#') => other[1..]
                .parse::<u32>()
                .ok()
                .and_then(char::from_u32)
                .ok_or_else(|| {
                    InputError::at(
                        "mathml_unknown_entity",
                        format!("invalid numeric entity &{entity};"),
                        base + at,
                        source,
                    )
                })?,
            _ => {
                return Err(InputError::at(
                    "mathml_unknown_entity",
                    format!("unknown entity &{entity};"),
                    base + at,
                    source,
                ));
            }
        };
        out.push(decoded);
        at += semi + 1;
    }
    Ok(out)
}

struct Converter {
    next_id: NodeId,
    losses: Vec<Loss>,
}

impl Converter {
    fn node(&mut self, kind: NodeKind, span: SourceSpan) -> IrNode {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let mut node = IrNode::new(id, kind);
        node.span = Some(span);
        node
    }

    fn loss(
        &mut self,
        kind: LossKind,
        code: &str,
        message: impl Into<String>,
        span: SourceSpan,
        path: &str,
    ) {
        self.losses.push(
            Loss::new(kind, code, message)
                .with_span(span)
                .with_path(path.to_string()),
        );
    }

    fn convert_math(&mut self, root: &Element) -> Result<(IrNode, bool), InputError> {
        self.check_attrs(
            root,
            &[
                "xmlns",
                "display",
                "displaystyle",
                "scriptlevel",
                "mathvariant",
            ],
            "/math",
        )?;
        let display = match root.attr("display") {
            Some("block") => true,
            Some("inline") | None => false,
            Some(other) => {
                return Err(InputError::new(
                    "mathml_invalid_attribute",
                    format!("invalid display value {other:?}"),
                )
                .with_path("/math/@display"));
            }
        };
        if let Some(variant) = root.attr("mathvariant") {
            let _ = parse_variant(variant, "/math/@mathvariant")?;
            let span = root.span;
            self.loss(
                LossKind::ApproximatedHint,
                "approx_hint",
                "root mathvariant is not applied to a standalone node",
                span,
                "/math/@mathvariant",
            );
        }
        let children = self.convert_children(root, "/math")?;
        let mut node = self.node(NodeKind::Row { children }, root.span);
        if let Some(level) = root.attr("scriptlevel") {
            node.presentation.script_level = Some(parse_script_level(level, "/math/@scriptlevel")?);
        }
        let display = display || root.attr("displaystyle") == Some("true");
        Ok((node, display))
    }

    fn convert_children(
        &mut self,
        element: &Element,
        path: &str,
    ) -> Result<Vec<IrNode>, InputError> {
        let mut out = Vec::new();
        for (index, child) in element.children.iter().enumerate() {
            let child_path = match child {
                XmlNode::Element(child) => format!("{path}/{}({index})", child.name),
                XmlNode::Text { .. } => format!("{path}/text({index})"),
            };
            match child {
                XmlNode::Text { text, .. } => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    return Err(InputError::new(
                        "mathml_unexpected_text",
                        format!(
                            "unexpected text {:?} inside <{}>",
                            text.trim(),
                            element.name
                        ),
                    )
                    .with_span(child_span(child))
                    .with_path(child_path));
                }
                XmlNode::Element(child) => out.push(self.convert_element(child, &child_path)?),
            }
        }
        let span = element.span;
        Ok(crate::roles::settle_binaries(out, |role, body| {
            self.node(
                NodeKind::RoleOverride {
                    role,
                    body: Box::new(body),
                },
                span,
            )
        }))
    }

    fn convert_element(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        let span = element.span;
        match element.name.as_str() {
            "mrow" => {
                self.check_attrs(element, &[], path)?;
                if let Some(fenced) = self.try_fenced(element, path)? {
                    return Ok(fenced);
                }
                let children = self.convert_children(element, path)?;
                Ok(self.node(NodeKind::Row { children }, span))
            }
            "mi" => self.convert_mi(element, path),
            "mn" => self.convert_mn(element, path),
            "mo" => self.convert_mo(element, path),
            "mtext" => self.convert_mtext(element, path),
            "mspace" => self.convert_mspace(element, path),
            "mfrac" => self.convert_mfrac(element, path),
            "msqrt" => self.convert_msqrt(element, path),
            "mroot" => self.convert_mroot(element, path),
            "msup" | "msub" | "msubsup" => self.convert_scripts(element, path),
            "mmultiscripts" => self.convert_mmultiscripts(element, path),
            "munder" | "mover" | "munderover" => self.convert_under_over(element, path),
            "mtable" => self.convert_table(element, path),
            "semantics" => self.convert_semantics(element, path),
            "mstyle" => self.convert_mstyle(element, path),
            "mphantom" => self.convert_mphantom(element, path),
            "mpadded" => self.convert_mpadded(element, path),
            "menclose" => self.convert_menclose(element, path),
            "annotation" => Err(InputError::new(
                "mathml_invalid_element",
                "<annotation> is only allowed inside <semantics>",
            )
            .with_span(span)
            .with_path(path)),
            other => Err(InputError::new(
                "mathml_unknown_element",
                format!("unknown MathML element <{other}>"),
            )
            .with_span(span)
            .with_path(path)),
        }
    }

    fn convert_mi(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["mathvariant", "mathcolor"], path)?;
        let text = element.text_content()?.trim().to_string();
        if text.is_empty() {
            return Err(
                InputError::new("mathml_invalid_content", "<mi> must contain text")
                    .with_span(element.span)
                    .with_path(path),
            );
        }
        let variant = element
            .attr("mathvariant")
            .map(|value| parse_variant(value, &format!("{path}/@mathvariant")))
            .transpose()?
            .unwrap_or_else(|| {
                if text.chars().count() == 1 && text.chars().all(char::is_alphabetic) {
                    MathVariant::Italic
                } else {
                    MathVariant::Normal
                }
            });
        let mut node = if text.chars().count() > 1 && variant == MathVariant::Normal {
            let limits_default = is_limit_operator(&text);
            self.node(
                NodeKind::OperatorName {
                    name: text,
                    limits_default,
                    role: MathRole::Operator,
                },
                element.span,
            )
        } else {
            self.node(
                NodeKind::Identifier {
                    text,
                    variant,
                    role: MathRole::Ordinary,
                },
                element.span,
            )
        };
        if let Some(color) = element.attr("mathcolor") {
            apply_color(
                &mut node,
                parse_color(color, &format!("{path}/@mathcolor"))?,
            );
        }
        Ok(node)
    }

    fn convert_mn(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["mathvariant", "mathcolor"], path)?;
        let text = element.text_content()?.trim().to_string();
        if text.is_empty()
            || !text
                .chars()
                .all(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',')
        {
            return Err(
                InputError::new("mathml_invalid_content", "<mn> must contain a number")
                    .with_span(element.span)
                    .with_path(path),
            );
        }
        let variant = element
            .attr("mathvariant")
            .map(|value| parse_variant(value, &format!("{path}/@mathvariant")))
            .transpose()?
            .unwrap_or(MathVariant::Normal);
        let mut node = self.node(
            NodeKind::Number {
                text,
                variant,
                role: MathRole::Ordinary,
            },
            element.span,
        );
        if let Some(color) = element.attr("mathcolor") {
            apply_color(
                &mut node,
                parse_color(color, &format!("{path}/@mathcolor"))?,
            );
        }
        Ok(node)
    }

    fn convert_mo(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(
            element,
            &[
                "mathvariant",
                "mathcolor",
                "fence",
                "stretchy",
                "symmetric",
                "largeop",
                "movablelimits",
                "accent",
                "accentunder",
                "separator",
                "lspace",
                "rspace",
                "form",
            ],
            path,
        )?;
        let text = element.text_content()?.trim().to_string();
        if text.is_empty() {
            return Err(
                InputError::new("mathml_invalid_content", "<mo> must contain text")
                    .with_span(element.span)
                    .with_path(path),
            );
        }
        let chars: Vec<char> = text.chars().collect();
        let single = if chars.len() == 1 {
            chars.first().copied()
        } else {
            None
        };
        let variant = element
            .attr("mathvariant")
            .map(|value| parse_variant(value, &format!("{path}/@mathvariant")))
            .transpose()?
            .unwrap_or(MathVariant::Normal);
        for attr in [
            "symmetric",
            "movablelimits",
            "separator",
            "lspace",
            "rspace",
            "form",
        ] {
            if element.attr(attr).is_some() {
                let span = element.span;
                self.loss(
                    LossKind::DroppedAttribute,
                    "dropped_attribute",
                    format!("attribute {attr:?} on <mo> is not represented in Math IR"),
                    span,
                    &format!("{path}/@{attr}"),
                );
            }
        }
        let largeop = parse_bool_attr(element, "largeop", path)?.unwrap_or(false);
        let accent = parse_bool_attr(element, "accent", path)?.unwrap_or(false);
        let accentunder = parse_bool_attr(element, "accentunder", path)?.unwrap_or(false);
        let stretchy = parse_bool_attr(element, "stretchy", path)?;
        let mut node = if largeop {
            let Some(symbol) = single else {
                return Err(InputError::new(
                    "mathml_invalid_content",
                    "<mo largeop=\"true\"> must contain one character",
                )
                .with_span(element.span)
                .with_path(path));
            };
            self.node(
                NodeKind::LargeOperator {
                    symbol,
                    limits_default: !matches!(symbol, '∫' | '∬' | '∭' | '∮'),
                },
                element.span,
            )
        } else if accent || accentunder {
            self.node(
                NodeKind::Operator {
                    symbol: text,
                    variant,
                    role: MathRole::Ordinary,
                },
                element.span,
            )
        } else if stretchy == Some(false) && single.is_some() {
            let symbol = single.unwrap_or(' ');
            let mut node = self.node(
                NodeKind::Delimiter {
                    glyph: symbol,
                    scale: 1.0,
                    role: role_for_char(symbol),
                    horizontal: false,
                },
                element.span,
            );
            node.presentation.stretch = Some(false);
            node
        } else {
            let role = single.map_or(MathRole::Ordinary, role_for_char);
            self.node(
                NodeKind::Operator {
                    symbol: text,
                    variant,
                    role,
                },
                element.span,
            )
        };
        if let Some(color) = element.attr("mathcolor") {
            apply_color(
                &mut node,
                parse_color(color, &format!("{path}/@mathcolor"))?,
            );
        }
        Ok(node)
    }

    fn convert_mtext(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["mathvariant", "mathcolor"], path)?;
        let text = element.text_content()?;
        let style = element
            .attr("mathvariant")
            .map(
                |value| match parse_variant(value, &format!("{path}/@mathvariant")) {
                    Ok(MathVariant::Bold) => Ok(TextStyle {
                        bold: true,
                        ..TextStyle::NORMAL
                    }),
                    Ok(MathVariant::Italic) => Ok(TextStyle {
                        italic: true,
                        ..TextStyle::NORMAL
                    }),
                    Ok(MathVariant::Monospace) => Ok(TextStyle {
                        mono: true,
                        ..TextStyle::NORMAL
                    }),
                    Ok(_) => Ok(TextStyle::NORMAL),
                    Err(error) => Err(error),
                },
            )
            .transpose()?
            .unwrap_or(TextStyle::NORMAL);
        let mut node = self.node(NodeKind::Text { text, style }, element.span);
        if let Some(color) = element.attr("mathcolor") {
            apply_color(
                &mut node,
                parse_color(color, &format!("{path}/@mathcolor"))?,
            );
        }
        Ok(node)
    }

    fn convert_mspace(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["width", "height", "depth", "mathcolor"], path)?;
        let width = element.attr("width").ok_or_else(|| {
            InputError::new("mathml_missing_attribute", "<mspace> requires width")
                .with_span(element.span)
                .with_path(path)
        })?;
        let em = parse_em(width, &format!("{path}/@width"))?;
        let mut node = self.node(NodeKind::Space { em }, element.span);
        if let Some(color) = element.attr("mathcolor") {
            apply_color(
                &mut node,
                parse_color(color, &format!("{path}/@mathcolor"))?,
            );
        }
        Ok(node)
    }

    fn convert_mfrac(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(
            element,
            &[
                "linethickness",
                "columnalign",
                "rowalign",
                "numalign",
                "denalign",
                "displaystyle",
                "scriptlevel",
            ],
            path,
        )?;
        self.expect_children(element, 2, "mfrac", path)?;
        let numerator_node = self.convert_child(element, 0, path)?;
        let numerator = self.wrap_row(numerator_node, element.span);
        let denominator_node = self.convert_child(element, 1, path)?;
        let denominator = self.wrap_row(denominator_node, element.span);
        let (bar, thickness) = match element.attr("linethickness") {
            None => (true, None),
            Some(value) if value.trim() == "0" => (false, None),
            Some(value) if matches!(value.trim(), "thin" | "medium" | "thick") => {
                let span = element.span;
                self.loss(
                    LossKind::ApproximatedHint,
                    "approx_hint",
                    format!("named linethickness {value:?} approximated with default thickness"),
                    span,
                    &format!("{path}/@linethickness"),
                );
                (true, None)
            }
            Some(value) => {
                let parsed = parse_length_number(value, &format!("{path}/@linethickness"))?;
                if parsed < 0.0 {
                    return Err(InputError::new(
                        "mathml_invalid_attribute",
                        "linethickness must be non-negative",
                    )
                    .with_path(format!("{path}/@linethickness")));
                }
                (parsed > 0.0, (parsed > 0.0).then_some(parsed))
            }
        };
        for attr in ["columnalign", "rowalign"] {
            if element.attr(attr).is_some() {
                let span = element.span;
                self.loss(
                    LossKind::DroppedAttribute,
                    "dropped_attribute",
                    format!("attribute {attr:?} on <mfrac> is not represented in Math IR"),
                    span,
                    &format!("{path}/@{attr}"),
                );
            }
        }
        let parse_align = |attr: &str| -> Result<Option<Alignment>, InputError> {
            let Some(value) = element.attr(attr) else {
                return Ok(None);
            };
            Ok(Some(match value.trim() {
                "left" => Alignment::Left,
                "center" => Alignment::Center,
                "right" => Alignment::Right,
                other => {
                    return Err(InputError::new(
                        "mathml_invalid_attribute",
                        format!("invalid {attr} value {other:?}"),
                    )
                    .with_span(element.span)
                    .with_path(format!("{path}/@{attr}")));
                }
            }))
        };
        let numalign = parse_align("numalign")?;
        let denalign = parse_align("denalign")?;
        let align = match (numalign, denalign) {
            (Some(num), Some(den)) if num == den => Some(num),
            (Some(_), Some(_)) | (Some(_), None) | (None, Some(_)) => {
                let span = element.span;
                let attr = if numalign.is_some() && denalign.is_some() {
                    "denalign"
                } else if numalign.is_some() {
                    "numalign"
                } else {
                    "denalign"
                };
                self.loss(
                    LossKind::DroppedAttribute,
                    "dropped_attribute",
                    "fraction alignment requires matching numalign and denalign values",
                    span,
                    &format!("{path}/@{attr}"),
                );
                None
            }
            (None, None) => None,
        };
        let display = parse_bool_attr(element, "displaystyle", path)?;
        let mut node = self.node(
            NodeKind::Fraction {
                numerator: Box::new(numerator),
                denominator: Box::new(denominator),
                bar,
                thickness,
                left: None,
                right: None,
                forced_display: display,
            },
            element.span,
        );
        if let Some(align) = align {
            node.presentation.align = Some(align);
        }
        if element.attr("scriptlevel").is_some() {
            let script_level = parse_script_level(
                element.attr("scriptlevel").unwrap_or("0"),
                &format!("{path}/@scriptlevel"),
            )?;
            node = self.node(
                NodeKind::SizeMode {
                    body: Box::new(node),
                    display: display.unwrap_or(false),
                    script_level,
                    cramped: false,
                },
                element.span,
            );
        }
        Ok(node)
    }

    fn apply_size_mode(
        &mut self,
        node: IrNode,
        element: &Element,
        path: &str,
    ) -> Result<IrNode, InputError> {
        if element.attr("displaystyle").is_none() && element.attr("scriptlevel").is_none() {
            return Ok(node);
        }
        let display = parse_bool_attr(element, "displaystyle", path)?.unwrap_or(false);
        let script_level = element
            .attr("scriptlevel")
            .map(|value| parse_script_level(value, &format!("{path}/@scriptlevel")))
            .transpose()?
            .unwrap_or(0);
        Ok(self.node(
            NodeKind::SizeMode {
                body: Box::new(node),
                display,
                script_level,
                cramped: false,
            },
            element.span,
        ))
    }

    fn convert_msqrt(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        let radicand = self.convert_single_or_row(element, path)?;
        let span = element.span;
        let radicand = self.wrap_row(radicand, span);
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree: None,
            },
            span,
        ))
    }

    fn convert_mroot(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        self.expect_children(element, 2, "mroot", path)?;
        let radicand_node = self.convert_child(element, 0, path)?;
        let radicand = self.wrap_row(radicand_node, element.span);
        let degree_node = self.convert_child(element, 1, path)?;
        let degree = self.wrap_row(degree_node, element.span);
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree: Some(Box::new(degree)),
            },
            element.span,
        ))
    }

    fn convert_scripts(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        let expected = if element.name == "msubsup" { 3 } else { 2 };
        self.expect_children(element, expected, &element.name, path)?;
        let base = self.convert_child(element, 0, path)?;
        let mut superscript = None;
        let mut subscript = None;
        match element.name.as_str() {
            "msup" => superscript = Some(Box::new(self.convert_child(element, 1, path)?)),
            "msub" => subscript = Some(Box::new(self.convert_child(element, 1, path)?)),
            "msubsup" => {
                subscript = Some(Box::new(self.convert_child(element, 1, path)?));
                superscript = Some(Box::new(self.convert_child(element, 2, path)?));
            }
            _ => {}
        }
        Ok(self.node(
            NodeKind::Scripts {
                base: Box::new(base),
                superscript,
                subscript,
                limits: LimitsPlacement::Auto,
            },
            element.span,
        ))
    }

    fn convert_mmultiscripts(
        &mut self,
        element: &Element,
        path: &str,
    ) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        let mut children = Vec::new();
        for (index, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text { text, .. } if text.trim().is_empty() => {}
                XmlNode::Text { text, .. } => {
                    return Err(InputError::new(
                        "mathml_invalid_content",
                        format!("unexpected text {text:?} inside <mmultiscripts>"),
                    )
                    .with_span(child_span(child))
                    .with_path(format!("{path}/text({index})")));
                }
                XmlNode::Element(child) => children.push((index, child)),
            }
        }
        let Some((base_index, base_element)) = children.first().cloned() else {
            return Err(InputError::new(
                "mathml_invalid_content",
                "<mmultiscripts> requires a base expression",
            )
            .with_span(element.span)
            .with_path(path));
        };
        let base = self.convert_element(
            base_element,
            &format!("{path}/{}({base_index})", base_element.name),
        )?;
        let mut post = Vec::new();
        let mut pre = Vec::new();
        let mut seen_marker = false;
        for (index, child) in children.into_iter().skip(1) {
            let child_path = format!("{path}/{}({index})", child.name);
            if child.name == "mprescripts" {
                self.check_attrs(child, &[], &child_path)?;
                if seen_marker {
                    return Err(InputError::new(
                        "mathml_invalid_content",
                        "<mmultiscripts> allows one <mprescripts/> marker",
                    )
                    .with_span(child.span)
                    .with_path(child_path));
                }
                seen_marker = true;
                continue;
            }
            let empty = child.name == "none"
                || (child.name == "mrow"
                    && child.children.iter().all(|nested| {
                        matches!(nested, XmlNode::Text { text, .. } if text.trim().is_empty())
                    }));
            let slot = if empty {
                self.check_attrs(child, &[], &child_path)?;
                None
            } else {
                Some(self.convert_element(child, &child_path)?)
            };
            if seen_marker {
                pre.push(slot);
            } else {
                post.push(slot);
            }
        }
        if post.len() % 2 != 0 || pre.len() % 2 != 0 {
            return Err(InputError::new(
                "mathml_invalid_content",
                "<mmultiscripts> requires subscript/superscript pairs",
            )
            .with_span(element.span)
            .with_path(path));
        }
        if post.len() > 2 || pre.len() > 2 {
            return Err(InputError::new(
                "mathml_unsupported",
                "<mmultiscripts> supports one postscript pair and one prescript pair",
            )
            .with_span(element.span)
            .with_path(path));
        }
        let post_sub = post.first_mut().and_then(Option::take).map(Box::new);
        let post_sup = post.get_mut(1).and_then(Option::take).map(Box::new);
        let pre_sub = pre.first_mut().and_then(Option::take).map(Box::new);
        let pre_sup = pre.get_mut(1).and_then(Option::take).map(Box::new);
        if post_sub.is_none() && post_sup.is_none() && pre_sub.is_none() && pre_sup.is_none() {
            return Ok(base);
        }
        Ok(self.node(
            NodeKind::Attach {
                base: Box::new(base),
                top: None,
                bottom: None,
                top_left: pre_sup,
                bottom_left: pre_sub,
                top_right: post_sup,
                bottom_right: post_sub,
            },
            element.span,
        ))
    }

    fn convert_under_over(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        let node = self.convert_under_over_inner(element, path)?;
        self.apply_size_mode(node, element, path)
    }

    fn convert_under_over_inner(
        &mut self,
        element: &Element,
        path: &str,
    ) -> Result<IrNode, InputError> {
        self.check_attrs(
            element,
            &["accent", "accentunder", "displaystyle", "scriptlevel"],
            path,
        )?;
        let expected = if element.name == "munderover" { 3 } else { 2 };
        self.expect_children(element, expected, &element.name, path)?;
        let base = self.convert_child(element, 0, path)?;
        let accent = parse_bool_attr(element, "accent", path)?.unwrap_or(false);
        let accentunder = parse_bool_attr(element, "accentunder", path)?.unwrap_or(false);
        if element.name == "mover" && accent {
            let over = self.convert_child(element, 1, path)?;
            return Ok(self.node(
                NodeKind::Accent {
                    base: Box::new(base),
                    accent: accent_from_node(&over, true).unwrap_or(AccentSpec::ArrowAbove),
                    scale: None,
                },
                element.span,
            ));
        }
        if element.name == "munder" && accentunder {
            let under = self.convert_child(element, 1, path)?;
            return Ok(self.node(
                NodeKind::Accent {
                    base: Box::new(base),
                    accent: accent_from_node(&under, false).unwrap_or(AccentSpec::Underline),
                    scale: None,
                },
                element.span,
            ));
        }
        if base.default_limits() || is_operator_node(&base) {
            let (sub, sup) = match element.name.as_str() {
                "munder" => (Some(Box::new(self.convert_child(element, 1, path)?)), None),
                "mover" => (None, Some(Box::new(self.convert_child(element, 1, path)?))),
                "munderover" => (
                    Some(Box::new(self.convert_child(element, 1, path)?)),
                    Some(Box::new(self.convert_child(element, 2, path)?)),
                ),
                _ => (None, None),
            };
            let limits = if base.default_limits() {
                LimitsPlacement::Auto
            } else {
                LimitsPlacement::Forced
            };
            return Ok(self.node(
                NodeKind::Scripts {
                    base: Box::new(base),
                    superscript: sup,
                    subscript: sub,
                    limits,
                },
                element.span,
            ));
        }
        match element.name.as_str() {
            "mover" => {
                let annotation = self.convert_child(element, 1, path)?;
                let role = base_role(&base);
                Ok(self.node(
                    NodeKind::Over {
                        annotation: Box::new(annotation),
                        base: Box::new(base),
                        role,
                    },
                    element.span,
                ))
            }
            "munder" => {
                let annotation = self.convert_child(element, 1, path)?;
                let role = base_role(&base);
                Ok(self.node(
                    NodeKind::Under {
                        annotation: Box::new(annotation),
                        base: Box::new(base),
                        role,
                    },
                    element.span,
                ))
            }
            "munderover" => {
                let sub = self.convert_child(element, 1, path)?;
                let sup = self.convert_child(element, 2, path)?;
                Ok(self.node(
                    NodeKind::Scripts {
                        base: Box::new(base),
                        superscript: Some(Box::new(sup)),
                        subscript: Some(Box::new(sub)),
                        limits: LimitsPlacement::Forced,
                    },
                    element.span,
                ))
            }
            _ => unreachable!(),
        }
    }

    fn convert_table(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(
            element,
            &["columnalign", "rowalign", "displaystyle", "scriptlevel"],
            path,
        )?;
        let alignments = match element.attr("columnalign") {
            Some(value) => parse_alignments(value, &format!("{path}/@columnalign"))?,
            None => Vec::new(),
        };
        if element.attr("rowalign").is_some() {
            let span = element.span;
            self.loss(
                LossKind::DroppedAttribute,
                "dropped_attribute",
                "rowalign is accepted but not represented in Math IR grids",
                span,
                &format!("{path}/@rowalign"),
            );
        }
        let mut rows = Vec::new();
        for (row_index, child) in element.children.iter().enumerate() {
            let row_path = format!("{path}/mtr({row_index})");
            match child {
                XmlNode::Text { text, .. } if text.trim().is_empty() => continue,
                XmlNode::Text { text, .. } => {
                    return Err(InputError::new(
                        "mathml_invalid_content",
                        format!("unexpected text {text:?} in <mtable>"),
                    )
                    .with_span(child_span(child))
                    .with_path(row_path));
                }
                XmlNode::Element(row) => {
                    if row.name != "mtr" {
                        return Err(InputError::new(
                            "mathml_invalid_content",
                            format!("<mtable> expects <mtr>, found <{}>", row.name),
                        )
                        .with_span(row.span)
                        .with_path(row_path));
                    }
                    self.check_attrs(row, &[], &row_path)?;
                    let mut cells = Vec::new();
                    let mut cell_index = 0usize;
                    for cell in &row.children {
                        match cell {
                            XmlNode::Text { text, .. } if text.trim().is_empty() => continue,
                            XmlNode::Text { text, .. } => {
                                return Err(InputError::new(
                                    "mathml_invalid_content",
                                    format!("unexpected text {text:?} in <mtr>"),
                                )
                                .with_span(child_span(cell))
                                .with_path(format!("{row_path}/mtd({cell_index})")));
                            }
                            XmlNode::Element(cell) => {
                                if cell.name != "mtd" {
                                    return Err(InputError::new(
                                        "mathml_invalid_content",
                                        format!("<mtr> expects <mtd>, found <{}>", cell.name),
                                    )
                                    .with_span(cell.span)
                                    .with_path(format!("{row_path}/mtd({cell_index})")));
                                }
                                let cell_path = format!("{row_path}/mtd({cell_index})");
                                self.check_attrs(
                                    cell,
                                    &["columnalign", "rowspan", "columnspan"],
                                    &cell_path,
                                )?;
                                if cell.attr("rowspan").is_some()
                                    || cell.attr("columnspan").is_some()
                                {
                                    let span = cell.span;
                                    self.loss(
                                        LossKind::DroppedAttribute,
                                        "dropped_attribute",
                                        "cell spans are not represented in Math IR grids",
                                        span,
                                        &cell_path,
                                    );
                                }
                                if cell.attr("columnalign").is_some() {
                                    let span = cell.span;
                                    self.loss(
                                        LossKind::DroppedAttribute,
                                        "dropped_attribute",
                                        "cell columnalign is not represented in Math IR grids",
                                        span,
                                        &format!("{cell_path}/@columnalign"),
                                    );
                                }
                                let children = self.convert_children(cell, &cell_path)?;
                                cells.push(self.node(NodeKind::Row { children }, cell.span));
                                cell_index += 1;
                            }
                        }
                    }
                    rows.push(cells);
                }
            }
        }
        let kind = if alignments == [Alignment::Right, Alignment::Left] {
            GridKind::Aligned
        } else if alignments.is_empty()
            || alignments.iter().all(|align| *align == Alignment::Center)
        {
            GridKind::Matrix {
                left: None,
                right: None,
            }
        } else {
            GridKind::Array
        };
        let columns = if matches!(kind, GridKind::Array) {
            alignments
        } else {
            Vec::new()
        };
        let node = self.node(
            NodeKind::Grid {
                kind,
                columns,
                rows,
                augment: None,
                row_gap: None,
                column_gap: None,
                reverse: false,
            },
            element.span,
        );
        self.apply_size_mode(node, element, path)
    }

    fn convert_semantics(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        let mut body: Option<IrNode> = None;
        let mut annotations = Vec::new();
        for (index, child) in element.children.iter().enumerate() {
            let child_path = format!("{path}/semantics({index})");
            match child {
                XmlNode::Text { text, .. } if text.trim().is_empty() => {}
                XmlNode::Text { text, .. } => {
                    return Err(InputError::new(
                        "mathml_invalid_content",
                        format!("unexpected text {text:?} in <semantics>"),
                    )
                    .with_span(child_span(child))
                    .with_path(child_path));
                }
                XmlNode::Element(child) if child.name == "annotation" => {
                    self.check_attrs(child, &["encoding"], &child_path)?;
                    let encoding = child.attr("encoding").unwrap_or("").to_string();
                    let text = child.text_content()?;
                    annotations.push(serde_json::json!({ "encoding": encoding, "text": text }));
                }
                XmlNode::Element(child) => {
                    if body.is_some() {
                        return Err(InputError::new(
                            "mathml_invalid_content",
                            "<semantics> may contain only one presentation child",
                        )
                        .with_span(child.span)
                        .with_path(child_path));
                    }
                    body = Some(self.convert_element(child, &child_path)?);
                }
            }
        }
        let Some(body) = body else {
            return Err(InputError::new(
                "mathml_invalid_content",
                "<semantics> must contain a presentation child",
            )
            .with_span(element.span)
            .with_path(path));
        };
        let mut node = self.node(
            NodeKind::Group {
                body: Box::new(body),
            },
            element.span,
        );
        if !annotations.is_empty() {
            node.extensions.insert(
                "mathml.annotation".to_string(),
                serde_json::Value::Array(annotations),
            );
        }
        Ok(node)
    }

    fn convert_mstyle(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(
            element,
            &[
                "displaystyle",
                "scriptlevel",
                "mathcolor",
                "mathbackground",
                "mathvariant",
            ],
            path,
        )?;
        let mut nodes = self.convert_single_or_row(element, path)?;
        if let Some(background) = element.attr("mathbackground") {
            let color = parse_color(background, &format!("{path}/@mathbackground"))?;
            nodes = self.node(
                NodeKind::Frame {
                    body: Box::new(nodes),
                    background: Some(color),
                    padding: Some(0.12),
                    border: false,
                },
                element.span,
            );
        }
        if let Some(color) = element.attr("mathcolor") {
            let color = parse_color(color, &format!("{path}/@mathcolor"))?;
            nodes = self.node(
                NodeKind::Color {
                    color,
                    body: Box::new(nodes),
                },
                element.span,
            );
        }
        if element.attr("displaystyle").is_some() || element.attr("scriptlevel").is_some() {
            let display = parse_bool_attr(element, "displaystyle", path)?.unwrap_or(false);
            let script_level = element
                .attr("scriptlevel")
                .map(|value| parse_script_level(value, &format!("{path}/@scriptlevel")))
                .transpose()?
                .unwrap_or(0);
            nodes = self.node(
                NodeKind::SizeMode {
                    body: Box::new(nodes),
                    display,
                    script_level,
                    cramped: false,
                },
                element.span,
            );
        }
        if let Some(variant) = element.attr("mathvariant") {
            let variant = parse_variant(variant, &format!("{path}/@mathvariant"))?;
            nodes = self.node(
                NodeKind::Style {
                    body: Box::new(nodes),
                    variant,
                },
                element.span,
            );
        }
        Ok(nodes)
    }

    fn convert_mphantom(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &[], path)?;
        let body = self.convert_single_or_row(element, path)?;
        Ok(self.node(
            NodeKind::Phantom {
                body: Box::new(body),
                mode: PhantomMode::Full,
            },
            element.span,
        ))
    }

    fn convert_mpadded(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["height", "depth", "width", "mathcolor"], path)?;
        let body = self.convert_single_or_row(element, path)?;
        let height = element.attr("height");
        let depth = element.attr("depth");
        if height.is_none() && depth.is_none() && element.attr("width").is_none() {
            return Ok(body);
        }
        if element.attr("width").is_some() {
            let span = element.span;
            self.loss(
                LossKind::DroppedAttribute,
                "dropped_attribute",
                "mpadded width is not represented in Math IR",
                span,
                &format!("{path}/@width"),
            );
        }
        let mode = match (height == Some("0"), depth == Some("0")) {
            (true, true) => SmashMode::Both,
            (true, false) => SmashMode::Top,
            (false, true) => SmashMode::Bottom,
            (false, false) => return Ok(body),
        };
        Ok(self.node(
            NodeKind::Smash {
                body: Box::new(body),
                mode,
            },
            element.span,
        ))
    }

    fn convert_menclose(&mut self, element: &Element, path: &str) -> Result<IrNode, InputError> {
        self.check_attrs(element, &["notation"], path)?;
        let body = self.convert_single_or_row(element, path)?;
        let notation = element.attr("notation").unwrap_or("box");
        let mut boxed = false;
        let mut up = false;
        let mut down = false;
        for token in notation.split_whitespace() {
            match token {
                "box" => boxed = true,
                "updiagonalstrike" => up = true,
                "downdiagonalstrike" => down = true,
                "updowndiagonalstrike" => {
                    up = true;
                    down = true;
                }
                other => {
                    return Err(InputError::new(
                        "mathml_unknown_notation",
                        format!("unknown menclose notation {other:?}"),
                    )
                    .with_span(element.span)
                    .with_path(format!("{path}/@notation")));
                }
            }
        }
        let kind = match (up, down) {
            (true, true) => Some(mathwright_ir::StrikeKind::Cross),
            (true, false) => Some(mathwright_ir::StrikeKind::Reverse),
            (false, true) => Some(mathwright_ir::StrikeKind::Single),
            (false, false) => None,
        };
        let body = if let Some(kind) = kind {
            self.node(
                NodeKind::Strike {
                    body: Box::new(body),
                    kind,
                    length_percent: None,
                    length_em: None,
                    inverted: false,
                    cross: false,
                    angle: None,
                    stroke_width: None,
                    stroke_color: None,
                },
                element.span,
            )
        } else {
            body
        };
        if boxed || kind.is_none() {
            Ok(self.node(
                NodeKind::Frame {
                    body: Box::new(body),
                    background: None,
                    padding: None,
                    border: true,
                },
                element.span,
            ))
        } else {
            Ok(body)
        }
    }

    fn try_fenced(&mut self, element: &Element, path: &str) -> Result<Option<IrNode>, InputError> {
        let first = element.children.first().and_then(XmlNode::as_element);
        let (Some(first), Some(last)) =
            (first, element.children.last().and_then(XmlNode::as_element))
        else {
            return Ok(None);
        };
        if element.children.len() == 2
            && first.name == "mo"
            && is_fence(first)
            && last.name == "mtable"
            && first.text_content()?.trim() == "{"
        {
            let inner_node = self.convert_element(last, &format!("{path}/mtable(1)"))?;
            if let NodeKind::Grid { rows, .. } = inner_node.kind {
                return Ok(Some(self.node(
                    NodeKind::Grid {
                        kind: GridKind::Cases { display: false },
                        columns: Vec::new(),
                        rows,
                        augment: None,
                        row_gap: None,
                        column_gap: None,
                        reverse: false,
                    },
                    element.span,
                )));
            }
        }
        if element.children.len() < 2
            || first.name != "mo"
            || last.name != "mo"
            || !is_fence(first)
            || !is_fence(last)
        {
            return Ok(None);
        }
        let left = first.text_content()?.trim().chars().next();
        let right = last.text_content()?.trim().chars().next();
        let middle = &element.children[1..element.children.len() - 1];
        if middle.len() == 1
            && let XmlNode::Element(inner) = &middle[0]
            && inner.name == "mtable"
        {
            let inner_node = self.convert_element(inner, &format!("{path}/mtable(1)"))?;
            if let NodeKind::Grid {
                kind: _,
                columns,
                rows,
                ..
            } = inner_node.kind
            {
                let kind = match (left, right) {
                    (Some('{'), None) => GridKind::Cases { display: false },
                    (left, right) => GridKind::Matrix { left, right },
                };
                let columns = if matches!(kind, GridKind::Matrix { .. }) {
                    Vec::new()
                } else {
                    columns
                };
                return Ok(Some(self.node(
                    NodeKind::Grid {
                        kind,
                        columns,
                        rows,
                        augment: None,
                        row_gap: None,
                        column_gap: None,
                        reverse: false,
                    },
                    element.span,
                )));
            }
        }
        if middle.len() == 1
            && let XmlNode::Element(inner) = &middle[0]
            && inner.name == "mfrac"
        {
            let body = self.convert_element(inner, &format!("{path}/mfrac(1)"))?;
            if let NodeKind::Fraction {
                numerator,
                denominator,
                bar: false,
                thickness: None,
                forced_display: None,
                ..
            } = body.kind
            {
                return Ok(Some(self.node(
                    NodeKind::Fraction {
                        numerator,
                        denominator,
                        bar: false,
                        thickness: None,
                        left,
                        right,
                        forced_display: None,
                    },
                    element.span,
                )));
            }
        }
        let mut segments: Vec<(Option<char>, Vec<IrNode>)> = vec![(None, Vec::new())];
        for (index, child) in element.children[1..element.children.len() - 1]
            .iter()
            .enumerate()
        {
            if let XmlNode::Element(child) = child {
                if is_middle_fence(child)
                    && let Some(glyph) = child.text_content()?.trim().chars().next()
                    && child.text_content()?.trim().chars().count() == 1
                {
                    segments.push((Some(glyph), Vec::new()));
                    continue;
                }
                let node = self.convert_element(child, &format!("{path}/child({index})"))?;
                if let Some((_, children)) = segments.last_mut() {
                    children.push(node);
                }
            }
        }
        let mut iter = segments.into_iter();
        let first = iter.next().unwrap_or((None, Vec::new()));
        let body = self.node(NodeKind::Row { children: first.1 }, element.span);
        let mut middle = Vec::new();
        for (delimiter, children) in iter {
            let segment = self.node(NodeKind::Row { children }, element.span);
            middle.push(mathwright_ir::FencedMiddle {
                delimiter: DelimiterSpec::auto(delimiter),
                body: Box::new(segment),
            });
        }
        Ok(Some(self.node(
            NodeKind::Fenced {
                left: DelimiterSpec::auto(left),
                body: Box::new(body),
                right: DelimiterSpec::auto(right),
                middle,
            },
            element.span,
        )))
    }

    fn convert_child(
        &mut self,
        element: &Element,
        index: usize,
        path: &str,
    ) -> Result<IrNode, InputError> {
        let Some(child) = element.children.get(index) else {
            let child_path = format!("{path}/{}({index})", element.name);
            return Err(
                InputError::new("mathml_invalid_content", "missing child element")
                    .with_span(element.span)
                    .with_path(child_path),
            );
        };
        let child_path = match child {
            XmlNode::Element(child) => format!("{path}/{}({index})", child.name),
            XmlNode::Text { .. } => format!("{path}/text({index})"),
        };
        match child {
            XmlNode::Element(child) => self.convert_element(child, &child_path),
            XmlNode::Text { text, .. } => Err(InputError::new(
                "mathml_invalid_content",
                format!("unexpected text {text:?}"),
            )
            .with_span(child_span(child))
            .with_path(child_path)),
        }
    }

    fn convert_single_or_row(
        &mut self,
        element: &Element,
        path: &str,
    ) -> Result<IrNode, InputError> {
        let children = self.convert_children(element, path)?;
        match children.len() {
            0 => Ok(self.node(
                NodeKind::Row {
                    children: Vec::new(),
                },
                element.span,
            )),
            1 => {
                let mut iter = children.into_iter();
                Ok(iter.next().unwrap_or_else(|| {
                    self.node(
                        NodeKind::Row {
                            children: Vec::new(),
                        },
                        element.span,
                    )
                }))
            }
            _ => Ok(self.node(NodeKind::Row { children }, element.span)),
        }
    }

    fn wrap_row(&mut self, node: IrNode, span: SourceSpan) -> IrNode {
        if matches!(node.kind, NodeKind::Row { .. }) {
            node
        } else {
            self.node(
                NodeKind::Row {
                    children: vec![node],
                },
                span,
            )
        }
    }

    fn expect_children(
        &self,
        element: &Element,
        expected: usize,
        name: &str,
        path: &str,
    ) -> Result<(), InputError> {
        let actual = element
            .children
            .iter()
            .filter(|child| match child {
                XmlNode::Element(_) => true,
                XmlNode::Text { text, .. } => !text.trim().is_empty(),
            })
            .count();
        if actual != expected {
            return Err(InputError::new(
                "mathml_invalid_content",
                format!("<{name}> expects {expected} children, found {actual}"),
            )
            .with_span(element.span)
            .with_path(path));
        }
        Ok(())
    }

    fn check_attrs(
        &self,
        element: &Element,
        allowed: &[&str],
        path: &str,
    ) -> Result<(), InputError> {
        for name in element.attrs.keys() {
            if name == "xmlns" {
                continue;
            }
            if !allowed.contains(&name.as_str()) {
                return Err(InputError::new(
                    "mathml_unknown_attribute",
                    format!("unknown attribute {name:?} on <{}>", element.name),
                )
                .with_span(element.span)
                .with_path(format!("{path}/@{name}")));
            }
        }
        Ok(())
    }
}

fn child_span(child: &XmlNode) -> SourceSpan {
    match child {
        XmlNode::Text { span, .. } => *span,
        XmlNode::Element(element) => element.span,
    }
}

fn is_fence(element: &Element) -> bool {
    element.name == "mo"
        && (element.attr("fence") == Some("true") || element.attr("stretchy") == Some("true"))
}

fn is_middle_fence(element: &Element) -> bool {
    element.name == "mo"
        && element.attr("fence") == Some("true")
        && element.attr("stretchy") == Some("true")
}

fn parse_bool_attr(element: &Element, name: &str, path: &str) -> Result<Option<bool>, InputError> {
    match element.attr(name) {
        None => Ok(None),
        Some("true") => Ok(Some(true)),
        Some("false") => Ok(Some(false)),
        Some(other) => Err(InputError::new(
            "mathml_invalid_attribute",
            format!("attribute {name:?} expects true or false, got {other:?}"),
        )
        .with_span(element.span)
        .with_path(format!("{path}/@{name}"))),
    }
}

fn parse_variant(value: &str, path: &str) -> Result<MathVariant, InputError> {
    match value.trim() {
        "normal" => Ok(MathVariant::Normal),
        "italic" => Ok(MathVariant::Italic),
        "bold" => Ok(MathVariant::Bold),
        "bold-italic" => Ok(MathVariant::BoldItalic),
        "script" => Ok(MathVariant::Script),
        "bold-script" => Ok(MathVariant::BoldScript),
        "fraktur" => Ok(MathVariant::Fraktur),
        "bold-fraktur" => Ok(MathVariant::BoldFraktur),
        "double-struck" => Ok(MathVariant::DoubleStruck),
        "sans-serif" => Ok(MathVariant::SansSerif),
        "sans-serif-bold" => Ok(MathVariant::SansSerifBold),
        "monospace" => Ok(MathVariant::Monospace),
        other => Err(InputError::new(
            "mathml_unsupported_variant",
            format!("unsupported mathvariant {other:?}"),
        )
        .with_path(path)),
    }
}

fn parse_script_level(value: &str, path: &str) -> Result<u8, InputError> {
    let parsed: i32 = value.trim().parse().map_err(|_| {
        InputError::new(
            "mathml_invalid_attribute",
            format!("invalid scriptlevel {value:?}"),
        )
        .with_path(path)
    })?;
    if !(0..=2).contains(&parsed) {
        return Err(InputError::new(
            "mathml_invalid_attribute",
            format!("scriptlevel {parsed} is outside 0..=2"),
        )
        .with_path(path));
    }
    Ok(parsed as u8)
}

fn parse_length_number(text: &str, path: &str) -> Result<f64, InputError> {
    let trimmed = text.trim();
    let number = trimmed.strip_suffix("em").unwrap_or(trimmed);
    number.parse::<f64>().map_err(|_| {
        InputError::new(
            "mathml_invalid_attribute",
            format!("invalid length {text:?}"),
        )
        .with_path(path)
    })
}

fn parse_em(text: &str, path: &str) -> Result<f64, InputError> {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_suffix("em") {
        rest.parse::<f64>().map_err(|_| {
            InputError::new(
                "mathml_invalid_attribute",
                format!("invalid length {text:?}"),
            )
            .with_path(path)
        })
    } else {
        trimmed.parse::<f64>().map_err(|_| {
            InputError::new(
                "mathml_unsupported_unit",
                format!("unsupported length {text:?}"),
            )
            .with_path(path)
        })
    }
}

fn parse_color(text: &str, path: &str) -> Result<IrColor, InputError> {
    let trimmed = text.trim();
    if trimmed.starts_with('#') {
        IrColor::parse_hex(trimmed).ok_or_else(|| {
            InputError::new(
                "mathml_invalid_attribute",
                format!("invalid color {text:?}"),
            )
            .with_path(path)
        })
    } else {
        match trimmed.to_ascii_lowercase().as_str() {
            "black" => Ok(IrColor::rgb(0x00, 0x00, 0x00)),
            "white" => Ok(IrColor::rgb(0xFF, 0xFF, 0xFF)),
            "red" => Ok(IrColor::rgb(0xFF, 0x00, 0x00)),
            "green" => Ok(IrColor::rgb(0x00, 0x80, 0x00)),
            "blue" => Ok(IrColor::rgb(0x00, 0x00, 0xFF)),
            "transparent" => Ok(IrColor::rgba(0, 0, 0, 0)),
            _ => Err(InputError::new(
                "mathml_invalid_attribute",
                format!("unsupported color {text:?}"),
            )
            .with_path(path)),
        }
    }
}

fn parse_alignments(text: &str, path: &str) -> Result<Vec<Alignment>, InputError> {
    text.split_whitespace()
        .map(|item| match item {
            "left" => Ok(Alignment::Left),
            "center" => Ok(Alignment::Center),
            "right" => Ok(Alignment::Right),
            other => Err(InputError::new(
                "mathml_invalid_attribute",
                format!("invalid columnalign value {other:?}"),
            )
            .with_path(path)),
        })
        .collect()
}

fn apply_color(node: &mut IrNode, color: IrColor) {
    node.presentation.color = Some(color);
    node.extensions.insert(
        "mathml.color".to_string(),
        serde_json::json!([color.r, color.g, color.b, color.a]),
    );
}

fn accent_from_node(node: &IrNode, over: bool) -> Option<AccentSpec> {
    let symbol = match &node.kind {
        NodeKind::Operator { symbol, .. } => symbol.chars().next()?,
        NodeKind::Delimiter { glyph, .. } => *glyph,
        NodeKind::Identifier { text, .. } => text.chars().next()?,
        _ => return None,
    };
    let combining = match symbol {
        '^' => Some('\u{0302}'),
        '~' => Some('\u{0303}'),
        '´' | ',' => Some('\u{0301}'),
        '`' => Some('\u{0300}'),
        '˘' => Some('\u{0306}'),
        'ˇ' => Some('\u{030C}'),
        '∘' => Some('\u{030A}'),
        other if ('\u{0300}'..='\u{036F}').contains(&other) => Some(other),
        _ => None,
    };
    if let Some(combining) = combining {
        return Some(if over {
            AccentSpec::Above(combining)
        } else {
            AccentSpec::Below(combining)
        });
    }
    Some(match (symbol, over) {
        ('→', true) | ('\u{20D7}', true) => AccentSpec::ArrowAbove,
        ('¯', true) | ('\u{203E}', true) => AccentSpec::Overline,
        ('_', false) => AccentSpec::Underline,
        ('˙', true) => AccentSpec::Dots { count: 1 },
        ('¨', true) => AccentSpec::Dots { count: 2 },
        ('⃛', true) => AccentSpec::Dots { count: 3 },
        ('→', false) => AccentSpec::StretchBelow('→'),
        (other, true) => AccentSpec::Above(other),
        (other, false) => AccentSpec::Below(other),
    })
}

fn is_operator_node(node: &IrNode) -> bool {
    matches!(
        node.kind,
        NodeKind::LargeOperator { .. } | NodeKind::OperatorName { .. }
    )
}

fn base_role(node: &IrNode) -> MathRole {
    match &node.kind {
        NodeKind::Operator { role, .. } | NodeKind::Delimiter { role, .. } => *role,
        NodeKind::LargeOperator { .. } | NodeKind::OperatorName { .. } => MathRole::Operator,
        _ => MathRole::Ordinary,
    }
}

fn is_limit_operator(name: &str) -> bool {
    matches!(
        name,
        "lim" | "limsup" | "liminf" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "ker"
    )
}

fn role_for_char(ch: char) -> MathRole {
    const REL: &str = "=<>≤≥≈≠≡∼≃≅∝≪≫→←↔⇒⇐⇔⟶⟵⟷⟸⟹⟺↦∈∉∋⊂⊆⊃⊇⊊⊋∣∥⊥⊢⊨";
    match ch {
        '+' | '-' | '−' | '±' | '∓' | '×' | '÷' | '·' | '∗' | '⋆' | '∘' | '∪' | '∩' | '∧' | '∨'
        | '⊕' | '⊗' | '∖' => MathRole::Binary,
        ',' | ';' | ':' => MathRole::Punctuation,
        '(' | '[' | '{' | '⟨' | '⌊' | '⌈' => MathRole::Opening,
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' => MathRole::Closing,
        _ if REL.contains(ch) => MathRole::Relation,
        _ => MathRole::Ordinary,
    }
}
