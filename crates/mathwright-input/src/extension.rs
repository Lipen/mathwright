//! Format-neutral extension pack registry and declarative frontend bindings.
//!
//! Core symbols, templates and layout actions are described independently of any one input syntax.
//! Frontend bindings map a command or function name in a format to a core target.
//! Built-in packs are immutable snapshots and can be serialized as JSON with the
//! `mathwright-extension-pack/1` schema.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::OnceLock;

use mathwright_ir::{Alignment, IrNode, MathRole, NodeKind};
use serde::{Deserialize, Serialize};

use crate::contract::InputFormat;

/// Version of the declarative extension pack schema.
pub const EXTENSION_PACK_SCHEMA_VERSION: &str = "mathwright-extension-pack/1";

/// One core symbol definition inside an extension pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionSymbol {
    /// Stable symbol identifier.
    pub id: String,
    /// Canonical Unicode glyph.
    pub glyph: char,
    /// Semantic spacing role.
    pub role: MathRole,
}

/// Declarative body of a core template.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExtensionTemplateBody {
    /// Fraction with optional bar and fixed delimiters.
    FencedFraction {
        /// Left delimiter.
        left: char,
        /// Right delimiter.
        right: char,
        /// Whether a fraction rule is drawn.
        bar: bool,
    },
}

/// One core template definition inside an extension pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionTemplate {
    /// Stable template identifier.
    pub id: String,
    /// Human-readable template description.
    #[serde(default)]
    pub description: String,
    /// Optional declarative body used by common lowering.
    #[serde(default)]
    pub body: Option<ExtensionTemplateBody>,
}

/// Core action targeted by a frontend binding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExtensionTarget {
    /// Reference a symbol declared by the same pack.
    Symbol {
        /// Symbol identifier.
        id: String,
    },
    /// Reference a template declared by the same pack.
    Template {
        /// Template identifier.
        id: String,
    },
    /// Zero-width math lap around the current horizontal position.
    Lap {
        /// Alignment around the insertion point.
        align: Alignment,
    },
    /// Stretchy arrow with labels above and optionally below.
    StretchyArrow {
        /// Arrow glyph.
        symbol: char,
    },
}

/// One frontend syntax binding inside an extension pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionBinding {
    /// Input format that owns this syntax name.
    pub format: InputFormat,
    /// Command, function or other frontend-level name without a leading backslash.
    pub name: String,
    /// Core target produced by this syntax.
    pub target: ExtensionTarget,
}

/// Versioned declarative extension pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionPack {
    /// Pack schema version.
    pub schema_version: String,
    /// Stable pack identifier.
    pub id: String,
    /// Pack version string.
    pub version: String,
    /// Human-readable pack description.
    #[serde(default)]
    pub description: String,
    /// Symbols declared by this pack.
    #[serde(default)]
    pub symbols: Vec<ExtensionSymbol>,
    /// Templates declared by this pack.
    #[serde(default)]
    pub templates: Vec<ExtensionTemplate>,
    /// Frontend bindings declared by this pack.
    #[serde(default)]
    pub bindings: Vec<ExtensionBinding>,
}

impl ExtensionPack {
    /// Creates an empty pack with the current schema version.
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
            id: id.into(),
            version: version.into(),
            description: String::new(),
            symbols: Vec::new(),
            templates: Vec::new(),
            bindings: Vec::new(),
        }
    }

    /// Parses and validates a pack from JSON.
    pub fn from_json(text: &str) -> Result<Self, ExtensionError> {
        let pack: Self = serde_json::from_str(text).map_err(|error| {
            ExtensionError::new(format!("invalid extension pack JSON: {error}"))
        })?;
        pack.validate()?;
        Ok(pack)
    }

    /// Serializes and validates a pack to compact JSON.
    pub fn to_json(&self) -> Result<String, ExtensionError> {
        self.validate()?;
        serde_json::to_string(self)
            .map_err(|error| ExtensionError::new(format!("extension pack encode: {error}")))
    }

    /// Validates local pack invariants.
    pub fn validate(&self) -> Result<(), ExtensionError> {
        if self.schema_version != EXTENSION_PACK_SCHEMA_VERSION {
            return Err(ExtensionError::new(format!(
                "unsupported extension pack schema {:?}, expected {EXTENSION_PACK_SCHEMA_VERSION}",
                self.schema_version
            )));
        }
        if self.id.trim().is_empty() {
            return Err(ExtensionError::new("extension pack id must not be empty"));
        }
        if self.version.trim().is_empty() {
            return Err(ExtensionError::new(
                "extension pack version must not be empty",
            ));
        }
        let mut symbol_ids = BTreeSet::new();
        for symbol in &self.symbols {
            if symbol.id.trim().is_empty() {
                return Err(ExtensionError::new("extension symbol id must not be empty"));
            }
            if !symbol_ids.insert(symbol.id.as_str()) {
                return Err(ExtensionError::new(format!(
                    "duplicate extension symbol id {:?}",
                    symbol.id
                )));
            }
        }
        let mut template_ids = BTreeSet::new();
        for template in &self.templates {
            if template.id.trim().is_empty() {
                return Err(ExtensionError::new(
                    "extension template id must not be empty",
                ));
            }
            if !template_ids.insert(template.id.as_str()) {
                return Err(ExtensionError::new(format!(
                    "duplicate extension template id {:?}",
                    template.id
                )));
            }
        }
        let mut bindings = BTreeSet::new();
        for binding in &self.bindings {
            if binding.name.trim().is_empty() {
                return Err(ExtensionError::new(
                    "extension binding name must not be empty",
                ));
            }
            if !bindings.insert((binding.format, binding.name.as_str())) {
                return Err(ExtensionError::new(format!(
                    "duplicate binding {:?} for format {}",
                    binding.name, binding.format
                )));
            }
            match &binding.target {
                ExtensionTarget::Symbol { id } if !symbol_ids.contains(id.as_str()) => {
                    return Err(ExtensionError::new(format!(
                        "binding {:?} references unknown symbol {:?}",
                        binding.name, id
                    )));
                }
                ExtensionTarget::Template { id } if !template_ids.contains(id.as_str()) => {
                    return Err(ExtensionError::new(format!(
                        "binding {:?} references unknown template {:?}",
                        binding.name, id
                    )));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Error returned while validating or registering extension packs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionError {
    message: String,
}

impl ExtensionError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the human-readable error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ExtensionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ExtensionError {}

#[derive(Clone, Debug)]
struct PackMetadata {
    version: String,
}

#[derive(Clone, Debug)]
struct RegisteredBinding {
    pack_id: String,
    target: ExtensionTarget,
}

/// One resolved frontend binding and its pack metadata.
#[derive(Clone, Copy, Debug)]
pub struct ResolvedExtension<'a> {
    /// Pack that registered the binding.
    pub pack_id: &'a str,
    /// Pack version.
    pub pack_version: &'a str,
    /// Core target of the binding.
    pub target: &'a ExtensionTarget,
    /// Resolved symbol for symbol targets.
    pub symbol: Option<&'a ExtensionSymbol>,
    /// Resolved template for template targets.
    pub template: Option<&'a ExtensionTemplate>,
}

/// Immutable snapshot of validated extension packs and frontend bindings.
#[derive(Clone, Debug, Default)]
pub struct ExtensionRegistry {
    packs: BTreeMap<String, PackMetadata>,
    symbols: BTreeMap<String, ExtensionSymbol>,
    templates: BTreeMap<String, ExtensionTemplate>,
    bindings: BTreeMap<InputFormat, BTreeMap<String, RegisteredBinding>>,
}

impl ExtensionRegistry {
    /// Builds a registry from packs, rejecting duplicate packs, symbols, templates and bindings.
    pub fn new(packs: impl IntoIterator<Item = ExtensionPack>) -> Result<Self, ExtensionError> {
        let mut registry = Self::default();
        for pack in packs {
            pack.validate()?;
            if registry.packs.contains_key(&pack.id) {
                return Err(ExtensionError::new(format!(
                    "duplicate extension pack id {:?}",
                    pack.id
                )));
            }
            for symbol in &pack.symbols {
                if registry.symbols.contains_key(&symbol.id) {
                    return Err(ExtensionError::new(format!(
                        "symbol id {:?} is declared by more than one pack",
                        symbol.id
                    )));
                }
            }
            for template in &pack.templates {
                if registry.templates.contains_key(&template.id) {
                    return Err(ExtensionError::new(format!(
                        "template id {:?} is declared by more than one pack",
                        template.id
                    )));
                }
            }
            for binding in &pack.bindings {
                if registry
                    .bindings
                    .get(&binding.format)
                    .is_some_and(|format_bindings| format_bindings.contains_key(&binding.name))
                {
                    return Err(ExtensionError::new(format!(
                        "binding {:?} for format {} is already registered",
                        binding.name, binding.format
                    )));
                }
            }
            registry.packs.insert(
                pack.id.clone(),
                PackMetadata {
                    version: pack.version,
                },
            );
            for symbol in pack.symbols {
                registry.symbols.insert(symbol.id.clone(), symbol);
            }
            for template in pack.templates {
                registry.templates.insert(template.id.clone(), template);
            }
            for binding in pack.bindings {
                registry.bindings.entry(binding.format).or_default().insert(
                    binding.name,
                    RegisteredBinding {
                        pack_id: pack.id.clone(),
                        target: binding.target,
                    },
                );
            }
        }
        Ok(registry)
    }

    fn empty() -> Self {
        Self::default()
    }

    /// Returns all registered pack identifiers in deterministic order.
    pub fn pack_ids(&self) -> impl Iterator<Item = &str> {
        self.packs.keys().map(String::as_str)
    }

    /// Returns the version string of a registered pack.
    pub fn pack_version(&self, pack_id: &str) -> Option<&str> {
        self.packs.get(pack_id).map(|pack| pack.version.as_str())
    }

    /// Resolves a frontend binding by format and syntax name.
    pub fn resolve_binding(
        &self,
        format: InputFormat,
        name: &str,
    ) -> Option<ResolvedExtension<'_>> {
        let binding = self.bindings.get(&format)?.get(name)?;
        let pack_version = self.packs.get(&binding.pack_id)?.version.as_str();
        let (symbol, template) = match &binding.target {
            ExtensionTarget::Symbol { id } => (self.symbols.get(id), None),
            ExtensionTarget::Template { id } => (None, self.templates.get(id)),
            ExtensionTarget::Lap { .. } | ExtensionTarget::StretchyArrow { .. } => (None, None),
        };
        Some(ResolvedExtension {
            pack_id: binding.pack_id.as_str(),
            pack_version,
            target: &binding.target,
            symbol,
            template,
        })
    }

    /// Returns a registered symbol by identifier.
    pub fn symbol(&self, id: &str) -> Option<&ExtensionSymbol> {
        self.symbols.get(id)
    }

    /// Returns a registered template by identifier.
    pub fn template(&self, id: &str) -> Option<&ExtensionTemplate> {
        self.templates.get(id)
    }

    /// Resolves a frontend binding that targets a core symbol.
    pub fn resolve_symbol(&self, format: InputFormat, name: &str) -> Option<&ExtensionSymbol> {
        let resolved = self.resolve_binding(format, name)?;
        match resolved.target {
            ExtensionTarget::Symbol { .. } => resolved.symbol,
            ExtensionTarget::Template { .. }
            | ExtensionTarget::Lap { .. }
            | ExtensionTarget::StretchyArrow { .. } => None,
        }
    }

    /// Lowers a two-argument template into a canonical Math IR node.
    pub fn lower_template(
        &self,
        id: &str,
        numerator: IrNode,
        denominator: IrNode,
    ) -> Option<NodeKind> {
        match self.templates.get(id)?.body.as_ref()? {
            ExtensionTemplateBody::FencedFraction { left, right, bar } => {
                Some(NodeKind::Fraction {
                    numerator: Box::new(numerator),
                    denominator: Box::new(denominator),
                    bar: *bar,
                    thickness: None,
                    left: Some(*left),
                    right: Some(*right),
                    forced_display: None,
                })
            }
        }
    }
}

/// Returns the built-in extension packs in deterministic order.
pub fn builtin_packs() -> Vec<ExtensionPack> {
    vec![
        ExtensionPack {
            schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
            id: "amsmath".to_string(),
            version: "1".to_string(),
            description: "Selected amsmath math-mode bindings.".to_string(),
            symbols: Vec::new(),
            templates: Vec::new(),
            bindings: vec![
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "xrightarrow".to_string(),
                    target: ExtensionTarget::StretchyArrow { symbol: '→' },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "xleftarrow".to_string(),
                    target: ExtensionTarget::StretchyArrow { symbol: '←' },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "xleftrightarrow".to_string(),
                    target: ExtensionTarget::StretchyArrow { symbol: '↔' },
                },
            ],
        },
        ExtensionPack {
            schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
            id: "mathtools".to_string(),
            version: "1".to_string(),
            description: "Selected mathtools math-mode bindings.".to_string(),
            symbols: vec![
                ExtensionSymbol {
                    id: "mathtools.coloneqq".to_string(),
                    glyph: '≔',
                    role: MathRole::Relation,
                },
                ExtensionSymbol {
                    id: "mathtools.eqqcolon".to_string(),
                    glyph: '≕',
                    role: MathRole::Relation,
                },
                ExtensionSymbol {
                    id: "mathtools.dblcolon".to_string(),
                    glyph: '∷',
                    role: MathRole::Relation,
                },
                ExtensionSymbol {
                    id: "mathtools.vcentcolon".to_string(),
                    glyph: ':',
                    role: MathRole::Relation,
                },
            ],
            templates: Vec::new(),
            bindings: vec![
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "coloneqq".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.coloneqq".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "eqqcolon".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.eqqcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "dblcolon".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.dblcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "vcentcolon".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.vcentcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::UnicodeMath,
                    name: "≔".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.coloneqq".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::UnicodeMath,
                    name: "≕".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.eqqcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::UnicodeMath,
                    name: "∷".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.dblcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::TypstMath,
                    name: "≔".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.coloneqq".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::TypstMath,
                    name: "≕".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.eqqcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::TypstMath,
                    name: "∷".to_string(),
                    target: ExtensionTarget::Symbol {
                        id: "mathtools.dblcolon".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "mathclap".to_string(),
                    target: ExtensionTarget::Lap {
                        align: Alignment::Center,
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "mathllap".to_string(),
                    target: ExtensionTarget::Lap {
                        align: Alignment::Right,
                    },
                },
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "mathrlap".to_string(),
                    target: ExtensionTarget::Lap {
                        align: Alignment::Left,
                    },
                },
            ],
        },
        ExtensionPack {
            schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
            id: "common-math".to_string(),
            version: "1".to_string(),
            description: "Shared prototype template bindings across frontends.".to_string(),
            symbols: Vec::new(),
            templates: vec![ExtensionTemplate {
                id: "binom".to_string(),
                description: "Binomial coefficient without a fraction bar.".to_string(),
                body: Some(ExtensionTemplateBody::FencedFraction {
                    left: '(',
                    right: ')',
                    bar: false,
                }),
            }],
            bindings: vec![
                ExtensionBinding {
                    format: InputFormat::Tex,
                    name: "binom".to_string(),
                    target: ExtensionTarget::Template {
                        id: "binom".to_string(),
                    },
                },
                ExtensionBinding {
                    format: InputFormat::TypstMath,
                    name: "binom".to_string(),
                    target: ExtensionTarget::Template {
                        id: "binom".to_string(),
                    },
                },
            ],
        },
        ExtensionPack::new("tex-declarations", "0"),
    ]
}

/// Returns the immutable built-in extension registry.
pub fn builtin_registry() -> &'static ExtensionRegistry {
    static REGISTRY: OnceLock<ExtensionRegistry> = OnceLock::new();
    REGISTRY.get_or_init(|| match ExtensionRegistry::new(builtin_packs()) {
        Ok(registry) => registry,
        Err(_) => ExtensionRegistry::empty(),
    })
}
