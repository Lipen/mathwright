//! Internal built-in frontend bindings for selected TeX, Typst math and UnicodeMath notation.
//!
//! This module is an implementation detail of the input frontends.
//! User-defined notation lives in the bounded TeX preamble, not in external JSON packs.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use mathwright_ir::{Alignment, DelimiterSpec, IrNode, MathRole, NodeId, NodeKind, SourceSpan};

use crate::contract::InputFormat;
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits};

/// One built-in symbol target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionSymbol {
    pub id: String,
    pub glyph: char,
    pub role: MathRole,
}

/// Built-in template body kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtensionTemplateBody {
    /// Fraction with optional bar and fixed delimiters.
    FencedFraction { left: char, right: char, bar: bool },
}

/// One built-in template definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionTemplate {
    pub id: String,
    pub description: String,
    pub body: Option<ExtensionTemplateBody>,
}

/// Built-in core action targeted by a frontend binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtensionTarget {
    /// Reference a built-in symbol by id.
    Symbol { id: String },
    /// Reference a built-in template by id.
    Template { id: String },
    /// Lay out the body as a zero-width lap.
    Lap { align: Alignment },
    /// Stretch a glyph as an arrow over the body.
    StretchyArrow { symbol: char },
}

/// One built-in frontend binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionBinding {
    pub format: InputFormat,
    pub name: String,
    pub target: ExtensionTarget,
}

/// Built-in binding collection.
struct ExtensionPack {
    id: String,
    symbols: Vec<ExtensionSymbol>,
    templates: Vec<ExtensionTemplate>,
    bindings: Vec<ExtensionBinding>,
}

impl ExtensionPack {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            symbols: Vec::new(),
            templates: Vec::new(),
            bindings: Vec::new(),
        }
    }
}

/// Resolved built-in symbol binding.
#[derive(Clone, Debug)]
pub struct ResolvedExtension<'a> {
    pub pack_id: &'a str,
    pub target: &'a ExtensionTarget,
    pub symbol: Option<&'a ExtensionSymbol>,
}

/// Resolved fenced-fraction template body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedFencedFraction {
    pub left: char,
    pub right: char,
    pub bar: bool,
}

struct RegisteredBinding {
    pack_id: String,
    target: ExtensionTarget,
}

/// Immutable snapshot of built-in frontend bindings.
#[derive(Default)]
pub struct ExtensionRegistry {
    symbols: BTreeMap<String, ExtensionSymbol>,
    templates: BTreeMap<String, ExtensionTemplate>,
    bindings: BTreeMap<InputFormat, BTreeMap<String, RegisteredBinding>>,
}

impl ExtensionRegistry {
    fn new(packs: impl IntoIterator<Item = ExtensionPack>) -> Result<Self, String> {
        let mut registry = Self::default();
        let mut pack_ids = std::collections::BTreeSet::new();
        for pack in packs {
            if !pack_ids.insert(pack.id.clone()) {
                return Err(format!("duplicate built-in adapter id {:?}", pack.id));
            }
            for symbol in pack.symbols {
                if registry.symbols.contains_key(&symbol.id) {
                    return Err(format!("duplicate built-in symbol id {:?}", symbol.id));
                }
                registry.symbols.insert(symbol.id.clone(), symbol);
            }
            for template in pack.templates {
                if registry.templates.contains_key(&template.id) {
                    return Err(format!("duplicate built-in template id {:?}", template.id));
                }
                registry.templates.insert(template.id.clone(), template);
            }
            for binding in pack.bindings {
                let by_name = registry.bindings.entry(binding.format).or_default();
                if by_name.contains_key(&binding.name) {
                    return Err(format!(
                        "duplicate built-in binding {:?} for {}",
                        binding.name, binding.format
                    ));
                }
                by_name.insert(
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

    /// Resolves one frontend binding.
    pub fn resolve_binding(
        &self,
        format: InputFormat,
        name: &str,
    ) -> Option<ResolvedExtension<'_>> {
        let binding = self.bindings.get(&format)?.get(name)?;
        let symbol = match &binding.target {
            ExtensionTarget::Symbol { id } => self.symbols.get(id),
            ExtensionTarget::Template { .. }
            | ExtensionTarget::Lap { .. }
            | ExtensionTarget::StretchyArrow { .. } => None,
        };
        Some(ResolvedExtension {
            pack_id: &binding.pack_id,
            target: &binding.target,
            symbol,
        })
    }

    pub(crate) fn any_binding_starts_with(&self, format: InputFormat, prefix: &str) -> bool {
        self.bindings.get(&format).is_some_and(|bindings| {
            bindings
                .keys()
                .any(|name| name.len() > prefix.len() && name.starts_with(prefix))
        })
    }

    /// Resolves a frontend binding that targets a built-in symbol.
    pub fn resolve_symbol(&self, format: InputFormat, name: &str) -> Option<&ExtensionSymbol> {
        let resolved = self.resolve_binding(format, name)?;
        match resolved.target {
            ExtensionTarget::Symbol { .. } => resolved.symbol,
            _ => None,
        }
    }

    /// Resolves a built-in fenced-fraction template.
    pub(crate) fn resolve_fenced_fraction(&self, id: &str) -> Option<ResolvedFencedFraction> {
        let template = self.templates.get(id)?;
        match template.body.as_ref()? {
            ExtensionTemplateBody::FencedFraction { left, right, bar } => {
                Some(ResolvedFencedFraction {
                    left: *left,
                    right: *right,
                    bar: *bar,
                })
            }
        }
    }

    /// Lowers a two-argument built-in template into a canonical Math IR node.
    pub fn lower_template(
        &self,
        id: &str,
        numerator: IrNode,
        denominator: IrNode,
    ) -> Option<IrNode> {
        let mut next_id = max_node_id(&numerator).max(max_node_id(&denominator)) + 1;
        self.lower_template_with_span(
            id,
            vec![numerator, denominator],
            None,
            &InputLimits::default(),
            &mut next_id,
        )
        .ok()
        .flatten()
    }

    /// Lowers a built-in template with an explicit source span and expansion budget.
    pub fn lower_template_with_span(
        &self,
        id: &str,
        arguments: Vec<IrNode>,
        call_span: Option<SourceSpan>,
        limits: &InputLimits,
        next_id: &mut NodeId,
    ) -> Result<Option<IrNode>, InputError> {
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
        if 1 > limits.max_recursion_depth {
            return Err(with_span(InputError::limit_actual(
                InputLimitKind::RecursionDepth,
                limits.max_recursion_depth,
                1,
            )));
        }
        if 2 > limits.max_nodes {
            return Err(with_span(InputError::limit_actual(
                InputLimitKind::Nodes,
                limits.max_nodes,
                2,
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
                let (Some(numerator), Some(denominator)) = (iter.next(), iter.next()) else {
                    return Err(with_span(InputError::new(
                        "invalid_argument",
                        format!("extension template {id:?} is missing arguments"),
                    )));
                };
                let outer_id = *next_id;
                *next_id += 1;
                let fraction_id = *next_id;
                *next_id += 1;
                let mut fraction = IrNode::new(
                    fraction_id,
                    NodeKind::Fraction {
                        numerator: Box::new(numerator),
                        denominator: Box::new(denominator),
                    },
                );
                fraction.presentation.bar = Some(*bar);
                fraction.span = call_span;
                let mut fenced = IrNode::new(
                    outer_id,
                    NodeKind::Fenced {
                        left: DelimiterSpec::new(Some(*left)),
                        body: Box::new(fraction),
                        right: DelimiterSpec::new(Some(*right)),
                        middle: Vec::new(),
                    },
                );
                fenced.span = call_span;
                Ok(Some(fenced))
            }
        }
    }
}

fn max_node_id(node: &IrNode) -> NodeId {
    let mut max = node.id;
    node.visit(&mut |child| max = max.max(child.id));
    max
}

/// Returns the built-in frontend bindings in deterministic order.
fn builtin_packs() -> Vec<ExtensionPack> {
    let mut amsmath = ExtensionPack::new("amsmath");
    amsmath.bindings = vec![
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
    ];

    let mut mathtools = ExtensionPack::new("mathtools");
    mathtools.symbols = vec![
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
    ];
    mathtools.bindings = vec![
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
            format: InputFormat::AsciiMath,
            name: "coloneqq".to_string(),
            target: ExtensionTarget::Symbol {
                id: "mathtools.coloneqq".to_string(),
            },
        },
        ExtensionBinding {
            format: InputFormat::AsciiMath,
            name: "eqqcolon".to_string(),
            target: ExtensionTarget::Symbol {
                id: "mathtools.eqqcolon".to_string(),
            },
        },
        ExtensionBinding {
            format: InputFormat::AsciiMath,
            name: "dblcolon".to_string(),
            target: ExtensionTarget::Symbol {
                id: "mathtools.dblcolon".to_string(),
            },
        },
        ExtensionBinding {
            format: InputFormat::AsciiMath,
            name: "≔".to_string(),
            target: ExtensionTarget::Symbol {
                id: "mathtools.coloneqq".to_string(),
            },
        },
        ExtensionBinding {
            format: InputFormat::AsciiMath,
            name: "≕".to_string(),
            target: ExtensionTarget::Symbol {
                id: "mathtools.eqqcolon".to_string(),
            },
        },
        ExtensionBinding {
            format: InputFormat::AsciiMath,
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
    ];

    let mut common = ExtensionPack::new("common-math");
    common.templates = vec![ExtensionTemplate {
        id: "binom".to_string(),
        description: "Binomial coefficient without a fraction bar.".to_string(),
        body: Some(ExtensionTemplateBody::FencedFraction {
            left: '(',
            right: ')',
            bar: false,
        }),
    }];
    common.bindings = vec![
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
    ];

    vec![amsmath, mathtools, common]
}

/// Returns the immutable built-in extension registry.
pub fn builtin_registry() -> &'static ExtensionRegistry {
    static REGISTRY: LazyLock<ExtensionRegistry> =
        LazyLock::new(|| match ExtensionRegistry::new(builtin_packs()) {
            Ok(registry) => registry,
            Err(_) => ExtensionRegistry::empty(),
        });
    &REGISTRY
}
