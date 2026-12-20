//! Office Math Markup Language (OMML) input frontend.
//!
//! The frontend parses one standalone OMML XML fragment with an `m:oMath` or `m:oMathPara` root
//! in the OOXML Math namespace and lowers it into canonical Math IR.

use std::collections::BTreeMap;

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, GridKind, IrNode, LimitsPlacement,
    MathIrDocument, MathRole, MathVariant, NodeId, NodeKind, PhantomMode, SourceMapEntry,
    SourceSpan, TextStyle,
};

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, LossKind, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the supported OMML subset.
pub const OMML_INPUT_VERSION: &str = "omml-subset/1";

/// OOXML Math namespace URI.
pub const OMML_NAMESPACE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";

const SUPPORTED: &[&str] = &[
    "m:oMath and m:oMathPara roots with m:e and argument containers",
    "runs m:r, m:t and m:rPr with sty, nor, lit and scr",
    "fractions m:f with bar, skw, lin and noBar types",
    "scripts m:sSup, m:sSub, m:sSubSup and m:sPre with alnScr",
    "radicals m:rad with m:deg and m:degHide",
    "delimiters m:d with begChr, endChr, sepChr and grow",
    "n-ary operators m:nary with chr, limLoc, subHide, supHide and grow",
    "functions and limits m:func, m:fName, m:limLow, m:limUpp and m:argPr",
    "accents, bars and group characters m:acc, m:bar and m:groupChr",
    "boxes and phantoms m:box, m:borderBox and m:phant",
    "matrices m:m, m:mr and equation arrays m:eqArr",
    "declarative XML only with no code execution, macros or external references",
];

const UNSUPPORTED: &[&str] = &[
    "DOCX, PPTX and XLSX containers and zip packages",
    "WordprocessingML document wrappers, paragraphs, tables and styles",
    "DTD, internal or external entities, XInclude and network access",
    "unknown OMML elements and structural combinations",
    "groupChr symbols outside supported braces and brackets",
    "borderBox strike variants",
    "unsupported alignment breaks and split equations",
];

const LOSS_CODES: &[&str] = &[
    "dropped_visual_property",
    "approximated_style",
    "dropped_document_hint",
];

/// OMML subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct OmmlFrontend;

impl OmmlFrontend {
    /// Parses OMML XML text into canonical Math IR.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(text.len()).map_err(|error| {
            attach_omml_limit(
                error,
                SourceSpan {
                    start: 0,
                    end: text.len(),
                },
            )
        })?;
        if let Some((offset, ch)) = text.char_indices().find(|(_, ch)| !is_xml_char(*ch)) {
            return Err(InputError::new(
                "omml_syntax",
                format!("invalid XML character U+{:04X}", u32::from(ch)),
            )
            .with_span(SourceSpan {
                start: offset,
                end: offset + ch.len_utf8(),
            })
            .with_format(InputFormat::Omml));
        }
        let mut parser = XmlParser::new(text, limits);
        let root = parser
            .parse_root()
            .map_err(|error| error.with_format(InputFormat::Omml))?;
        let root_path = format!("/{}", root.local);
        if root.namespace.as_deref() != Some(OMML_NAMESPACE) {
            return Err(InputError::new(
                "omml_unsupported",
                format!(
                    "unsupported root namespace {:?}; expected {OMML_NAMESPACE}",
                    root.namespace.as_deref().unwrap_or("")
                ),
            )
            .with_span(root.span)
            .with_path(root_path)
            .with_format(InputFormat::Omml));
        }
        if root.local != "oMath" && root.local != "oMathPara" {
            return Err(InputError::new(
                "omml_invalid_structure",
                format!(
                    "expected oMath or oMathPara root element, found <{}>",
                    root.local
                ),
            )
            .with_span(root.span)
            .with_path(root_path)
            .with_format(InputFormat::Omml));
        }
        let mut converter = Converter {
            next_id: 0,
            losses: Vec::new(),
            limits,
        };
        let (expression, display) = converter
            .convert_root(&root)
            .map_err(|error| error.with_format(InputFormat::Omml))?;
        let display = display || options.display;
        let mut document = MathIrDocument::new(expression)
            .with_input_format(InputFormat::Omml.as_str())
            .with_display(display);
        document.diagnostics = converter
            .losses
            .iter()
            .map(|loss| loss.to_diagnostic(InputFormat::Omml))
            .collect();
        document.source_map.push(SourceMapEntry {
            node_id: document.expression.id,
            span: root.span,
            input_format: Some(InputFormat::Omml.as_str().to_string()),
        });
        validate_ir_limits(&document, limits)
            .map_err(|error| attach_omml_limit(error, root.span))?;
        document.validate().map_err(|error| {
            InputError::new("omml_ir_invalid", error.message())
                .with_span(root.span)
                .with_format(InputFormat::Omml)
        })?;
        let losses = converter.losses;
        Ok(ParsedInput::from_document(
            InputFormat::Omml,
            document,
            losses,
        ))
    }
}

impl Frontend for OmmlFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::Omml
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::Omml,
            versions: &[OMML_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown OMML elements return omml_unsupported; unknown visual attributes and properties are reported as dropped_visual_property or dropped_document_hint losses",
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
            .with_format(InputFormat::Omml)
        })?;
        Self::parse_text(text, options, limits)
    }
}

fn attach_omml_limit(mut error: InputError, span: SourceSpan) -> InputError {
    error = error.with_format(InputFormat::Omml);
    if error.span.is_none() {
        error = error.with_span(span);
    }
    if let Some(details) = error
        .details
        .as_mut()
        .and_then(serde_json::Value::as_object_mut)
    {
        details.insert("format".to_string(), serde_json::json!("omml"));
        details.insert("context".to_string(), serde_json::json!("omml"));
    }
    error
}

fn omml_limit_error(kind: InputLimitKind, limit: u64, actual: u64, span: SourceSpan) -> InputError {
    attach_omml_limit(InputError::limit_actual(kind, limit, actual), span)
}

/// Returns true when the XML fragment clearly starts with an OMML root in the OMML namespace.
pub(crate) fn looks_like_omml(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0usize;
    loop {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if text[at..].starts_with("<?") {
            let Some(end) = text[at..].find("?>") else {
                return false;
            };
            at += end + 2;
            continue;
        }
        if text[at..].starts_with("<!--") {
            let Some(end) = text[at..].find("-->") else {
                return false;
            };
            at += end + 3;
            continue;
        }
        break;
    }
    if !text[at..].starts_with('<') {
        return false;
    }
    at += 1;
    let name_start = at;
    while at < bytes.len() && is_xml_name_char(bytes[at]) {
        at += 1;
    }
    if at == name_start {
        return false;
    }
    let qname = &text[name_start..at];
    let mut declarations: BTreeMap<String, String> = BTreeMap::new();
    loop {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if at >= bytes.len() {
            return false;
        }
        if bytes[at] == b'>' || bytes[at] == b'/' {
            break;
        }
        let attr_start = at;
        while at < bytes.len() && is_xml_name_char(bytes[at]) {
            at += 1;
        }
        if at == attr_start {
            return false;
        }
        let attr_name = &text[attr_start..at];
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if at >= bytes.len() || bytes[at] != b'=' {
            return false;
        }
        at += 1;
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if at >= bytes.len() || (bytes[at] != b'"' && bytes[at] != b'\'') {
            return false;
        }
        let quote = bytes[at];
        at += 1;
        let value_start = at;
        while at < bytes.len() && bytes[at] != quote {
            at += 1;
        }
        if at >= bytes.len() {
            return false;
        }
        let value = &text[value_start..at];
        at += 1;
        if attr_name == "xmlns" {
            declarations.insert(String::new(), value.to_string());
        } else if let Some(prefix) = attr_name.strip_prefix("xmlns:") {
            declarations.insert(prefix.to_string(), value.to_string());
        }
    }
    let (prefix, local) = match qname.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local),
        None => (None, qname),
    };
    if local != "oMath" && local != "oMathPara" {
        return false;
    }
    let namespace = match prefix {
        Some(prefix) => declarations.get(prefix),
        None => declarations.get(""),
    };
    namespace.map(String::as_str) == Some(OMML_NAMESPACE)
}

fn is_xml_name_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'-' | b'.')
}

#[derive(Clone, Debug)]
struct Attr {
    raw_name: String,
    local: String,
    namespace: Option<String>,
    value: String,
    span: SourceSpan,
}

#[derive(Clone, Debug)]
struct Element {
    local: String,
    namespace: Option<String>,
    attrs: BTreeMap<String, Attr>,
    children: Vec<XmlNode>,
    span: SourceSpan,
    preserve_space: bool,
}

impl Element {
    fn lookup_attr(&self, local: &str) -> Option<&Attr> {
        self.attrs.values().find(|attr| {
            attr.local == local
                && (attr.namespace.is_none() || attr.namespace.as_deref() == Some(OMML_NAMESPACE))
        })
    }
}

#[derive(Clone, Debug)]
enum XmlNode {
    Element(Element),
    Text { text: String, span: SourceSpan },
}

type NamespaceScope = BTreeMap<String, String>;

struct XmlParser<'a> {
    source: &'a str,
    at: usize,
    limits: &'a InputLimits,
    elements: u64,
    attributes: u64,
    text_nodes: u64,
}

impl<'a> XmlParser<'a> {
    fn new(source: &'a str, limits: &'a InputLimits) -> Self {
        Self {
            source,
            at: 0,
            limits,
            elements: 0,
            attributes: 0,
            text_nodes: 0,
        }
    }

    fn initial_scope() -> NamespaceScope {
        let mut scope = NamespaceScope::new();
        scope.insert("xml".to_string(), XML_NAMESPACE.to_string());
        scope
    }

    fn parse_root(&mut self) -> Result<Element, InputError> {
        self.skip_prolog()?;
        if self.at >= self.source.len() {
            return Err(self.error(
                "omml_syntax",
                "empty input; expected oMath or oMathPara",
                self.at,
            ));
        }
        if !self.rest().starts_with('<') {
            return Err(self.error("omml_syntax", "expected root element", self.at));
        }
        let scope = Self::initial_scope();
        let root = self.parse_element(0, &scope, false)?;
        self.skip_prolog()?;
        if self.at < self.source.len() {
            return Err(self.error(
                "omml_syntax",
                "unexpected trailing content after root element",
                self.at,
            ));
        }
        Ok(root)
    }

    fn skip_prolog(&mut self) -> Result<(), InputError> {
        loop {
            self.skip_whitespace();
            if self.rest().starts_with("<?") {
                let Some(end) = self.rest().find("?>") else {
                    return Err(self.error(
                        "omml_syntax",
                        "unterminated processing instruction",
                        self.at,
                    ));
                };
                self.at += end + 2;
                continue;
            }
            if self.rest().starts_with("<!--") {
                let Some(end) = self.rest().find("-->") else {
                    return Err(self.error("omml_syntax", "unterminated comment", self.at));
                };
                self.at += end + 3;
                continue;
            }
            if self.rest().starts_with("<!DOCTYPE") || self.rest().starts_with("<!ENTITY") {
                let remaining = self.rest().len();
                let length = self.rest().find('>').map_or(remaining, |index| index + 1);
                let start = self.at;
                return Err(InputError::new(
                    "omml_unsupported",
                    "DTD and entity declarations are not supported",
                )
                .with_span(SourceSpan {
                    start,
                    end: start + length,
                })
                .with_format(InputFormat::Omml));
            }
            break;
        }
        Ok(())
    }

    fn parse_element(
        &mut self,
        depth: u64,
        parent_scope: &NamespaceScope,
        parent_preserve: bool,
    ) -> Result<Element, InputError> {
        if depth > self.limits.max_depth {
            return Err(self.limit_error(
                InputLimitKind::Depth,
                self.limits.max_depth,
                depth,
                SourceSpan {
                    start: self.at,
                    end: self.at,
                },
            ));
        }
        if !self.consume("<") {
            return Err(self.error("omml_syntax", "expected element start", self.at));
        }
        let start = self.at.saturating_sub(1);
        let qname = self.parse_name()?;
        self.elements += 1;
        if self.elements > self.limits.max_nodes {
            return Err(self.limit_error(
                InputLimitKind::Nodes,
                self.limits.max_nodes,
                self.elements,
                SourceSpan {
                    start,
                    end: self.at,
                },
            ));
        }
        let mut raw_attrs: Vec<(String, String, SourceSpan)> = Vec::new();
        let self_closing;
        loop {
            self.skip_whitespace();
            if self.rest().starts_with("/>") {
                self.at += 2;
                self_closing = true;
                break;
            }
            if self.consume(">") {
                self_closing = false;
                break;
            }
            let attr_start = self.at;
            let attr_name = self.parse_name()?;
            self.skip_whitespace();
            if !self.consume("=") {
                return Err(self.error(
                    "omml_syntax",
                    format!("attribute {attr_name:?} is missing '='"),
                    attr_start,
                ));
            }
            self.skip_whitespace();
            let value = self.parse_attribute_value()?;
            let attr_span = SourceSpan {
                start: attr_start,
                end: self.at,
            };
            if raw_attrs.iter().any(|(name, _, _)| name == &attr_name) {
                return Err(self.span_error(
                    "omml_syntax",
                    format!("duplicate attribute {attr_name:?}"),
                    attr_span,
                ));
            }
            raw_attrs.push((attr_name, value, attr_span));
        }
        let mut scope = parent_scope.clone();
        for (name, value, span) in &raw_attrs {
            if name == "xmlns" {
                if value.is_empty() {
                    scope.remove("");
                } else {
                    scope.insert(String::new(), value.clone());
                }
            } else if let Some(prefix) = name.strip_prefix("xmlns:") {
                if prefix.is_empty() {
                    return Err(self.span_error(
                        "omml_syntax",
                        "empty namespace prefix declaration",
                        *span,
                    ));
                }
                if value.is_empty() {
                    return Err(self.span_error(
                        "omml_syntax",
                        format!("namespace prefix {prefix:?} cannot be undeclared"),
                        *span,
                    ));
                }
                scope.insert(prefix.to_string(), value.clone());
            }
        }
        let (namespace, local) = resolve_qname(&qname, &scope).map_err(|message| {
            self.span_error(
                "omml_syntax",
                message,
                SourceSpan {
                    start,
                    end: start + qname.len() + 1,
                },
            )
        })?;
        let mut attrs = BTreeMap::new();
        for (name, value, span) in raw_attrs {
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            self.attributes += 1;
            if self.attributes > self.limits.max_nodes {
                return Err(self.limit_error(
                    InputLimitKind::Nodes,
                    self.limits.max_nodes,
                    self.attributes,
                    span,
                ));
            }
            let (attr_namespace, attr_local) = resolve_attr_qname(&name, &scope)
                .map_err(|message| self.span_error("omml_syntax", message, span))?;
            attrs.insert(
                name.clone(),
                Attr {
                    raw_name: name,
                    local: attr_local,
                    namespace: attr_namespace,
                    value,
                    span,
                },
            );
        }
        let mut preserve_space = parent_preserve;
        if let Some(space_attr) = attrs
            .values()
            .find(|attr| attr.namespace.as_deref() == Some(XML_NAMESPACE) && attr.local == "space")
        {
            preserve_space = match space_attr.value.trim() {
                "preserve" => true,
                "default" => false,
                other => {
                    return Err(InputError::new(
                        "omml_invalid_property",
                        format!("invalid xml:space value {other:?}"),
                    )
                    .with_span(space_attr.span)
                    .with_path(format!("/{local}/@xml:space"))
                    .with_format(InputFormat::Omml));
                }
            };
        }
        if self_closing {
            return Ok(Element {
                local,
                namespace,
                attrs,
                children: Vec::new(),
                span: SourceSpan {
                    start,
                    end: self.at,
                },
                preserve_space,
            });
        }
        let mut children = Vec::new();
        loop {
            if self.at >= self.source.len() {
                return Err(self.span_error(
                    "omml_syntax",
                    format!("unterminated <{qname}> element"),
                    SourceSpan {
                        start,
                        end: self.at,
                    },
                ));
            }
            if self.rest().starts_with("</") {
                self.at += 2;
                let close_start = self.at;
                let close = self.parse_name()?;
                self.skip_whitespace();
                if !self.consume(">") {
                    return Err(self.error("omml_syntax", "unterminated closing tag", self.at));
                }
                if close != qname {
                    return Err(self.error(
                        "omml_syntax",
                        format!("closing tag </{close}> does not match <{qname}>"),
                        close_start,
                    ));
                }
                return Ok(Element {
                    local,
                    namespace,
                    attrs,
                    children,
                    span: SourceSpan {
                        start,
                        end: self.at,
                    },
                    preserve_space,
                });
            }
            if self.rest().starts_with("<!--") {
                let Some(end) = self.rest().find("-->") else {
                    return Err(self.error("omml_syntax", "unterminated comment", self.at));
                };
                self.at += end + 3;
                continue;
            }
            if self.rest().starts_with("<?") {
                let Some(end) = self.rest().find("?>") else {
                    return Err(self.error(
                        "omml_syntax",
                        "unterminated processing instruction",
                        self.at,
                    ));
                };
                self.at += end + 2;
                continue;
            }
            if self.rest().starts_with("<![CDATA[") {
                let content_start = self.at + 9;
                let Some(end) = self.source[content_start..].find("]]>") else {
                    return Err(self.error("omml_syntax", "unterminated CDATA", self.at));
                };
                let end = content_start + end;
                self.text_nodes += 1;
                if self.text_nodes > self.limits.max_nodes {
                    return Err(self.limit_error(
                        InputLimitKind::Nodes,
                        self.limits.max_nodes,
                        self.text_nodes,
                        SourceSpan {
                            start: self.at,
                            end: end + 3,
                        },
                    ));
                }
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
            if self.rest().starts_with("<!") {
                let start_decl = self.at;
                let length = self
                    .rest()
                    .find('>')
                    .map_or(self.rest().len(), |index| index + 1);
                return Err(InputError::new(
                    "omml_unsupported",
                    "XML declarations and entities are not supported",
                )
                .with_span(SourceSpan {
                    start: start_decl,
                    end: start_decl + length,
                })
                .with_format(InputFormat::Omml));
            }
            if self.rest().starts_with('<') {
                let child = self.parse_element(depth + 1, &scope, preserve_space)?;
                children.push(XmlNode::Element(child));
                continue;
            }
            let text_start = self.at;
            let Some(tag) = self.rest().find('<') else {
                return Err(self.span_error(
                    "omml_syntax",
                    format!("unterminated <{qname}> element"),
                    SourceSpan {
                        start,
                        end: self.at,
                    },
                ));
            };
            let text_end = text_start + tag;
            let raw = &self.source[text_start..text_end];
            let decoded = decode_entities(raw, text_start)?;
            self.text_nodes += 1;
            if self.text_nodes > self.limits.max_nodes {
                return Err(self.limit_error(
                    InputLimitKind::Nodes,
                    self.limits.max_nodes,
                    self.text_nodes,
                    SourceSpan {
                        start: text_start,
                        end: text_end,
                    },
                ));
            }
            children.push(XmlNode::Text {
                text: decoded,
                span: SourceSpan {
                    start: text_start,
                    end: text_end,
                },
            });
            self.at = text_end;
        }
    }

    fn parse_name(&mut self) -> Result<String, InputError> {
        let start = self.at;
        while let Some(ch) = self.rest().chars().next() {
            let valid = if self.at == start {
                ch.is_alphabetic() || ch == '_' || ch == ':'
            } else {
                ch.is_alphanumeric() || matches!(ch, ':' | '_' | '-' | '.')
            };
            if valid {
                self.at += ch.len_utf8();
            } else {
                break;
            }
        }
        if self.at == start {
            return Err(self.error("omml_syntax", "expected XML name", self.at));
        }
        Ok(self.source[start..self.at].to_string())
    }

    fn parse_attribute_value(&mut self) -> Result<String, InputError> {
        let Some(quote) = self.rest().chars().next() else {
            return Err(self.error("omml_syntax", "missing attribute value", self.at));
        };
        if quote != '"' && quote != '\'' {
            return Err(self.error("omml_syntax", "attribute values must be quoted", self.at));
        }
        self.at += 1;
        let start = self.at;
        let Some(end) = self.rest().find(quote) else {
            return Err(self.error("omml_syntax", "unterminated attribute value", start));
        };
        let raw = &self.source[start..start + end];
        if raw.contains('<') {
            return Err(self.error(
                "omml_syntax",
                "raw '<' is not allowed in attribute values; use '&lt;'",
                start + raw.find('<').unwrap_or(0),
            ));
        }
        let value = decode_entities(raw, start)?;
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
        self.span_error(
            code,
            message,
            SourceSpan {
                start: offset.min(self.source.len()),
                end: offset.min(self.source.len()),
            },
        )
    }

    fn span_error(&self, code: &str, message: impl Into<String>, span: SourceSpan) -> InputError {
        InputError::new(code, message)
            .with_span(span)
            .with_format(InputFormat::Omml)
    }

    fn limit_error(
        &self,
        kind: InputLimitKind,
        limit: u64,
        actual: u64,
        span: SourceSpan,
    ) -> InputError {
        omml_limit_error(kind, limit, actual, span)
    }
}

fn resolve_qname(qname: &str, scope: &NamespaceScope) -> Result<(Option<String>, String), String> {
    if let Some((prefix, local)) = qname.split_once(':') {
        if prefix.is_empty() || local.is_empty() || local.contains(':') {
            return Err(format!("invalid qualified name {qname:?}"));
        }
        let Some(namespace) = scope.get(prefix) else {
            return Err(format!("undeclared namespace prefix {prefix:?}"));
        };
        Ok((Some(namespace.clone()), local.to_string()))
    } else {
        Ok((scope.get("").cloned(), qname.to_string()))
    }
}

fn resolve_attr_qname(
    qname: &str,
    scope: &NamespaceScope,
) -> Result<(Option<String>, String), String> {
    if let Some((prefix, local)) = qname.split_once(':') {
        if prefix.is_empty() || local.is_empty() || local.contains(':') {
            return Err(format!("invalid attribute name {qname:?}"));
        }
        let Some(namespace) = scope.get(prefix) else {
            return Err(format!("undeclared namespace prefix {prefix:?}"));
        };
        Ok((Some(namespace.clone()), local.to_string()))
    } else {
        Ok((None, qname.to_string()))
    }
}

fn is_xml_char(ch: char) -> bool {
    matches!(ch, '\u{9}' | '\u{A}' | '\u{D}')
        || ('\u{20}'..='\u{D7FF}').contains(&ch)
        || ('\u{E000}'..='\u{FFFD}').contains(&ch)
        || ('\u{10000}'..='\u{10FFFF}').contains(&ch)
}

fn decode_entities(raw: &str, base: usize) -> Result<String, InputError> {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut at = 0usize;
    while at < bytes.len() {
        if bytes[at] != b'&' {
            let ch = raw[at..].chars().next().unwrap_or('\0');
            if !is_xml_char(ch) {
                return Err(InputError::new(
                    "omml_syntax",
                    format!("invalid XML character U+{:04X}", u32::from(ch)),
                )
                .with_span(SourceSpan {
                    start: base + at,
                    end: base + at + ch.len_utf8(),
                })
                .with_format(InputFormat::Omml));
            }
            out.push(ch);
            at += ch.len_utf8();
            continue;
        }
        let Some(semi) = raw[at..].find(';') else {
            return Err(InputError::new("omml_syntax", "unterminated XML entity")
                .with_span(SourceSpan {
                    start: base + at,
                    end: base + bytes.len(),
                })
                .with_format(InputFormat::Omml));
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
                    .ok_or_else(|| unknown_entity(entity, base + at, base + at + semi + 1))?
            }
            other if other.starts_with('#') => other[1..]
                .parse::<u32>()
                .ok()
                .and_then(char::from_u32)
                .ok_or_else(|| unknown_entity(entity, base + at, base + at + semi + 1))?,
            _ => return Err(unknown_entity(entity, base + at, base + at + semi + 1)),
        };
        if !is_xml_char(decoded) {
            return Err(InputError::new(
                "omml_syntax",
                format!("character reference &{entity}; is not a valid XML character"),
            )
            .with_span(SourceSpan {
                start: base + at,
                end: base + at + semi + 1,
            })
            .with_format(InputFormat::Omml));
        }
        out.push(decoded);
        at += semi + 1;
    }
    Ok(out)
}

fn unknown_entity(entity: &str, start: usize, end: usize) -> InputError {
    InputError::new(
        "omml_syntax",
        format!("unknown or invalid XML entity &{entity};"),
    )
    .with_span(SourceSpan { start, end })
    .with_format(InputFormat::Omml)
}

type ElementRef<'a> = (usize, &'a Element);
type PropAndArgs<'a> = (Option<ElementRef<'a>>, Vec<ElementRef<'a>>);

struct Converter<'a> {
    next_id: NodeId,
    losses: Vec<Loss>,
    limits: &'a InputLimits,
}

#[derive(Clone, Copy, Debug, Default)]
struct RunStyle {
    bold: bool,
    italic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunScript {
    Roman,
    Script,
    Fraktur,
    DoubleStruck,
    SansSerif,
    Monospace,
}

#[derive(Clone, Debug)]
struct RunProps {
    literal: bool,
    normal_text: bool,
    style: RunStyle,
    script: Option<RunScript>,
    style_explicit: bool,
    variant: MathVariant,
    approximation: Option<(String, SourceSpan, String)>,
}

impl Default for RunProps {
    fn default() -> Self {
        Self {
            literal: false,
            normal_text: false,
            style: RunStyle::default(),
            script: None,
            style_explicit: false,
            variant: MathVariant::Normal,
            approximation: None,
        }
    }
}

impl<'a> Converter<'a> {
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

    fn dropped_visual(&mut self, message: impl Into<String>, span: SourceSpan, path: &str) {
        self.loss(
            LossKind::DroppedAttribute,
            "dropped_visual_property",
            message,
            span,
            path,
        );
    }

    fn document_hint(&mut self, message: impl Into<String>, span: SourceSpan, path: &str) {
        self.loss(
            LossKind::DroppedAttribute,
            "dropped_document_hint",
            message,
            span,
            path,
        );
    }

    fn approximated_style(&mut self, message: impl Into<String>, span: SourceSpan, path: &str) {
        self.loss(
            LossKind::ApproximatedHint,
            "approximated_style",
            message,
            span,
            path,
        );
    }

    fn invalid_structure(
        &self,
        span: SourceSpan,
        message: impl Into<String>,
        path: &str,
    ) -> InputError {
        InputError::new("omml_invalid_structure", message)
            .with_span(span)
            .with_path(path.to_string())
            .with_format(InputFormat::Omml)
    }

    fn invalid_property(
        &self,
        span: SourceSpan,
        message: impl Into<String>,
        path: &str,
    ) -> InputError {
        InputError::new("omml_invalid_property", message)
            .with_span(span)
            .with_path(path.to_string())
            .with_format(InputFormat::Omml)
    }

    fn unsupported(
        &self,
        span: SourceSpan,
        message: impl Into<String>,
        path: &str,
        details: Option<serde_json::Value>,
    ) -> InputError {
        let mut error = InputError::new("omml_unsupported", message)
            .with_span(span)
            .with_path(path.to_string())
            .with_format(InputFormat::Omml);
        if let Some(details) = details {
            error = error.with_details(details);
        }
        error
    }

    fn unsupported_element(&self, element: &Element, path: &str) -> InputError {
        self.unsupported(
            element.span,
            format!("unsupported OMML element <{}>", element.local),
            path,
            Some(serde_json::json!({ "element": element.local })),
        )
    }

    fn ensure_omml(&self, element: &Element, path: &str) -> Result<(), InputError> {
        if element.namespace.as_deref() == Some(OMML_NAMESPACE) {
            return Ok(());
        }
        Err(self.unsupported(
            element.span,
            format!(
                "element <{}> uses unsupported namespace {:?}",
                element.local,
                element.namespace.as_deref().unwrap_or("")
            ),
            path,
            Some(serde_json::json!({
                "element": element.local,
                "namespace": element.namespace,
            })),
        ))
    }

    fn check_depth(&self, depth: u64, span: SourceSpan) -> Result<(), InputError> {
        if depth > self.limits.max_depth {
            return Err(omml_limit_error(
                InputLimitKind::Depth,
                self.limits.max_depth,
                depth,
                span,
            ));
        }
        Ok(())
    }

    fn check_attrs(&mut self, element: &Element, path: &str) {
        for attr in element.attrs.values() {
            if attr.local == "space" && attr.namespace.as_deref() == Some(XML_NAMESPACE) {
                continue;
            }
            if attr.local == "val"
                && (attr.namespace.is_none() || attr.namespace.as_deref() == Some(OMML_NAMESPACE))
            {
                continue;
            }
            let attr_path = format!("{path}/@{}", attr.raw_name);
            let message = format!(
                "attribute {:?} on <{}> is not represented in Math IR",
                attr.raw_name, element.local
            );
            self.dropped_visual(message, attr.span, &attr_path);
        }
    }

    fn convert_root(&mut self, root: &Element) -> Result<(IrNode, bool), InputError> {
        self.ensure_omml(root, &format!("/{}", root.local))?;
        let path = format!("/{}", root.local);
        self.check_attrs(root, &path);
        self.check_depth(0, root.span)?;
        match root.local.as_str() {
            "oMath" => {
                let children = self.convert_content_children(root, &path, 0)?;
                let span = root.span;
                Ok((self.node(NodeKind::Row { children }, span), false))
            }
            "oMathPara" => {
                let (children, display) = self.convert_o_math_para(root, &path, 0)?;
                let span = root.span;
                Ok((self.node(NodeKind::Row { children }, span), display))
            }
            _ => Err(self.invalid_structure(
                root.span,
                format!(
                    "expected oMath or oMathPara root element, found <{}>",
                    root.local
                ),
                &path,
            )),
        }
    }

    fn convert_o_math_para(
        &mut self,
        root: &Element,
        path: &str,
        depth: u64,
    ) -> Result<(Vec<IrNode>, bool), InputError> {
        let raw = self.significant_children(root, path)?;
        let mut iter = raw.into_iter().peekable();
        if let Some(&(idx, child)) = iter.peek()
            && child.local == "oMathParaPr"
        {
            let pr_path = format!("{path}/oMathParaPr({idx})");
            self.ensure_omml(child, &pr_path)?;
            for (local, prop, prop_path) in self.prop_children(child, &pr_path, depth + 1)? {
                match local {
                    "jc" => {
                        let value = self.property_string_attr(prop, &prop_path)?;
                        let trimmed = value.trim();
                        if !matches!(trimmed, "left" | "center" | "right" | "centerGroup") {
                            return Err(self.invalid_property(
                                prop.span,
                                format!("invalid paragraph justification {trimmed:?}"),
                                &prop_path,
                            ));
                        }
                        self.document_hint(
                            "paragraph justification hint is not represented in Math IR",
                            prop.span,
                            &prop_path,
                        );
                    }
                    "ctrlPr" => self.record_ctrl_pr(prop, &prop_path),
                    _ => return Err(self.unsupported_property(prop, &prop_path)),
                }
            }
            iter.next();
        }
        let mut children = Vec::new();
        let mut math_count = 0usize;
        let mut math_span = None;
        for (idx, child) in iter {
            let child_path = format!("{path}/{}({idx})", child.local);
            self.ensure_omml(child, &child_path)?;
            if child.local != "oMath" {
                return Err(self.invalid_structure(
                    child.span,
                    format!("<m:oMathPara> expects <m:oMath>, found <{}>", child.local),
                    &child_path,
                ));
            }
            self.check_attrs(child, &child_path);
            self.check_depth(depth + 1, child.span)?;
            math_count += 1;
            if math_span.is_none() {
                math_span = Some(child.span);
            }
            children.extend(self.convert_content_children(child, &child_path, depth + 1)?);
        }
        if math_count == 0 {
            return Err(self.invalid_structure(
                root.span,
                "<m:oMathPara> requires at least one <m:oMath>",
                path,
            ));
        }
        if math_count > 1 {
            let span = math_span.unwrap_or(root.span);
            self.document_hint(
                "multiple m:oMath elements in m:oMathPara merged into one row",
                span,
                path,
            );
        }
        Ok((children, true))
    }

    fn convert_element_node(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<Vec<IrNode>, InputError> {
        self.ensure_omml(element, path)?;
        self.check_attrs(element, path);
        self.check_depth(depth, element.span)?;
        if element.local == "r" {
            return self.convert_run(element, path, depth);
        }
        Ok(vec![self.convert_structural(element, path, depth)?])
    }

    fn convert_content_children(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<Vec<IrNode>, InputError> {
        let mut children = Vec::new();
        for (idx, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text { text, span } => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    return Err(self.invalid_structure(
                        *span,
                        format!(
                            "unexpected text {:?} inside <{}>",
                            text.trim(),
                            element.local
                        ),
                        &format!("{path}/text({idx})"),
                    ));
                }
                XmlNode::Element(child) => {
                    let child_path = format!("{path}/{}({idx})", child.local);
                    children.extend(self.convert_element_node(child, &child_path, depth + 1)?);
                }
            }
        }
        Ok(children)
    }

    fn convert_argument(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (children, span) = self.convert_argument_parts(element, path, depth)?;
        Ok(self.node(NodeKind::Row { children }, span))
    }

    fn convert_argument_parts(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<(Vec<IrNode>, SourceSpan), InputError> {
        self.ensure_omml(element, path)?;
        self.check_attrs(element, path);
        self.check_depth(depth, element.span)?;
        let mut children = Vec::new();
        let mut seen_arg_pr = false;
        let mut seen_content = false;
        let mut seen_ctrl_pr = false;
        for (idx, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text { text, span } => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    return Err(self.invalid_structure(
                        *span,
                        format!(
                            "unexpected text {:?} inside <{}>",
                            text.trim(),
                            element.local
                        ),
                        &format!("{path}/text({idx})"),
                    ));
                }
                XmlNode::Element(child) => {
                    let child_path = format!("{path}/{}({idx})", child.local);
                    if seen_ctrl_pr {
                        return Err(self.invalid_structure(
                            child.span,
                            "m:ctrlPr must be the last child of an argument container",
                            &child_path,
                        ));
                    }
                    if child.local == "argPr" && child.namespace.as_deref() == Some(OMML_NAMESPACE)
                    {
                        if seen_arg_pr || seen_content {
                            return Err(self.invalid_structure(
                                child.span,
                                "m:argPr must appear at most once at the start of an argument",
                                &child_path,
                            ));
                        }
                        seen_arg_pr = true;
                        self.parse_arg_pr(child, &child_path, depth + 1)?;
                        continue;
                    }
                    if child.local == "ctrlPr" && child.namespace.as_deref() == Some(OMML_NAMESPACE)
                    {
                        self.check_attrs(child, &child_path);
                        self.check_depth(depth + 1, child.span)?;
                        seen_ctrl_pr = true;
                        self.record_ctrl_pr(child, &child_path);
                        continue;
                    }
                    seen_content = true;
                    children.extend(self.convert_element_node(child, &child_path, depth + 1)?);
                }
            }
        }
        Ok((children, element.span))
    }

    fn parse_arg_pr(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<(), InputError> {
        for (local, child, child_path) in self.prop_children(element, path, depth)? {
            match local {
                "argSz" => self.record_visual_property(child, &child_path),
                "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                _ => return Err(self.unsupported_property(child, &child_path)),
            }
        }
        Ok(())
    }

    fn convert_run(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<Vec<IrNode>, InputError> {
        let mut props = RunProps::default();
        let mut saw_rpr = false;
        let mut text = String::new();
        let mut text_span: Option<SourceSpan> = None;
        let mut saw_text = false;
        for (idx, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text {
                    text: child_text,
                    span,
                } => {
                    if child_text.trim().is_empty() {
                        continue;
                    }
                    return Err(self.invalid_structure(
                        *span,
                        format!("unexpected text {:?} inside <m:r>", child_text.trim()),
                        &format!("{path}/text({idx})"),
                    ));
                }
                XmlNode::Element(child) => {
                    let child_path = format!("{path}/{}({idx})", child.local);
                    if child.namespace.as_deref() != Some(OMML_NAMESPACE) {
                        if child.local == "rPr" {
                            self.document_hint(
                                "Word run properties are not represented in Math IR",
                                child.span,
                                &child_path,
                            );
                            continue;
                        }
                        self.ensure_omml(child, &child_path)?;
                    }
                    match child.local.as_str() {
                        "rPr" => {
                            if saw_rpr || saw_text {
                                return Err(self.invalid_structure(
                                    child.span,
                                    "m:rPr must appear at most once before m:t",
                                    &child_path,
                                ));
                            }
                            saw_rpr = true;
                            props = self.parse_run_props(child, &child_path, depth + 1)?;
                        }
                        "t" => {
                            self.check_attrs(child, &child_path);
                            self.check_depth(depth + 1, child.span)?;
                            let raw = self.element_text(child, &child_path)?;
                            let normalized = normalize_text(&raw, child.preserve_space);
                            if normalized.is_empty() && !child.preserve_space {
                                saw_text = true;
                                continue;
                            }
                            text.push_str(&normalized);
                            saw_text = true;
                            text_span = Some(match text_span {
                                Some(span) => SourceSpan {
                                    start: span.start.min(child.span.start),
                                    end: span.end.max(child.span.end),
                                },
                                None => child.span,
                            });
                        }
                        other => {
                            return Err(self.unsupported(
                                child.span,
                                format!("unsupported element <m:{other}> inside <m:r>"),
                                &child_path,
                                Some(serde_json::json!({ "element": other })),
                            ));
                        }
                    }
                }
            }
        }
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let span = text_span.unwrap_or(element.span);
        if let Some((message, loss_span, loss_path)) = props.approximation.clone() {
            self.approximated_style(message, loss_span, &loss_path);
        }
        if props.normal_text || props.literal {
            let style = TextStyle {
                bold: props.style.bold,
                italic: props.style.italic,
                mono: props.script == Some(RunScript::Monospace),
            };
            if let Some(script) = props.script
                && !matches!(script, RunScript::Roman | RunScript::Monospace)
            {
                self.approximated_style(
                    format!(
                        "script {:?} is approximated by a plain text run style",
                        run_script_name(script)
                    ),
                    element.span,
                    path,
                );
            }
            return Ok(vec![self.node(NodeKind::Text { text, style }, span)]);
        }
        self.tokenize_run_text(&text, &props, span, path)
    }

    fn parse_run_props(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<RunProps, InputError> {
        let mut props = RunProps::default();
        let mut saw_lit = false;
        let mut saw_nor = false;
        let mut saw_scr = false;
        let mut saw_sty = false;
        let mut style_span = element.span;
        for (local, child, child_path) in self.prop_children(element, path, depth)? {
            match local {
                "lit" => {
                    if saw_lit {
                        return Err(self.invalid_structure(
                            child.span,
                            "duplicate m:lit in m:rPr",
                            &child_path,
                        ));
                    }
                    saw_lit = true;
                    props.literal = self.property_bool(child, &child_path)?;
                }
                "nor" => {
                    if saw_nor {
                        return Err(self.invalid_structure(
                            child.span,
                            "duplicate m:nor in m:rPr",
                            &child_path,
                        ));
                    }
                    saw_nor = true;
                    props.normal_text = self.property_bool(child, &child_path)?;
                }
                "scr" => {
                    if saw_scr {
                        return Err(self.invalid_structure(
                            child.span,
                            "duplicate m:scr in m:rPr",
                            &child_path,
                        ));
                    }
                    saw_scr = true;
                    style_span = child.span;
                    let value = self.property_string_attr(child, &child_path)?;
                    props.script = Some(parse_run_script(value.trim(), child.span, &child_path)?);
                    props.style_explicit = true;
                }
                "sty" => {
                    if saw_sty {
                        return Err(self.invalid_structure(
                            child.span,
                            "duplicate m:sty in m:rPr",
                            &child_path,
                        ));
                    }
                    saw_sty = true;
                    style_span = child.span;
                    let value = self.property_string_attr(child, &child_path)?;
                    props.style = parse_run_style(value.trim(), child.span, &child_path)?;
                    props.style_explicit = true;
                }
                "brk" => self.document_hint(
                    "run line-break hint is not represented in Math IR",
                    child.span,
                    &child_path,
                ),
                "aln" => self.document_hint(
                    "run alignment hint is not represented in Math IR",
                    child.span,
                    &child_path,
                ),
                "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                _ => return Err(self.unsupported_property(child, &child_path)),
            }
        }
        let (variant, approximated) =
            variant_for_style(props.script, props.style.bold, props.style.italic);
        props.variant = variant;
        if approximated {
            props.approximation = Some((
                "requested run style is approximated by the closest Math IR variant".to_string(),
                style_span,
                format!("{path}/style"),
            ));
        }
        Ok(props)
    }

    fn tokenize_run_text(
        &mut self,
        text: &str,
        props: &RunProps,
        span: SourceSpan,
        path: &str,
    ) -> Result<Vec<IrNode>, InputError> {
        let chars: Vec<char> = text.chars().collect();
        let mut out = Vec::new();
        let mut index = 0usize;
        while index < chars.len() {
            let ch = chars[index];
            if ch.is_whitespace() {
                index += 1;
                continue;
            }
            if ch.is_ascii_digit()
                || (ch == '.' && index + 1 < chars.len() && chars[index + 1].is_ascii_digit())
            {
                let start = index;
                while index < chars.len()
                    && (chars[index].is_ascii_digit()
                        || (chars[index] == '.'
                            && index + 1 < chars.len()
                            && chars[index + 1].is_ascii_digit()))
                {
                    index += 1;
                }
                let token: String = chars[start..index].iter().collect();
                let variant = if props.style_explicit {
                    props.variant
                } else {
                    MathVariant::Normal
                };
                out.push(self.node(
                    NodeKind::Number {
                        text: token,
                        variant,
                        role: MathRole::Ordinary,
                    },
                    span,
                ));
                continue;
            }
            if ch.is_alphabetic() {
                let start = index;
                while index < chars.len() && chars[index].is_alphabetic() {
                    index += 1;
                }
                let token: String = chars[start..index].iter().collect();
                let variant = if props.style_explicit {
                    props.variant
                } else {
                    MathVariant::Italic
                };
                if token.chars().count() > 1 && variant == MathVariant::Normal {
                    out.push(self.node(
                        NodeKind::OperatorName {
                            name: token.clone(),
                            limits_default: is_limit_operator_name(&token),
                            role: MathRole::Operator,
                        },
                        span,
                    ));
                } else {
                    out.push(self.node(
                        NodeKind::Identifier {
                            text: token,
                            variant,
                            role: MathRole::Ordinary,
                        },
                        span,
                    ));
                }
                continue;
            }
            if is_large_operator_char(ch) {
                out.push(self.node(
                    NodeKind::LargeOperator {
                        symbol: ch,
                        limits_default: limits_default_for_symbol(ch),
                    },
                    span,
                ));
                index += 1;
                continue;
            }
            if is_known_math_char(ch) {
                let variant = if props.style_explicit {
                    props.variant
                } else {
                    MathVariant::Normal
                };
                out.push(self.node(
                    NodeKind::Operator {
                        symbol: ch.to_string(),
                        variant,
                        role: role_for_char(ch),
                    },
                    span,
                ));
                index += 1;
                continue;
            }
            return Err(self.unsupported(
                span,
                format!("unsupported character U+{:04X} in OMML run", u32::from(ch)),
                path,
                Some(serde_json::json!({ "character": ch.to_string() })),
            ));
        }
        Ok(out)
    }

    fn convert_structural(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        match element.local.as_str() {
            "oMath" => {
                let children = self.convert_content_children(element, path, depth)?;
                let span = element.span;
                Ok(self.node(NodeKind::Row { children }, span))
            }
            "f" => self.convert_fraction(element, path, depth),
            "rad" => self.convert_radical(element, path, depth),
            "sSup" | "sSub" | "sSubSup" | "sPre" => self.convert_scripts(element, path, depth),
            "nary" => self.convert_nary(element, path, depth),
            "func" => self.convert_func(element, path, depth),
            "limLow" | "limUpp" => self.convert_limit(element, path, depth),
            "acc" => self.convert_accent(element, path, depth),
            "bar" => self.convert_bar(element, path, depth),
            "groupChr" => self.convert_group_chr(element, path, depth),
            "box" => self.convert_box(element, path, depth),
            "borderBox" => self.convert_border_box(element, path, depth),
            "phant" => self.convert_phantom(element, path, depth),
            "d" => self.convert_delimiter(element, path, depth),
            "m" => self.convert_matrix(element, path, depth),
            "eqArr" => self.convert_eq_array(element, path, depth),
            "oMathPara" => Err(self.invalid_structure(
                element.span,
                "<m:oMathPara> is only allowed as the root element",
                path,
            )),
            "oMathParaPr" | "mr" | "mc" | "mcPr" | "mcs" | "argPr" => Err(self.invalid_structure(
                element.span,
                format!("<m:{}> is not allowed in this position", element.local),
                path,
            )),
            other if is_argument_container(other) => Err(self.invalid_structure(
                element.span,
                format!("argument container <m:{other}> is not allowed in this position"),
                path,
            )),
            other if other.ends_with("Pr") => Err(self.invalid_structure(
                element.span,
                format!("property element <m:{other}> is not allowed in math content"),
                path,
            )),
            _ => Err(self.unsupported_element(element, path)),
        }
    }

    fn convert_fraction(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["fPr"], &["num", "den"])?;
        let mut bar = true;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/fPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "type" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        match value.trim() {
                            "bar" => bar = true,
                            "noBar" => bar = false,
                            "lin" => {
                                bar = false;
                                self.dropped_visual(
                                    "linear fraction layout is approximated as a barless fraction",
                                    child.span,
                                    &child_path,
                                );
                            }
                            "skw" => {
                                bar = true;
                                self.dropped_visual(
                                    "skewed fraction bar is approximated as a straight bar",
                                    child.span,
                                    &child_path,
                                );
                            }
                            other => {
                                return Err(self.invalid_property(
                                    child.span,
                                    format!("unsupported fraction type {other:?}"),
                                    &child_path,
                                ));
                            }
                        }
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let numerator =
            self.convert_argument(args[0].1, &format!("{path}/num({})", args[0].0), depth + 1)?;
        let denominator =
            self.convert_argument(args[1].1, &format!("{path}/den({})", args[1].0), depth + 1)?;
        let span = element.span;
        Ok(self.node(
            NodeKind::Fraction {
                numerator: Box::new(numerator),
                denominator: Box::new(denominator),
                bar,
                thickness: None,
                left: None,
                right: None,
                forced_display: None,
            },
            span,
        ))
    }

    fn convert_radical(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["radPr"], &["deg", "e"])?;
        let mut deg_hide = false;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/radPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "degHide" => deg_hide = self.property_bool(child, &child_path)?,
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let degree_node =
            self.convert_argument(args[0].1, &format!("{path}/deg({})", args[0].0), depth + 1)?;
        let degree = if deg_hide || argument_row_is_empty(&degree_node) {
            None
        } else {
            Some(Box::new(degree_node))
        };
        let radicand =
            self.convert_argument(args[1].1, &format!("{path}/e({})", args[1].0), depth + 1)?;
        let span = element.span;
        Ok(self.node(
            NodeKind::Radical {
                radicand: Box::new(radicand),
                degree,
            },
            span,
        ))
    }

    fn convert_scripts(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop_names, arg_names): (&[&str], &[&str]) = match element.local.as_str() {
            "sSup" => (&["sSupPr"], &["e", "sup"]),
            "sSub" => (&["sSubPr"], &["e", "sub"]),
            "sSubSup" => (&["sSubSupPr"], &["e", "sub", "sup"]),
            "sPre" => (&["sPrePr"], &["sub", "sup", "e"]),
            _ => return Err(self.unsupported_element(element, path)),
        };
        let (prop, args) = self.children_with_props(element, path, prop_names, arg_names)?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/{}({idx})", pr.local);
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "alnScr" => {
                        if self.property_bool(child, &child_path)? {
                            self.dropped_visual(
                                "script alignment (alnScr) is not represented in Math IR",
                                child.span,
                                &child_path,
                            );
                        }
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let base = match element.local.as_str() {
            "sSup" | "sSub" | "sSubSup" => self.convert_argument(
                args[0].1,
                &format!("{path}/{}({})", args[0].1.local, args[0].0),
                depth + 1,
            )?,
            "sPre" => self.convert_argument(
                args[2].1,
                &format!("{path}/{}({})", args[2].1.local, args[2].0),
                depth + 1,
            )?,
            _ => return Err(self.unsupported_element(element, path)),
        };
        let (subscript_node, superscript_node) = match element.local.as_str() {
            "sSup" => (
                None,
                Some(self.convert_argument(
                    args[1].1,
                    &format!("{path}/sup({})", args[1].0),
                    depth + 1,
                )?),
            ),
            "sSub" => (
                Some(self.convert_argument(
                    args[1].1,
                    &format!("{path}/sub({})", args[1].0),
                    depth + 1,
                )?),
                None,
            ),
            "sSubSup" => (
                Some(self.convert_argument(
                    args[1].1,
                    &format!("{path}/sub({})", args[1].0),
                    depth + 1,
                )?),
                Some(self.convert_argument(
                    args[2].1,
                    &format!("{path}/sup({})", args[2].0),
                    depth + 1,
                )?),
            ),
            "sPre" => (
                Some(self.convert_argument(
                    args[0].1,
                    &format!("{path}/sub({})", args[0].0),
                    depth + 1,
                )?),
                Some(self.convert_argument(
                    args[1].1,
                    &format!("{path}/sup({})", args[1].0),
                    depth + 1,
                )?),
            ),
            _ => (None, None),
        };
        if element.local == "sPre" {
            self.dropped_visual(
                "pre-script placement is approximated as a script on the base",
                element.span,
                path,
            );
        }
        let span = element.span;
        Ok(self.node(
            NodeKind::Scripts {
                base: Box::new(base),
                superscript: superscript_node.map(Box::new),
                subscript: subscript_node.map(Box::new),
                limits: LimitsPlacement::Auto,
            },
            span,
        ))
    }

    fn convert_nary(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) =
            self.children_with_props(element, path, &["naryPr"], &["sub", "sup", "e"])?;
        let mut chr = '\u{222B}';
        let mut lim_loc: Option<bool> = None;
        let mut sub_hide = false;
        let mut sup_hide = false;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/naryPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "chr" => {
                        chr = self.property_char_required(child, &child_path)?;
                    }
                    "limLoc" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        lim_loc = match value.trim() {
                            "undOvr" => Some(true),
                            "subSup" => Some(false),
                            other => {
                                return Err(self.invalid_property(
                                    child.span,
                                    format!("unsupported n-ary limit location {other:?}"),
                                    &child_path,
                                ));
                            }
                        };
                    }
                    "subHide" => sub_hide = self.property_bool(child, &child_path)?,
                    "supHide" => sup_hide = self.property_bool(child, &child_path)?,
                    "grow" => {
                        if self.property_bool(child, &child_path)? {
                            self.dropped_visual(
                                "n-ary grow hint is not represented in Math IR",
                                child.span,
                                &child_path,
                            );
                        }
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let sub =
            self.convert_argument(args[0].1, &format!("{path}/sub({})", args[0].0), depth + 1)?;
        let sup =
            self.convert_argument(args[1].1, &format!("{path}/sup({})", args[1].0), depth + 1)?;
        let (operand_children, _) =
            self.convert_argument_parts(args[2].1, &format!("{path}/e({})", args[2].0), depth + 1)?;
        let limits_default = lim_loc.unwrap_or(true);
        let limits = match lim_loc {
            Some(true) => LimitsPlacement::Forced,
            Some(false) => LimitsPlacement::Suppressed,
            None => LimitsPlacement::Auto,
        };
        let span = element.span;
        let operator = self.node(
            NodeKind::LargeOperator {
                symbol: chr,
                limits_default,
            },
            span,
        );
        let scripts = self.node(
            NodeKind::Scripts {
                base: Box::new(operator),
                superscript: if sup_hide { None } else { Some(Box::new(sup)) },
                subscript: if sub_hide { None } else { Some(Box::new(sub)) },
                limits,
            },
            span,
        );
        if operand_children.is_empty() {
            return Ok(scripts);
        }
        let mut children = Vec::with_capacity(operand_children.len() + 1);
        children.push(scripts);
        children.extend(operand_children);
        Ok(self.node(NodeKind::Row { children }, span))
    }

    fn convert_func(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["funcPr"], &["fName", "e"])?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/funcPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let (mut children, _) = self.convert_argument_parts(
            args[0].1,
            &format!("{path}/fName({})", args[0].0),
            depth + 1,
        )?;
        let (operand, _) =
            self.convert_argument_parts(args[1].1, &format!("{path}/e({})", args[1].0), depth + 1)?;
        children.extend(operand);
        let span = element.span;
        Ok(self.node(NodeKind::Row { children }, span))
    }

    fn convert_limit(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop_name, is_upper): (&str, bool) = match element.local.as_str() {
            "limLow" => ("limLowPr", false),
            "limUpp" => ("limUppPr", true),
            _ => return Err(self.unsupported_element(element, path)),
        };
        let (prop, args) = self.children_with_props(element, path, &[prop_name], &["e", "lim"])?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/{prop_name}({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let base =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let limit =
            self.convert_argument(args[1].1, &format!("{path}/lim({})", args[1].0), depth + 1)?;
        let span = element.span;
        if limit_base_is_operator(&base) {
            let (superscript, subscript) = if is_upper {
                (Some(Box::new(limit)), None)
            } else {
                (None, Some(Box::new(limit)))
            };
            return Ok(self.node(
                NodeKind::Scripts {
                    base: Box::new(base),
                    superscript,
                    subscript,
                    limits: LimitsPlacement::Forced,
                },
                span,
            ));
        }
        let role = base_role(&base);
        if is_upper {
            Ok(self.node(
                NodeKind::Over {
                    annotation: Box::new(limit),
                    base: Box::new(base),
                    role,
                },
                span,
            ))
        } else {
            Ok(self.node(
                NodeKind::Under {
                    annotation: Box::new(limit),
                    base: Box::new(base),
                    role,
                },
                span,
            ))
        }
    }

    fn convert_accent(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["accPr"], &["e"])?;
        let mut chr = '\u{0302}';
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/accPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "chr" => chr = self.property_char_required(child, &child_path)?,
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let base =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let span = element.span;
        Ok(self.node(
            NodeKind::Accent {
                base: Box::new(base),
                accent: accent_spec_from_char(chr),
                scale: None,
            },
            span,
        ))
    }

    fn convert_bar(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["barPr"], &["e"])?;
        let mut top = true;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/barPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "pos" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        top = match value.trim() {
                            "top" => true,
                            "bot" => false,
                            other => {
                                return Err(self.invalid_property(
                                    child.span,
                                    format!("unsupported bar position {other:?}"),
                                    &child_path,
                                ));
                            }
                        };
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let base =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let span = element.span;
        let accent = if top {
            AccentSpec::Overline
        } else {
            AccentSpec::Underline
        };
        Ok(self.node(
            NodeKind::Accent {
                base: Box::new(base),
                accent,
                scale: None,
            },
            span,
        ))
    }

    fn convert_group_chr(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["groupChrPr"], &["e"])?;
        let mut chr = '\u{23DF}';
        let mut pos_top = false;
        let mut vert_jc: Option<String> = None;
        let mut chr_span = element.span;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/groupChrPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "chr" => {
                        chr = self.property_char_required(child, &child_path)?;
                        chr_span = child.span;
                    }
                    "pos" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        pos_top = match value.trim() {
                            "top" => true,
                            "bot" => false,
                            other => {
                                return Err(self.unsupported(
                                    child.span,
                                    format!("unsupported groupChr position {other:?}"),
                                    &child_path,
                                    Some(serde_json::json!({ "position": other })),
                                ));
                            }
                        };
                    }
                    "vertJc" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        let trimmed = value.trim();
                        if !matches!(trimmed, "top" | "bot") {
                            return Err(self.unsupported(
                                child.span,
                                format!("unsupported groupChr vertical alignment {trimmed:?}"),
                                &child_path,
                                Some(serde_json::json!({ "vertJc": trimmed })),
                            ));
                        }
                        vert_jc = Some(trimmed.to_string());
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        if let Some(vert_jc) = vert_jc {
            let pos = if pos_top { "top" } else { "bot" };
            if vert_jc != pos {
                self.dropped_visual(
                    "groupChr vertical justification hint is not represented in Math IR",
                    element.span,
                    path,
                );
            }
        }
        let body =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let span = element.span;
        match chr {
            '{' | '}' | '\u{23DE}' | '\u{23DF}' | '\u{FE37}' | '\u{FE38}' => Ok(self.node(
                NodeKind::Brace {
                    body: Box::new(body),
                    annotation: None,
                    over: pos_top,
                },
                span,
            )),
            '(' | ')' | '[' | ']' | '|' | '‖' | '⟨' | '⟩' | '\u{23B4}' | '\u{23B5}'
            | '\u{2322}' | '\u{2323}' => {
                let accent = if pos_top {
                    AccentSpec::StretchAbove(chr)
                } else {
                    AccentSpec::StretchBelow(chr)
                };
                Ok(self.node(
                    NodeKind::Accent {
                        base: Box::new(body),
                        accent,
                        scale: None,
                    },
                    span,
                ))
            }
            other => Err(self.unsupported(
                chr_span,
                format!("unsupported groupChr character U+{:04X}", u32::from(other)),
                path,
                Some(serde_json::json!({ "character": other.to_string() })),
            )),
        }
    }

    fn convert_box(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["boxPr"], &["e"])?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/boxPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    "opEmu" | "noBreak" | "diff" | "pad" | "shd" | "sz" | "color" | "thickness"
                    | "bg" => {
                        self.record_visual_property(child, &child_path);
                    }
                    "brk" | "aln" => {
                        if self.property_bool(child, &child_path)? {
                            let name = if local == "brk" {
                                "alignment break (brk)"
                            } else {
                                "alignment point (aln)"
                            };
                            self.document_hint(
                                format!("{name} hint is not represented in Math IR"),
                                child.span,
                                &child_path,
                            );
                        }
                    }
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)
    }

    fn convert_border_box(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["borderBoxPr"], &["e"])?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/borderBoxPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    "hideTop" | "hideBot" | "hideLeft" | "hideRight" => {
                        if self.property_bool(child, &child_path)? {
                            self.record_visual_property(child, &child_path);
                        }
                    }
                    "strikeH" | "strikeV" | "strikeBLTR" | "strikeTLBR" => {
                        if self.property_bool(child, &child_path)? {
                            return Err(self.unsupported(
                                child.span,
                                format!("borderBox variant <m:{local}> is not supported"),
                                &child_path,
                                Some(serde_json::json!({ "property": local })),
                            ));
                        }
                    }
                    "pad" | "shd" | "sz" | "color" | "thickness" | "bg" => {
                        self.record_visual_property(child, &child_path);
                    }
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let body =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let span = element.span;
        Ok(self.node(
            NodeKind::Frame {
                body: Box::new(body),
                background: None,
                padding: None,
                border: true,
            },
            span,
        ))
    }

    fn convert_phantom(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_props(element, path, &["phantPr"], &["e"])?;
        let mut show = true;
        let mut zero_wid = false;
        let mut zero_asc = false;
        let mut zero_desc = false;
        let mut transp = false;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/phantPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "show" => show = self.property_bool(child, &child_path)?,
                    "zeroWid" => zero_wid = self.property_bool(child, &child_path)?,
                    "zeroAsc" => zero_asc = self.property_bool(child, &child_path)?,
                    "zeroDesc" => zero_desc = self.property_bool(child, &child_path)?,
                    "transp" => transp = self.property_bool(child, &child_path)?,
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        let body =
            self.convert_argument(args[0].1, &format!("{path}/e({})", args[0].0), depth + 1)?;
        let span = element.span;
        if transp {
            self.dropped_visual(
                "phantom transparency property is not represented in Math IR",
                span,
                path,
            );
        }
        if show {
            if zero_wid || zero_asc || zero_desc {
                self.dropped_visual(
                    "visible phantom dimensions are approximated as a plain group",
                    span,
                    path,
                );
            }
            return Ok(self.node(
                NodeKind::Group {
                    body: Box::new(body),
                },
                span,
            ));
        }
        let mode = if !zero_wid && !zero_asc && !zero_desc {
            PhantomMode::Full
        } else if zero_wid && !zero_asc && !zero_desc {
            PhantomMode::Vertical
        } else if !zero_wid && zero_asc && zero_desc {
            PhantomMode::Horizontal
        } else {
            if zero_wid && zero_asc && zero_desc {
                self.dropped_visual(
                    "zero-width and zero-height phantom is approximated as an invisible box with preserved dimensions",
                    span,
                    path,
                );
                PhantomMode::Full
            } else if zero_wid {
                self.dropped_visual(
                    "partial phantom vertical hiding with zero width is approximated as an invisible box with preserved dimensions",
                    span,
                    path,
                );
                PhantomMode::Full
            } else {
                self.dropped_visual(
                    "partial phantom vertical hiding is approximated as hidden ascent and descent",
                    span,
                    path,
                );
                PhantomMode::Horizontal
            }
        };
        Ok(self.node(
            NodeKind::Phantom {
                body: Box::new(body),
                mode,
            },
            span,
        ))
    }

    fn convert_delimiter(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, args) = self.children_with_optional_prop(element, path, &["dPr"])?;
        let mut beg_chr = Some('(');
        let mut end_chr = Some(')');
        let mut sep_chr = Some('|');
        let mut grow: Option<bool> = None;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/dPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "begChr" => beg_chr = self.property_char_optional(child, &child_path)?,
                    "endChr" => end_chr = self.property_char_optional(child, &child_path)?,
                    "sepChr" => sep_chr = self.property_char_optional(child, &child_path)?,
                    "grow" => grow = Some(self.property_bool(child, &child_path)?),
                    "shp" => {
                        let value = self.property_string_attr(child, &child_path)?;
                        if !matches!(value.trim(), "match" | "center") {
                            return Err(self.invalid_property(
                                child.span,
                                format!("unsupported delimiter shape {value:?}"),
                                &child_path,
                            ));
                        }
                        self.dropped_visual(
                            "delimiter shape hint is not represented in Math IR",
                            child.span,
                            &child_path,
                        );
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        if args.is_empty() {
            return Err(self.invalid_structure(
                element.span,
                "<m:d> requires at least one <m:e>",
                path,
            ));
        }
        for (idx, arg) in &args {
            let arg_path = format!("{path}/e({idx})");
            self.ensure_omml(arg, &arg_path)?;
        }
        let size = if grow == Some(false) {
            DelimiterSize::Fixed(1.0)
        } else {
            DelimiterSize::Auto
        };
        let span = element.span;
        if args.len() == 1 {
            let body_path = format!("{path}/e({})", args[0].0);
            let body = self.convert_argument(args[0].1, &body_path, depth + 1)?;
            let body_span = body.span.unwrap_or(span);
            let NodeKind::Row { children } = body.kind else {
                return Err(self.invalid_structure(
                    body_span,
                    "delimiter argument did not produce a row",
                    &body_path,
                ));
            };
            let single_matrix = children.len() == 1
                && matches!(
                    &children[0].kind,
                    NodeKind::Grid {
                        kind: GridKind::Matrix { .. },
                        ..
                    }
                );
            if single_matrix {
                if let Some(matrix) = children.into_iter().next()
                    && let NodeKind::Grid { columns, rows, .. } = matrix.kind
                {
                    return Ok(self.node(
                        NodeKind::Grid {
                            kind: GridKind::Matrix {
                                left: beg_chr,
                                right: end_chr,
                            },
                            columns,
                            rows,
                            augment: None,
                            row_gap: None,
                            column_gap: None,
                            reverse: false,
                        },
                        span,
                    ));
                }
                return Err(self.invalid_structure(
                    body_span,
                    "delimiter matrix argument could not be lowered",
                    &body_path,
                ));
            }
            let body = self.node(NodeKind::Row { children }, body_span);
            return Ok(self.node(
                NodeKind::Fenced {
                    left: DelimiterSpec {
                        glyph: beg_chr,
                        size,
                    },
                    body: Box::new(body),
                    right: DelimiterSpec {
                        glyph: end_chr,
                        size,
                    },
                    middle: Vec::new(),
                },
                span,
            ));
        }
        let mut body_children = Vec::new();
        for (position, (idx, arg)) in args.iter().enumerate() {
            if position > 0
                && let Some(separator) = sep_chr
            {
                body_children.push(self.node(
                    NodeKind::Operator {
                        symbol: separator.to_string(),
                        variant: MathVariant::Normal,
                        role: role_for_char(separator),
                    },
                    span,
                ));
            }
            let arg_path = format!("{path}/e({idx})");
            let (children, _) = self.convert_argument_parts(arg, &arg_path, depth + 1)?;
            body_children.extend(children);
        }
        let body = self.node(
            NodeKind::Row {
                children: body_children,
            },
            span,
        );
        Ok(self.node(
            NodeKind::Fenced {
                left: DelimiterSpec {
                    glyph: beg_chr,
                    size,
                },
                body: Box::new(body),
                right: DelimiterSpec {
                    glyph: end_chr,
                    size,
                },
                middle: Vec::new(),
            },
            span,
        ))
    }

    fn convert_matrix(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, row_elements) = self.children_with_optional_prop(element, path, &["mPr"])?;
        let mut columns = Vec::new();
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/mPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "mcs" => {
                        let parsed = self.parse_matrix_columns(child, &child_path, depth + 2)?;
                        columns.extend(parsed);
                    }
                    "baseJc" | "plcHide" | "rSpRule" | "cGpRule" | "rSp" | "cSp" | "cGp" => {
                        self.record_visual_property(child, &child_path);
                    }
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        if row_elements.is_empty() {
            return Err(self.invalid_structure(
                element.span,
                "<m:m> requires at least one <m:mr>",
                path,
            ));
        }
        let mut rows = Vec::new();
        for (idx, row) in row_elements {
            let row_path = format!("{path}/mr({idx})");
            self.ensure_omml(row, &row_path)?;
            self.check_attrs(row, &row_path);
            self.check_depth(depth + 1, row.span)?;
            if row.local != "mr" {
                return Err(self.invalid_structure(
                    row.span,
                    format!("<m:m> expects <m:mr>, found <{}>", row.local),
                    &row_path,
                ));
            }
            if rows.len() as u64 >= self.limits.max_grid_rows {
                return Err(omml_limit_error(
                    InputLimitKind::GridRows,
                    self.limits.max_grid_rows,
                    rows.len() as u64 + 1,
                    row.span,
                ));
            }
            let cell_elements = self.significant_children(row, &row_path)?;
            if cell_elements.is_empty() {
                return Err(self.invalid_structure(
                    row.span,
                    "<m:mr> requires at least one <m:e>",
                    &row_path,
                ));
            }
            let mut cells = Vec::new();
            for (cell_idx, cell) in cell_elements {
                let cell_path = format!("{row_path}/e({cell_idx})");
                self.ensure_omml(cell, &cell_path)?;
                if cell.local != "e" {
                    return Err(self.invalid_structure(
                        cell.span,
                        format!("<m:mr> expects <m:e>, found <{}>", cell.local),
                        &cell_path,
                    ));
                }
                if cells.len() as u64 >= self.limits.max_grid_columns {
                    return Err(omml_limit_error(
                        InputLimitKind::GridColumns,
                        self.limits.max_grid_columns,
                        cells.len() as u64 + 1,
                        cell.span,
                    ));
                }
                cells.push(self.convert_argument(cell, &cell_path, depth + 2)?);
            }
            rows.push(cells);
        }
        let span = element.span;
        Ok(self.node(
            NodeKind::Grid {
                kind: GridKind::Matrix {
                    left: None,
                    right: None,
                },
                columns,
                rows,
                augment: None,
                row_gap: None,
                column_gap: None,
                reverse: false,
            },
            span,
        ))
    }

    fn parse_matrix_columns(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<Vec<Alignment>, InputError> {
        let mut out = Vec::new();
        for (idx, child) in self.significant_children(element, path)? {
            let child_path = format!("{path}/mc({idx})");
            self.ensure_omml(child, &child_path)?;
            self.check_attrs(child, &child_path);
            self.check_depth(depth, child.span)?;
            if child.local != "mc" {
                return Err(self.invalid_structure(
                    child.span,
                    format!("<m:mcs> expects <m:mc>, found <{}>", child.local),
                    &child_path,
                ));
            }
            let mut mc_pr: Option<(usize, &Element)> = None;
            for (mc_idx, mc_child) in self.significant_children(child, &child_path)? {
                let mc_path = format!("{child_path}/{}({mc_idx})", mc_child.local);
                self.ensure_omml(mc_child, &mc_path)?;
                self.check_attrs(mc_child, &mc_path);
                self.check_depth(depth + 1, mc_child.span)?;
                if mc_child.local != "mcPr" {
                    return Err(self.invalid_structure(
                        mc_child.span,
                        format!("<m:mc> expects <m:mcPr>, found <{}>", mc_child.local),
                        &mc_path,
                    ));
                }
                if mc_pr.is_some() {
                    return Err(self.invalid_structure(
                        mc_child.span,
                        "<m:mc> allows only one <m:mcPr>",
                        &mc_path,
                    ));
                }
                mc_pr = Some((mc_idx, mc_child));
            }
            let Some((mc_idx, mc_pr)) = mc_pr else {
                return Err(self.invalid_structure(
                    child.span,
                    "<m:mc> requires <m:mcPr>",
                    &child_path,
                ));
            };
            let mc_pr_path = format!("{child_path}/mcPr({mc_idx})");
            let mut count = 1u64;
            let mut alignment = Alignment::Center;
            for (local, prop, prop_path) in self.prop_children(mc_pr, &mc_pr_path, depth + 2)? {
                match local {
                    "count" => {
                        let value = self.property_string_attr(prop, &prop_path)?;
                        let parsed = value.trim().parse::<u64>().map_err(|_| {
                            self.invalid_property(
                                prop.span,
                                format!("invalid matrix column count {value:?}"),
                                &prop_path,
                            )
                        })?;
                        if parsed == 0 {
                            return Err(self.invalid_property(
                                prop.span,
                                "matrix column count must be positive",
                                &prop_path,
                            ));
                        }
                        count = parsed;
                    }
                    "mcJc" => {
                        let value = self.property_string_attr(prop, &prop_path)?;
                        alignment = match value.trim() {
                            "left" => Alignment::Left,
                            "center" => Alignment::Center,
                            "right" => Alignment::Right,
                            other => {
                                return Err(self.invalid_property(
                                    prop.span,
                                    format!("invalid matrix column alignment {other:?}"),
                                    &prop_path,
                                ));
                            }
                        };
                    }
                    _ => return Err(self.unsupported_property(prop, &prop_path)),
                }
            }
            let current = out.len() as u64;
            let remaining = self.limits.max_grid_columns.saturating_sub(current);
            if count > remaining {
                return Err(omml_limit_error(
                    InputLimitKind::GridColumns,
                    self.limits.max_grid_columns,
                    current.saturating_add(count),
                    child.span,
                ));
            }
            for _ in 0..count {
                out.push(alignment);
            }
        }
        Ok(out)
    }

    fn convert_eq_array(
        &mut self,
        element: &Element,
        path: &str,
        depth: u64,
    ) -> Result<IrNode, InputError> {
        let (prop, row_elements) = self.children_with_optional_prop(element, path, &["eqArrPr"])?;
        if let Some((idx, pr)) = prop {
            let pr_path = format!("{path}/eqArrPr({idx})");
            for (local, child, child_path) in self.prop_children(pr, &pr_path, depth + 1)? {
                match local {
                    "ctrlPr" => self.record_ctrl_pr(child, &child_path),
                    "baseJc" | "maxDist" | "objDist" | "rSpRule" | "rSp" => {
                        self.record_visual_property(child, &child_path);
                    }
                    _ => return Err(self.unsupported_property(child, &child_path)),
                }
            }
        }
        if row_elements.is_empty() {
            return Err(self.invalid_structure(
                element.span,
                "<m:eqArr> requires at least one <m:e>",
                path,
            ));
        }
        let mut rows = Vec::new();
        for (idx, row) in row_elements {
            let row_path = format!("{path}/e({idx})");
            self.ensure_omml(row, &row_path)?;
            if row.local != "e" {
                return Err(self.invalid_structure(
                    row.span,
                    format!("<m:eqArr> expects <m:e>, found <{}>", row.local),
                    &row_path,
                ));
            }
            if rows.len() as u64 >= self.limits.max_grid_rows {
                return Err(omml_limit_error(
                    InputLimitKind::GridRows,
                    self.limits.max_grid_rows,
                    rows.len() as u64 + 1,
                    row.span,
                ));
            }
            let cell = self.convert_argument(row, &row_path, depth + 1)?;
            rows.push(vec![cell]);
        }
        let span = element.span;
        Ok(self.node(
            NodeKind::Grid {
                kind: GridKind::Aligned,
                columns: Vec::new(),
                rows,
                augment: None,
                row_gap: None,
                column_gap: None,
                reverse: false,
            },
            span,
        ))
    }

    fn significant_children<'b>(
        &self,
        element: &'b Element,
        path: &str,
    ) -> Result<Vec<(usize, &'b Element)>, InputError> {
        let mut out = Vec::new();
        for (idx, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text { text, span } => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    return Err(self.invalid_structure(
                        *span,
                        format!(
                            "unexpected text {:?} inside <{}>",
                            text.trim(),
                            element.local
                        ),
                        &format!("{path}/text({idx})"),
                    ));
                }
                XmlNode::Element(child) => out.push((idx, child)),
            }
        }
        Ok(out)
    }

    fn children_with_props<'b>(
        &self,
        element: &'b Element,
        path: &str,
        prop_names: &[&str],
        expected: &[&str],
    ) -> Result<PropAndArgs<'b>, InputError> {
        let raw = self.significant_children(element, path)?;
        let mut iter = raw.into_iter().peekable();
        let mut prop = None;
        if let Some(&(idx, child)) = iter.peek()
            && prop_names.contains(&child.local.as_str())
        {
            prop = Some((idx, child));
            iter.next();
        }
        let mut args = Vec::new();
        for (position, (idx, child)) in iter.enumerate() {
            let child_path = format!("{path}/{}({idx})", child.local);
            self.ensure_omml(child, &child_path)?;
            let Some(expected_name) = expected.get(position) else {
                return Err(self.invalid_structure(
                    child.span,
                    format!(
                        "<m:{}> has unexpected extra argument <m:{}>",
                        element.local, child.local
                    ),
                    &child_path,
                ));
            };
            if child.local != *expected_name {
                return Err(self.invalid_structure(
                    child.span,
                    format!(
                        "<m:{}> expects <m:{expected_name}> at position {position}, found <m:{}>",
                        element.local, child.local
                    ),
                    &child_path,
                ));
            }
            args.push((idx, child));
        }
        if args.len() != expected.len()
            && let Some(missing) = expected.get(args.len())
        {
            return Err(self.invalid_structure(
                element.span,
                format!("<m:{}> requires argument <m:{missing}>", element.local),
                &format!("{path}/{missing}"),
            ));
        }
        Ok((prop, args))
    }

    fn children_with_optional_prop<'b>(
        &self,
        element: &'b Element,
        path: &str,
        prop_names: &[&str],
    ) -> Result<PropAndArgs<'b>, InputError> {
        let raw = self.significant_children(element, path)?;
        let mut iter = raw.into_iter();
        let mut prop = None;
        if let Some((idx, child)) = iter.next() {
            if prop_names.contains(&child.local.as_str()) {
                prop = Some((idx, child));
            } else {
                return Ok((None, std::iter::once((idx, child)).chain(iter).collect()));
            }
        }
        Ok((prop, iter.collect()))
    }

    fn prop_children<'b>(
        &mut self,
        pr: &'b Element,
        path: &str,
        depth: u64,
    ) -> Result<Vec<(&'b str, &'b Element, String)>, InputError> {
        self.ensure_omml(pr, path)?;
        self.check_attrs(pr, path);
        self.check_depth(depth, pr.span)?;
        let mut out = Vec::new();
        for (idx, child) in self.significant_children(pr, path)? {
            let child_path = format!("{path}/{}({idx})", child.local);
            self.ensure_omml(child, &child_path)?;
            self.check_attrs(child, &child_path);
            out.push((child.local.as_str(), child, child_path));
        }
        Ok(out)
    }

    fn record_ctrl_pr(&mut self, child: &Element, path: &str) {
        self.document_hint(
            "Word formatting hints in m:ctrlPr are not represented in Math IR",
            child.span,
            path,
        );
    }

    fn record_visual_property(&mut self, child: &Element, path: &str) {
        let _ = self.ensure_property_leaf(child, path);
        self.dropped_visual(
            format!(
                "OMML property <m:{}> is not represented in Math IR",
                child.local
            ),
            child.span,
            path,
        );
    }

    fn unsupported_property(&self, child: &Element, path: &str) -> InputError {
        self.unsupported(
            child.span,
            format!("unsupported OMML property <m:{}>", child.local),
            path,
            Some(serde_json::json!({ "property": child.local })),
        )
    }

    fn ensure_property_leaf(&self, child: &Element, path: &str) -> Result<(), InputError> {
        for (idx, nested) in child.children.iter().enumerate() {
            match nested {
                XmlNode::Text { text, span } => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    return Err(self.invalid_structure(
                        *span,
                        format!("property <m:{}> must not contain text", child.local),
                        &format!("{path}/text({idx})"),
                    ));
                }
                XmlNode::Element(nested) => {
                    return Err(self.invalid_structure(
                        nested.span,
                        format!(
                            "property <m:{}> must not contain <m:{}>",
                            child.local, nested.local
                        ),
                        &format!("{path}/{}({idx})", nested.local),
                    ));
                }
            }
        }
        Ok(())
    }

    fn property_string_attr<'b>(
        &self,
        child: &'b Element,
        path: &str,
    ) -> Result<&'b str, InputError> {
        self.ensure_property_leaf(child, path)?;
        match child.lookup_attr("val") {
            Some(attr) => Ok(attr.value.as_str()),
            None => Err(self.invalid_property(
                child.span,
                format!("property <m:{}> requires m:val", child.local),
                path,
            )),
        }
    }

    fn property_bool(&self, child: &Element, path: &str) -> Result<bool, InputError> {
        self.ensure_property_leaf(child, path)?;
        let Some(attr) = child.lookup_attr("val") else {
            return Ok(true);
        };
        match attr.value.trim().to_ascii_lowercase().as_str() {
            "on" | "true" | "1" => Ok(true),
            "off" | "false" | "0" => Ok(false),
            _ => Err(self.invalid_property(
                attr.span,
                format!("invalid boolean property value {:?}", attr.value),
                &format!("{path}/@val"),
            )),
        }
    }

    fn property_char_required(&self, child: &Element, path: &str) -> Result<char, InputError> {
        let value = self.property_string_attr(child, path)?;
        let mut chars = value.chars();
        let Some(first) = chars.next() else {
            return Err(self.invalid_property(
                child.span,
                format!("property <m:{}> requires a character", child.local),
                path,
            ));
        };
        if chars.next().is_some() {
            return Err(self.invalid_property(
                child.span,
                format!("property <m:{}> expects a single character", child.local),
                path,
            ));
        }
        Ok(first)
    }

    fn property_char_optional(
        &self,
        child: &Element,
        path: &str,
    ) -> Result<Option<char>, InputError> {
        let value = self.property_string_attr(child, path)?;
        if value.is_empty() {
            return Ok(None);
        }
        let mut chars = value.chars();
        let Some(first) = chars.next() else {
            return Ok(None);
        };
        if chars.next().is_some() {
            return Err(self.invalid_property(
                child.span,
                format!("property <m:{}> expects a single character", child.local),
                path,
            ));
        }
        Ok(Some(first))
    }

    fn element_text(&self, element: &Element, path: &str) -> Result<String, InputError> {
        let mut out = String::new();
        for (idx, child) in element.children.iter().enumerate() {
            match child {
                XmlNode::Text { text, .. } => out.push_str(text),
                XmlNode::Element(nested) => {
                    return Err(self.invalid_structure(
                        nested.span,
                        format!(
                            "<m:{}> must not contain <m:{}>",
                            element.local, nested.local
                        ),
                        &format!("{path}/{}({idx})", nested.local),
                    ));
                }
            }
        }
        Ok(out)
    }
}

fn is_argument_container(name: &str) -> bool {
    matches!(
        name,
        "e" | "num" | "den" | "sub" | "sup" | "deg" | "fName" | "lim"
    )
}

fn argument_row_is_empty(node: &IrNode) -> bool {
    matches!(&node.kind, NodeKind::Row { children } if children.is_empty())
}

fn normalize_text(text: &str, preserve: bool) -> String {
    if preserve {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    let mut started = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if started {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push(ch);
        started = true;
    }
    out
}

fn parse_run_script(value: &str, span: SourceSpan, path: &str) -> Result<RunScript, InputError> {
    match value {
        "roman" => Ok(RunScript::Roman),
        "script" => Ok(RunScript::Script),
        "fraktur" => Ok(RunScript::Fraktur),
        "double-struck" | "double_struck" | "doubleStruck" => Ok(RunScript::DoubleStruck),
        "sans-serif" | "sans_serif" | "sansSerif" => Ok(RunScript::SansSerif),
        "monospace" => Ok(RunScript::Monospace),
        other => Err(InputError::new(
            "omml_invalid_property",
            format!("unsupported script style {other:?}"),
        )
        .with_span(span)
        .with_path(path.to_string())
        .with_format(InputFormat::Omml)),
    }
}

fn run_script_name(script: RunScript) -> &'static str {
    match script {
        RunScript::Roman => "roman",
        RunScript::Script => "script",
        RunScript::Fraktur => "fraktur",
        RunScript::DoubleStruck => "double-struck",
        RunScript::SansSerif => "sans-serif",
        RunScript::Monospace => "monospace",
    }
}

fn parse_run_style(value: &str, span: SourceSpan, path: &str) -> Result<RunStyle, InputError> {
    match value {
        "p" | "plain" => Ok(RunStyle {
            bold: false,
            italic: false,
        }),
        "b" | "bold" => Ok(RunStyle {
            bold: true,
            italic: false,
        }),
        "i" | "italic" => Ok(RunStyle {
            bold: false,
            italic: true,
        }),
        "bi" | "bold-italic" | "bold_italic" => Ok(RunStyle {
            bold: true,
            italic: true,
        }),
        other => Err(InputError::new(
            "omml_invalid_property",
            format!("unsupported run style {other:?}"),
        )
        .with_span(span)
        .with_path(path.to_string())
        .with_format(InputFormat::Omml)),
    }
}

fn variant_for_style(script: Option<RunScript>, bold: bool, italic: bool) -> (MathVariant, bool) {
    match script.unwrap_or(RunScript::Roman) {
        RunScript::Roman => {
            let variant = match (bold, italic) {
                (false, false) => MathVariant::Normal,
                (true, false) => MathVariant::Bold,
                (false, true) => MathVariant::Italic,
                (true, true) => MathVariant::BoldItalic,
            };
            (variant, false)
        }
        RunScript::Script => match (bold, italic) {
            (false, false) => (MathVariant::Script, false),
            (true, false) => (MathVariant::BoldScript, false),
            (false, true) => (MathVariant::Script, true),
            (true, true) => (MathVariant::BoldScript, true),
        },
        RunScript::Fraktur => match (bold, italic) {
            (false, false) => (MathVariant::Fraktur, false),
            (true, false) => (MathVariant::BoldFraktur, false),
            (false, true) => (MathVariant::Fraktur, true),
            (true, true) => (MathVariant::BoldFraktur, true),
        },
        RunScript::DoubleStruck => (MathVariant::DoubleStruck, bold || italic),
        RunScript::SansSerif => match (bold, italic) {
            (false, false) => (MathVariant::SansSerif, false),
            (true, false) => (MathVariant::SansSerifBold, false),
            (false, true) => (MathVariant::SansSerif, true),
            (true, true) => (MathVariant::SansSerifBold, true),
        },
        RunScript::Monospace => (MathVariant::Monospace, bold || italic),
    }
}

fn accent_spec_from_char(chr: char) -> AccentSpec {
    match chr {
        '^' | '\u{0302}' => AccentSpec::Above('\u{0302}'),
        '~' | '\u{0303}' => AccentSpec::Above('\u{0303}'),
        '´' | '\u{0301}' => AccentSpec::Above('\u{0301}'),
        '`' | '\u{0300}' => AccentSpec::Above('\u{0300}'),
        '˘' | '\u{0306}' => AccentSpec::Above('\u{0306}'),
        'ˇ' | '\u{030C}' => AccentSpec::Above('\u{030C}'),
        '°' | '\u{030A}' => AccentSpec::Above('\u{030A}'),
        '→' | '\u{20D7}' => AccentSpec::ArrowAbove,
        '¯' | '\u{203E}' => AccentSpec::Overline,
        '_' | '\u{0332}' => AccentSpec::Underline,
        '˙' | '\u{0307}' => AccentSpec::Dots { count: 1 },
        '¨' | '\u{0308}' => AccentSpec::Dots { count: 2 },
        '\u{20DB}' => AccentSpec::Dots { count: 3 },
        other => AccentSpec::Above(other),
    }
}

fn is_limit_operator_name(name: &str) -> bool {
    matches!(
        name,
        "lim" | "limsup" | "liminf" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "ker" | "Pr"
    )
}

fn is_large_operator_char(ch: char) -> bool {
    matches!(
        ch,
        '∑' | '∏'
            | '∐'
            | '⋃'
            | '⋂'
            | '⨁'
            | '⨂'
            | '⨀'
            | '⨄'
            | '⨆'
            | '⋁'
            | '⋀'
            | '∫'
            | '∬'
            | '∭'
            | '∮'
            | '∯'
            | '∰'
    )
}

fn limits_default_for_symbol(symbol: char) -> bool {
    !matches!(symbol, '∫' | '∬' | '∭' | '∮' | '∯' | '∰')
}

fn is_known_math_char(ch: char) -> bool {
    if ch.is_alphanumeric() || ch.is_whitespace() {
        return true;
    }
    if ch.is_ascii_punctuation() {
        return true;
    }
    matches!(
        ch,
        '\u{00A0}'..='\u{00FF}'
            | '\u{0300}'..='\u{036F}'
            | '\u{2000}'..='\u{206F}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{2100}'..='\u{214F}'
            | '\u{2190}'..='\u{21FF}'
            | '\u{2200}'..='\u{22FF}'
            | '\u{2300}'..='\u{23FF}'
            | '\u{2500}'..='\u{257F}'
            | '\u{27C0}'..='\u{27EF}'
            | '\u{27F0}'..='\u{27FF}'
            | '\u{2980}'..='\u{29FF}'
            | '\u{2A00}'..='\u{2AFF}'
            | '\u{3008}'..='\u{3011}'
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

fn limit_base_is_operator(node: &IrNode) -> bool {
    match &node.kind {
        NodeKind::LargeOperator { .. } | NodeKind::OperatorName { .. } => true,
        NodeKind::Row { children } if children.len() == 1 => limit_base_is_operator(&children[0]),
        NodeKind::Style { body, .. }
        | NodeKind::SizeMode { body, .. }
        | NodeKind::RoleOverride { body, .. }
        | NodeKind::Group { body } => limit_base_is_operator(body),
        _ => false,
    }
}

fn base_role(node: &IrNode) -> MathRole {
    match &node.kind {
        NodeKind::Row { children } if children.len() == 1 => base_role(&children[0]),
        NodeKind::Style { body, .. }
        | NodeKind::SizeMode { body, .. }
        | NodeKind::RoleOverride { body, .. }
        | NodeKind::Group { body } => base_role(body),
        _ => node.role(),
    }
}
