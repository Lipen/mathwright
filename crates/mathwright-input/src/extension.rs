//! Format-neutral extension pack registry and declarative frontend bindings.
//!
//! Core symbols, templates and layout actions are described independently of any one input syntax.
//! Frontend bindings map a command or function name in a format to a core target.
//! Built-in packs are immutable snapshots and can be serialized as JSON with the
//! `mathwright-extension-pack/1` schema.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::OnceLock;

use mathwright_ir::{Alignment, IrNode, MathRole, NodeKind, SourceSpan};
use serde::{Deserialize, Serialize};

use crate::contract::InputFormat;
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits};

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
    /// Delegates expansion to another template in the same pack.
    TemplateCall {
        /// Target template identifier.
        template: String,
        /// Indices into the caller arguments passed to the target template.
        arguments: Vec<usize>,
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

/// Dependency on another extension pack by exact id and version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionDependency {
    /// Required pack identifier.
    pub id: String,
    /// Required exact pack version.
    pub version: String,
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
    /// Pack dependencies resolved by exact id and version.
    #[serde(default)]
    pub dependencies: Vec<ExtensionDependency>,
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

fn validate_template_graph(templates: &[ExtensionTemplate]) -> Result<(), ExtensionError> {
    let by_id: BTreeMap<&str, &ExtensionTemplate> = templates
        .iter()
        .map(|template| (template.id.as_str(), template))
        .collect();
    let mut memo: BTreeMap<&str, usize> = BTreeMap::new();
    let mut stack: Vec<&str> = Vec::new();
    for template in templates {
        validate_template(template, &by_id, &mut memo, &mut stack)?;
    }
    Ok(())
}

fn validate_template<'a>(
    template: &'a ExtensionTemplate,
    templates: &BTreeMap<&'a str, &'a ExtensionTemplate>,
    memo: &mut BTreeMap<&'a str, usize>,
    stack: &mut Vec<&'a str>,
) -> Result<usize, ExtensionError> {
    let id = template.id.as_str();
    if let Some(arity) = memo.get(id) {
        return Ok(*arity);
    }
    if let Some(position) = stack.iter().position(|entry| *entry == id) {
        let mut chain: Vec<&str> = stack[position..].to_vec();
        chain.push(id);
        return Err(ExtensionError::new(format!(
            "extension template cycle: {}",
            chain.join(" -> ")
        )));
    }
    stack.push(id);
    let Some(body) = template.body.as_ref() else {
        stack.pop();
        memo.insert(id, 0);
        return Ok(0);
    };
    let arity = match body {
        ExtensionTemplateBody::FencedFraction { .. } => 2,
        ExtensionTemplateBody::TemplateCall {
            template: target_id,
            arguments,
        } => {
            let Some(target) = templates.get(target_id.as_str()) else {
                stack.pop();
                return Err(ExtensionError::new(format!(
                    "template {id:?} references unknown template {target_id:?}"
                )));
            };
            if target.body.is_none() {
                stack.pop();
                return Err(ExtensionError::new(format!(
                    "template {id:?} calls template {target_id:?} without a declarative body"
                )));
            }
            let target_arity = validate_template(target, templates, memo, stack)?;
            let mut seen = BTreeSet::new();
            let valid_permutation = arguments.len() == target_arity
                && arguments
                    .iter()
                    .all(|index| *index < target_arity && seen.insert(*index));
            if !valid_permutation {
                stack.pop();
                return Err(ExtensionError::new(format!(
                    "template {id:?} must pass a permutation of 0..{target_arity} to {target_id:?}"
                )));
            }
            target_arity
        }
    };
    stack.pop();
    memo.insert(id, arity);
    Ok(arity)
}

impl ExtensionPack {
    /// Creates an empty pack with the current schema version.
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            schema_version: EXTENSION_PACK_SCHEMA_VERSION.to_string(),
            id: id.into(),
            version: version.into(),
            description: String::new(),
            dependencies: Vec::new(),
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
        let mut dependency_ids = BTreeSet::new();
        for dependency in &self.dependencies {
            if dependency.id.trim().is_empty() {
                return Err(ExtensionError::new(
                    "extension dependency id must not be empty",
                ));
            }
            if dependency.version.trim().is_empty() {
                return Err(ExtensionError::new(
                    "extension dependency version must not be empty",
                ));
            }
            if dependency.id == self.id {
                return Err(ExtensionError::new(format!(
                    "extension pack {:?} must not depend on itself",
                    self.id
                )));
            }
            if !dependency_ids.insert(dependency.id.as_str()) {
                return Err(ExtensionError::new(format!(
                    "duplicate dependency {:?} in pack {:?}",
                    dependency.id, self.id
                )));
            }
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
        validate_template_graph(&self.templates)?;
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
    dependencies: Vec<ExtensionDependency>,
}

#[derive(Clone, Debug)]
struct RegisteredBinding {
    pack_id: String,
    target: ExtensionTarget,
}

fn validate_pack_dependency_cycles(
    packs: &BTreeMap<String, PackMetadata>,
) -> Result<(), ExtensionError> {
    let mut visited = BTreeSet::new();
    let mut stack = Vec::new();
    for pack_id in packs.keys() {
        visit_pack_dependency(pack_id, packs, &mut visited, &mut stack)?;
    }
    Ok(())
}

fn visit_pack_dependency<'a>(
    pack_id: &'a str,
    packs: &'a BTreeMap<String, PackMetadata>,
    visited: &mut BTreeSet<&'a str>,
    stack: &mut Vec<&'a str>,
) -> Result<(), ExtensionError> {
    if visited.contains(pack_id) {
        return Ok(());
    }
    if let Some(position) = stack.iter().position(|entry| *entry == pack_id) {
        let mut chain: Vec<&str> = stack[position..].to_vec();
        chain.push(pack_id);
        return Err(ExtensionError::new(format!(
            "extension pack dependency cycle: {}",
            chain.join(" -> ")
        )));
    }
    stack.push(pack_id);
    if let Some(metadata) = packs.get(pack_id) {
        for dependency in &metadata.dependencies {
            visit_pack_dependency(&dependency.id, packs, visited, stack)?;
        }
    }
    stack.pop();
    visited.insert(pack_id);
    Ok(())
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
    fingerprint: u64,
}

/// Resolved fenced-fraction template body and argument permutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedFencedFraction {
    pub(crate) left: char,
    pub(crate) right: char,
    pub(crate) bar: bool,
    pub(crate) arguments: Vec<usize>,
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
                    dependencies: pack.dependencies,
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
        for (pack_id, metadata) in &registry.packs {
            for dependency in &metadata.dependencies {
                let Some(target) = registry.packs.get(&dependency.id) else {
                    return Err(ExtensionError::new(format!(
                        "pack {pack_id:?} depends on missing pack {:?}",
                        dependency.id
                    )));
                };
                if target.version != dependency.version {
                    return Err(ExtensionError::new(format!(
                        "pack {pack_id:?} requires pack {:?} version {:?}, found {:?}",
                        dependency.id, dependency.version, target.version
                    )));
                }
            }
        }
        validate_pack_dependency_cycles(&registry.packs)?;
        registry.fingerprint = registry.compute_fingerprint();
        Ok(registry)
    }

    /// Returns a deterministic fingerprint of the registered packs and bindings.
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    fn compute_fingerprint(&self) -> u64 {
        fn mix(hash: &mut u64, bytes: &[u8]) {
            for byte in bytes {
                *hash ^= u64::from(*byte);
                *hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        let mut hash = 0xcbf29ce484222325u64;
        mix(&mut hash, b"packs\0");
        for (id, metadata) in &self.packs {
            mix(&mut hash, id.as_bytes());
            mix(&mut hash, b"\0");
            mix(&mut hash, metadata.version.as_bytes());
            mix(&mut hash, b"\0");
            for dependency in &metadata.dependencies {
                mix(&mut hash, dependency.id.as_bytes());
                mix(&mut hash, b"\0");
                mix(&mut hash, dependency.version.as_bytes());
                mix(&mut hash, b"\0");
            }
        }
        mix(&mut hash, b"symbols\0");
        for (id, symbol) in &self.symbols {
            mix(&mut hash, id.as_bytes());
            if let Ok(json) = serde_json::to_vec(symbol) {
                mix(&mut hash, &json);
            }
        }
        mix(&mut hash, b"templates\0");
        for (id, template) in &self.templates {
            mix(&mut hash, id.as_bytes());
            if let Ok(json) = serde_json::to_vec(template) {
                mix(&mut hash, &json);
            }
        }
        mix(&mut hash, b"bindings\0");
        for (format, bindings) in &self.bindings {
            mix(&mut hash, format.as_str().as_bytes());
            mix(&mut hash, b"\0");
            for (name, binding) in bindings {
                mix(&mut hash, name.as_bytes());
                mix(&mut hash, b"\0");
                mix(&mut hash, binding.pack_id.as_bytes());
                mix(&mut hash, b"\0");
                if let Ok(json) = serde_json::to_vec(&binding.target) {
                    mix(&mut hash, &json);
                }
            }
        }
        hash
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

    pub(crate) fn resolve_fenced_fraction(&self, id: &str) -> Option<ResolvedFencedFraction> {
        let mut stack = Vec::new();
        self.resolve_fenced_fraction_inner(id, &mut stack)
    }

    fn resolve_fenced_fraction_inner(
        &self,
        id: &str,
        stack: &mut Vec<String>,
    ) -> Option<ResolvedFencedFraction> {
        if stack.iter().any(|entry| entry == id) {
            return None;
        }
        let template = self.templates.get(id)?;
        let body = template.body.as_ref()?;
        stack.push(id.to_string());
        let result = match body {
            ExtensionTemplateBody::FencedFraction { left, right, bar } => {
                Some(ResolvedFencedFraction {
                    left: *left,
                    right: *right,
                    bar: *bar,
                    arguments: vec![0, 1],
                })
            }
            ExtensionTemplateBody::TemplateCall {
                template: target,
                arguments: indices,
            } => self
                .resolve_fenced_fraction_inner(target, stack)
                .and_then(|target| {
                    let mut arguments = Vec::with_capacity(target.arguments.len());
                    for &argument in &target.arguments {
                        arguments.push(*indices.get(argument)?);
                    }
                    Some(ResolvedFencedFraction {
                        left: target.left,
                        right: target.right,
                        bar: target.bar,
                        arguments,
                    })
                }),
        };
        stack.pop();
        result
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
        self.lower_template_with_span(
            id,
            vec![numerator, denominator],
            None,
            &InputLimits::default(),
        )
        .ok()
        .flatten()
    }

    /// Lowers a template with an explicit source span and expansion budget.
    pub fn lower_template_with_span(
        &self,
        id: &str,
        arguments: Vec<IrNode>,
        call_span: Option<SourceSpan>,
        limits: &InputLimits,
    ) -> Result<Option<NodeKind>, InputError> {
        let mut active = Vec::new();
        let mut nodes = 0u64;
        self.lower_template_inner(id, arguments, call_span, limits, 1, &mut nodes, &mut active)
    }

    #[allow(clippy::too_many_arguments)]
    fn lower_template_inner(
        &self,
        id: &str,
        arguments: Vec<IrNode>,
        call_span: Option<SourceSpan>,
        limits: &InputLimits,
        depth: u64,
        nodes: &mut u64,
        active: &mut Vec<String>,
    ) -> Result<Option<NodeKind>, InputError> {
        let with_span = |error: InputError| match call_span {
            Some(span) => error.with_span(span),
            None => error,
        };
        let Some(template) = self.templates.get(id) else {
            return Ok(None);
        };
        let Some(body) = template.body.as_ref() else {
            return Ok(None);
        };
        if active.iter().any(|active_id| active_id == id) {
            return Err(with_span(InputError::new(
                "invalid_argument",
                format!("extension template cycle at {id:?}"),
            )));
        }
        if depth > limits.max_recursion_depth {
            return Err(with_span(InputError::limit_actual(
                InputLimitKind::RecursionDepth,
                limits.max_recursion_depth,
                depth,
            )));
        }
        *nodes = nodes.saturating_add(1);
        if *nodes > limits.max_nodes {
            return Err(with_span(InputError::limit_actual(
                InputLimitKind::Nodes,
                limits.max_nodes,
                *nodes,
            )));
        }
        match body {
            ExtensionTemplateBody::FencedFraction { left, right, bar } => {
                if arguments.len() != 2 {
                    return Err(with_span(InputError::new(
                        "invalid_argument",
                        format!(
                            "extension template {id:?} expects 2 arguments, got {}",
                            arguments.len()
                        ),
                    )));
                }
                let mut iter = arguments.into_iter();
                let Some(numerator) = iter.next() else {
                    return Err(with_span(InputError::new(
                        "invalid_argument",
                        format!("extension template {id:?} is missing its numerator"),
                    )));
                };
                let Some(denominator) = iter.next() else {
                    return Err(with_span(InputError::new(
                        "invalid_argument",
                        format!("extension template {id:?} is missing its denominator"),
                    )));
                };
                Ok(Some(NodeKind::Fraction {
                    numerator: Box::new(numerator),
                    denominator: Box::new(denominator),
                    bar: *bar,
                    thickness: None,
                    left: Some(*left),
                    right: Some(*right),
                    forced_display: None,
                }))
            }
            ExtensionTemplateBody::TemplateCall {
                template: target,
                arguments: indices,
            } => {
                if arguments.len() != indices.len() {
                    return Err(with_span(InputError::new(
                        "invalid_argument",
                        format!(
                            "extension template {id:?} expects {} arguments, got {}",
                            indices.len(),
                            arguments.len()
                        ),
                    )));
                }
                let mut nested = Vec::with_capacity(indices.len());
                for &index in indices {
                    let Some(argument) = arguments.get(index) else {
                        return Err(with_span(InputError::new(
                            "invalid_argument",
                            format!(
                                "extension template {id:?} references missing argument {index}"
                            ),
                        )));
                    };
                    nested.push(argument.clone());
                }
                active.push(id.to_string());
                let result = self.lower_template_inner(
                    target,
                    nested,
                    call_span,
                    limits,
                    depth + 1,
                    nodes,
                    active,
                );
                active.pop();
                result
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
            dependencies: Vec::new(),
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
            dependencies: Vec::new(),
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
            dependencies: Vec::new(),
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
