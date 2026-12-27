//! Benchmark-only stateful partial Math IR prototype.
//!
//! It consumes appended source bytes with a lexical scanner, caches completed top-level
//! chunks, reparses only the trailing chunk and rebuilds a valid `MathIrDocument`.
//! The prototype is not public API and does not change the shipping parsers.

#![allow(clippy::result_large_err)]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use mathwright_core::{
    Engine, IncompletePart, InputFormat, IrNode, LayoutOptions, MathIrDocument, MathRole, NodeKind,
    SourceSpan,
};
use mathwright_input::{InputLimits, ParseOptions, parse_partial_with_format, parse_with_format};
use mathwright_ir::SourceMapEntry;
use serde_json::Value;

const LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

fn main() -> Result<(), String> {
    let engine = engine();
    let corpus = load_corpus()?;
    let equivalence = check_equivalence(&engine, &corpus)?;
    println!(
        "stateful partial IR: formulas={} frames={} mismatches={} fallback_frames={}",
        equivalence.formulas,
        equivalence.frames,
        equivalence.mismatches,
        equivalence.fallback_frames
    );
    if equivalence.mismatches > 0 {
        for mismatch in equivalence.first_mismatches.iter().take(8) {
            println!("MISMATCH {mismatch}");
        }
        return Err("stateful IR disagrees with stateless IR".to_string());
    }
    let timing = measure(&engine, &corpus)?;
    println!(
        "timing: frames={} repeats={} stateless_total_p50={:.3}us p95={:.3}us stateful_total_p50={:.3}us p95={:.3}us",
        timing.frames,
        timing.repeats,
        ns_to_us(timing.stateless_total_p50),
        ns_to_us(timing.stateless_total_p95),
        ns_to_us(timing.stateful_total_p50),
        ns_to_us(timing.stateful_total_p95),
    );
    println!(
        "frontend: stateless_p50={:.3}us p95={:.3}us stateful_p50={:.3}ns p95={:.3}ns",
        ns_to_us(timing.stateless_parse_p50),
        ns_to_us(timing.stateless_parse_p95),
        timing.stateful_parse_p50,
        timing.stateful_parse_p95,
    );
    println!(
        "work: stateless_bytes={} stateful_bytes={} ratio={:.2} nodes={} map={}",
        timing.stateless_bytes,
        timing.stateful_bytes,
        timing.stateless_bytes as f64 / timing.stateful_bytes.max(1) as f64,
        timing.nodes,
        timing.source_map,
    );
    Ok(())
}

fn ns_to_us(ns: u64) -> f64 {
    ns as f64 / 1000.0
}

fn engine() -> Engine {
    let data: Arc<[u8]> = Arc::from(LM_MATH);
    let mut engine = Engine::new();
    let id = engine
        .register_math_font("lm-math", data)
        .unwrap_or_else(|error| panic!("font registration failed: {error:?}"));
    engine
        .set_default_math_font(id)
        .unwrap_or_else(|error| panic!("default font failed: {error:?}"));
    engine
}

struct Formula {
    format: InputFormat,
    source: String,
    display: bool,
}

fn load_corpus() -> Result<Vec<Formula>, String> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("corpus");
    let mut paths = std::fs::read_dir(&directory)
        .map_err(|error| error.to_string())?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("tex"));
    paths.sort();
    let mut formulas = Vec::new();
    for path in paths {
        let raw = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let (source, display) = if let Some(rest) = raw.strip_prefix("% inline\n") {
            (rest.trim(), false)
        } else if let Some(rest) = raw.strip_prefix("% display\n") {
            (rest.trim(), true)
        } else {
            (raw.trim(), true)
        };
        formulas.push(Formula {
            format: InputFormat::Tex,
            source: source.to_string(),
            display,
        });
    }
    for source in typst_corpus() {
        formulas.push(Formula {
            format: InputFormat::TypstMath,
            source: source.to_string(),
            display: true,
        });
    }
    Ok(formulas)
}

fn typst_corpus() -> &'static [&'static str] {
    &[
        "frac(a + b, c)",
        "frac(a, b, style: \"vertical\")",
        "sqrt(x)",
        "root(3, x^2 + y)",
        "binom(n, k)",
        "lr((frac(a, b)))",
        "lr((frac(a, b)), size: #150%)",
        "abs(x)",
        "norm(x)",
        "floor(x)",
        "ceil(x)",
        "hat(x)",
        "dot.double(x)",
        "arrow.l.r(x)",
        "underline(x)",
        "overline(x)",
        "overbracket(x)",
        "overparen(x)",
        "overshell(x)",
        "accent(x, hat)",
        "underbrace(x, \"note\")",
        "overbrace(x)",
        "attach(Pi, t: alpha, b: beta, tl: 1, tr: 2, bl: 3, br: 4)",
        "stretch(|, size: #150%)",
        "mid(|)",
        "cancel(x, inverted: #true, cross: #true)",
        "class(\"relation\", x)",
        "op(\"sin\", limits: #true)",
        "limits(x)",
        "display(x, cramped: #true)",
        "upright(x)",
        "serif(x)",
        "script(x)",
        "mat(delim: \"[\", align: #center, augment: #1, gap: #1em, row-gap: #0.5em, column-gap: #1em, a, b; c, d)",
        "vec(delim: #none, a, b)",
        "cases(delim: \"[\", reverse: #true, gap: #0.5em, x, y)",
        "cases(x > 0, x; -x, x <= 0)",
        "#text(fill: #red, x + 1)",
        "#text(fill: \"#2563eb\")[a + b]",
        "$a + b$",
        "sum_(i = 1)^n i^2",
        "integral_0^1 x^2",
        "\"hello\" + a + /* comment */ b",
        "sum_(i = 1)^n i^2 + integral_0^1 x^2",
    ]
}

struct Equivalence {
    formulas: usize,
    frames: usize,
    mismatches: usize,
    fallback_frames: usize,
    first_mismatches: Vec<String>,
}

fn check_equivalence(engine: &Engine, corpus: &[Formula]) -> Result<Equivalence, String> {
    let mut result = Equivalence {
        formulas: 0,
        frames: 0,
        mismatches: 0,
        fallback_frames: 0,
        first_mismatches: Vec::new(),
    };
    for formula in corpus {
        result.formulas += 1;
        let mut session = StatefulSession::new(formula.format, formula.display);
        let mut previous = 0usize;
        for (index, _) in formula
            .source
            .char_indices()
            .chain(std::iter::once((formula.source.len(), '\0')))
        {
            let prefix = &formula.source[..index];
            session.append(&formula.source[previous..index]);
            previous = index;
            result.frames += 1;
            if session.scanner.is_blocked() {
                result.fallback_frames += 1;
            }
            let stateful = match session.build() {
                Ok(build) => build,
                Err(error) => {
                    result.mismatches += 1;
                    if result.first_mismatches.len() < 16 {
                        result.first_mismatches.push(format!(
                            "{:?} prefix {prefix:?}: stateful failed: {error}",
                            formula.format
                        ));
                    }
                    continue;
                }
            };
            let stateless = match parse_partial_with_format(
                prefix.as_bytes(),
                formula.format,
                &ParseOptions {
                    display: formula.display,
                },
                &InputLimits::default(),
            ) {
                Ok(parsed) => parsed,
                Err(error) => {
                    result.mismatches += 1;
                    if result.first_mismatches.len() < 16 {
                        result.first_mismatches.push(format!(
                            "{:?} prefix {prefix:?}: stateless failed: {error:?}",
                            formula.format
                        ));
                    }
                    continue;
                }
            };
            let stateful_json = semantic_json(&stateful.document)?;
            let stateless_json = semantic_json(&stateless.parsed.document)?;
            if stateful_json != stateless_json {
                result.mismatches += 1;
                if result.first_mismatches.len() < 16 {
                    result.first_mismatches.push(format!(
                        "{:?} prefix {prefix:?}: IR differs {}",
                        formula.format,
                        first_diff(&stateful_json, &stateless_json)
                    ));
                }
                continue;
            }
            if stateful.complete != stateless.complete
                || stateful.incomplete != stateless.incomplete
            {
                result.mismatches += 1;
                if result.first_mismatches.len() < 16 {
                    result.first_mismatches.push(format!(
                        "{:?} prefix {prefix:?}: markers differ stateful={:?} stateless={:?}",
                        formula.format, stateful.incomplete, stateless.incomplete
                    ));
                }
                continue;
            }
            let mut stateful_layout = engine
                .layout_ir(
                    &stateful.document,
                    LayoutOptions {
                        display: formula.display,
                    },
                )
                .map_err(|error| format!("stateful layout failed: {error:?}"))?;
            if let Some(group) = stateful_layout.scene.groups.first_mut() {
                group.tex = Some(Arc::from(prefix));
            }
            let stateless_layout = engine
                .layout_partial(
                    prefix.as_bytes(),
                    formula.format,
                    LayoutOptions {
                        display: formula.display,
                    },
                )
                .map_err(|error| format!("stateless layout failed: {error:?}"))?;
            if !layout_equivalent(&stateful_layout, &stateless_layout.output) {
                result.mismatches += 1;
                if result.first_mismatches.len() < 16 {
                    result.first_mismatches.push(format!(
                        "{:?} prefix {prefix:?}: layout differs scene={} warnings={} diagnostics={}",
                        formula.format,
                        stateful_layout.scene == stateless_layout.output.scene,
                        stateful_layout.warnings == stateless_layout.output.warnings,
                        stateful_layout.diagnostics == stateless_layout.output.diagnostics,
                    ));
                }
            }
        }
    }
    Ok(result)
}

struct Timing {
    frames: usize,
    repeats: usize,
    stateless_total_p50: u64,
    stateless_total_p95: u64,
    stateful_total_p50: u64,
    stateful_total_p95: u64,
    stateless_parse_p50: u64,
    stateless_parse_p95: u64,
    stateful_parse_p50: u64,
    stateful_parse_p95: u64,
    stateless_bytes: usize,
    stateful_bytes: usize,
    nodes: usize,
    source_map: usize,
}

fn measure(engine: &Engine, corpus: &[Formula]) -> Result<Timing, String> {
    const REPEATS: usize = 3;
    let mut stateless_total = Vec::new();
    let mut stateful_total = Vec::new();
    let mut stateless_parse = Vec::new();
    let mut stateful_parse = Vec::new();
    let mut stateless_bytes = 0usize;
    let mut stateful_bytes = 0usize;
    let mut nodes = 0usize;
    let mut source_map = 0usize;
    let mut frames = 0usize;
    for repeat in 0..REPEATS {
        for formula in corpus {
            let mut session = StatefulSession::new(formula.format, formula.display);
            let mut previous = 0usize;
            for (index, _) in formula
                .source
                .char_indices()
                .chain(std::iter::once((formula.source.len(), '\0')))
            {
                let prefix = &formula.source[..index];
                let started = Instant::now();
                session.append(&formula.source[previous..index]);
                let stateful = session.build()?;
                stateful_parse.push(started.elapsed().as_nanos() as u64);
                previous = index;
                let started = Instant::now();
                let _layout = engine
                    .layout_ir(
                        &stateful.document,
                        LayoutOptions {
                            display: formula.display,
                        },
                    )
                    .map_err(|error| format!("stateful layout failed: {error:?}"))?;
                stateful_total.push(
                    stateful_parse.last().copied().unwrap_or(0)
                        + started.elapsed().as_nanos() as u64,
                );
                let started = Instant::now();
                let parsed = parse_partial_with_format(
                    prefix.as_bytes(),
                    formula.format,
                    &ParseOptions {
                        display: formula.display,
                    },
                    &InputLimits::default(),
                )
                .map_err(|error| format!("stateless parse failed: {error:?}"))?;
                stateless_parse.push(started.elapsed().as_nanos() as u64);
                let started = Instant::now();
                let _layout = engine
                    .layout_ir(
                        &parsed.parsed.document,
                        LayoutOptions {
                            display: formula.display,
                        },
                    )
                    .map_err(|error| format!("stateless layout failed: {error:?}"))?;
                stateless_total.push(
                    stateless_parse.last().copied().unwrap_or(0)
                        + started.elapsed().as_nanos() as u64,
                );
                if repeat == 0 {
                    frames += 1;
                    stateless_bytes += prefix.len();
                    stateful_bytes += session.parser_bytes;
                    nodes += count_nodes(&stateful.document.expression);
                    source_map += stateful.document.source_map.len();
                }
            }
        }
    }
    Ok(Timing {
        frames,
        repeats: REPEATS,
        stateless_total_p50: percentile(&mut stateless_total, 0.50),
        stateless_total_p95: percentile(&mut stateless_total, 0.95),
        stateful_total_p50: percentile(&mut stateful_total, 0.50),
        stateful_total_p95: percentile(&mut stateful_total, 0.95),
        stateless_parse_p50: percentile(&mut stateless_parse, 0.50),
        stateless_parse_p95: percentile(&mut stateless_parse, 0.95),
        stateful_parse_p50: percentile(&mut stateful_parse, 0.50),
        stateful_parse_p95: percentile(&mut stateful_parse, 0.95),
        stateless_bytes,
        stateful_bytes,
        nodes,
        source_map,
    })
}

fn percentile(values: &mut [u64], ratio: f64) -> u64 {
    if values.is_empty() {
        return 0;
    }
    values.sort_unstable();
    let index = ((values.len().saturating_sub(1)) as f64 * ratio).round() as usize;
    values[index]
}

fn layout_equivalent(
    left: &mathwright_core::LayoutOutput,
    right: &mathwright_core::LayoutOutput,
) -> bool {
    if left.scene != right.scene
        || left.warnings != right.warnings
        || left.diagnostics != right.diagnostics
    {
        return false;
    }
    let mut left_model = left.model.clone();
    let mut right_model = right.model.clone();
    for block in &mut left_model.blocks {
        block.ir_node = None;
    }
    for block in &mut right_model.blocks {
        block.ir_node = None;
    }
    for span in &mut left_model.source_spans {
        span.ir_node = None;
    }
    for span in &mut right_model.source_spans {
        span.ir_node = None;
    }
    left_model == right_model
}

fn count_nodes(node: &IrNode) -> usize {
    let mut count = 1;
    visit_children(node, &mut |child| count += count_nodes(child));
    count
}

struct StatefulBuild {
    document: MathIrDocument,
    complete: bool,
    incomplete: Vec<IncompletePart>,
}

struct StatefulSession {
    format: InputFormat,
    display: bool,
    source: String,
    scanner: Scanner,
    cached_len: usize,
    prefix_nodes: Vec<IrNode>,
    boundaries: Vec<usize>,
    parser_bytes: usize,
}

impl StatefulSession {
    fn new(format: InputFormat, display: bool) -> Self {
        Self {
            format,
            display,
            source: String::new(),
            scanner: Scanner::new(format),
            cached_len: 0,
            prefix_nodes: Vec::new(),
            boundaries: Vec::new(),
            parser_bytes: 0,
        }
    }

    fn append(&mut self, fragment: &str) {
        if fragment.is_empty() {
            return;
        }
        let old_len = self.source.len();
        self.source.push_str(fragment);
        self.scanner.feed(&self.source, old_len);
    }

    fn build(&mut self) -> Result<StatefulBuild, String> {
        self.parser_bytes = 0;
        if self.scanner.needs_full_parse()
            || (self.cached_len == 0 && self.scanner.checkpoint_value() == 0)
        {
            return self.build_full();
        }
        let target = self.scanner.checkpoint_value();
        if target > self.cached_len {
            let segment = &self.source[self.cached_len..target];
            match parse_with_format(
                segment.as_bytes(),
                self.format,
                &ParseOptions {
                    display: self.display,
                },
                &InputLimits::default(),
            ) {
                Ok(parsed) => {
                    let mut nodes = flatten_root(parsed.document.expression);
                    shift_nodes(&mut nodes, self.cached_len);
                    self.prefix_nodes.extend(nodes);
                    self.boundaries.push(self.prefix_nodes.len());
                    self.cached_len = target;
                    self.parser_bytes += segment.len();
                }
                Err(_) => {
                    self.scanner.set_blocked();
                    return self.build();
                }
            }
        }
        let tail_start = self.cached_len;
        let tail = &self.source[tail_start..];
        let (tail_nodes, complete, incomplete) = if tail.is_empty() {
            (Vec::new(), true, Vec::new())
        } else {
            let parsed = match parse_partial_with_format(
                tail.as_bytes(),
                self.format,
                &ParseOptions {
                    display: self.display,
                },
                &InputLimits::default(),
            ) {
                Ok(parsed) => parsed,
                Err(_) => return self.build_full(),
            };
            self.parser_bytes += tail.len();
            let mut nodes = flatten_root(parsed.parsed.document.expression);
            shift_nodes(&mut nodes, tail_start);
            let mut incomplete = parsed.incomplete;
            for part in &mut incomplete {
                if let Some(span) = &mut part.span {
                    span.start += tail_start;
                    span.end += tail_start;
                }
            }
            (nodes, parsed.complete, incomplete)
        };
        let mut children = self.prefix_nodes.clone();
        let tail_boundary = if tail_nodes.is_empty() {
            None
        } else {
            Some(children.len())
        };
        children.extend(tail_nodes);
        if self.format == InputFormat::Tex {
            for &boundary in &self.boundaries {
                normalize_boundary(&mut children, boundary);
            }
            if let Some(boundary) = tail_boundary {
                normalize_boundary(&mut children, boundary);
            }
        }
        let document = compose_document(children, &self.source, self.format, self.display)?;
        Ok(StatefulBuild {
            document,
            complete,
            incomplete,
        })
    }

    fn build_full(&mut self) -> Result<StatefulBuild, String> {
        let parsed = parse_partial_with_format(
            self.source.as_bytes(),
            self.format,
            &ParseOptions {
                display: self.display,
            },
            &InputLimits::default(),
        )
        .map_err(|error| format!("{error:?}"))?;
        self.parser_bytes = self.source.len();
        Ok(StatefulBuild {
            document: parsed.parsed.document,
            complete: parsed.complete,
            incomplete: parsed.incomplete,
        })
    }
}

fn flatten_root(root: IrNode) -> Vec<IrNode> {
    match root.kind {
        NodeKind::Row { children } => children,
        kind => vec![IrNode {
            id: root.id,
            kind,
            presentation: root.presentation,
            span: root.span,
            extensions: root.extensions,
        }],
    }
}

fn compose_document(
    children: Vec<IrNode>,
    source: &str,
    format: InputFormat,
    display: bool,
) -> Result<MathIrDocument, String> {
    let mut root = IrNode {
        id: 0,
        kind: NodeKind::Row { children },
        presentation: Default::default(),
        span: Some(SourceSpan {
            start: 0,
            end: source.len(),
        }),
        extensions: Default::default(),
    };
    let mut next_id = 0u32;
    let mut source_map = Vec::new();
    renumber(&mut root, &mut next_id, format.as_str(), &mut source_map);
    let mut document = MathIrDocument::new(root)
        .with_format(format.as_str())
        .with_display(display);
    document.source_map = source_map;
    document
        .validate()
        .map_err(|error| error.message().to_string())?;
    Ok(document)
}

fn renumber(
    node: &mut IrNode,
    next_id: &mut u32,
    format: &str,
    source_map: &mut Vec<SourceMapEntry>,
) {
    node.id = *next_id;
    *next_id += 1;
    if let Some(span) = node.span {
        source_map.push(SourceMapEntry {
            node_id: node.id,
            span,
            input_format: Some(format.to_string()),
        });
    }
    visit_children_mut(node, &mut |child| {
        renumber(child, next_id, format, source_map);
    });
}

fn shift_nodes(nodes: &mut [IrNode], offset: usize) {
    for node in nodes {
        shift_node(node, offset);
    }
}

fn shift_node(node: &mut IrNode, offset: usize) {
    if let Some(span) = &mut node.span {
        span.start += offset;
        span.end += offset;
    }
    visit_children_mut(node, &mut |child| shift_node(child, offset));
}

fn semantic_json(document: &MathIrDocument) -> Result<String, String> {
    let mut value = serde_json::to_value(document).map_err(|error| error.to_string())?;
    strip_ids(&mut value);
    if let Value::Object(map) = &mut value {
        map.remove("source_map");
    }
    serde_json::to_string(&value).map_err(|error| error.to_string())
}

fn first_diff(left: &str, right: &str) -> String {
    let boundary = left
        .as_bytes()
        .iter()
        .zip(right.as_bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(left.len().min(right.len()));
    let start = boundary.saturating_sub(70);
    let left_end = (boundary + 120).min(left.len());
    let right_end = (boundary + 120).min(right.len());
    format!(
        "at byte {boundary}\n stateful[..]={:?}\n stateless[..]={:?}",
        &left[start..left_end],
        &right[start..right_end]
    )
}

fn strip_ids(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("id");
            for child in map.values_mut() {
                strip_ids(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                strip_ids(item);
            }
        }
        _ => {}
    }
}

fn is_space_node(node: &IrNode) -> bool {
    matches!(node.kind, NodeKind::Space { .. })
}

fn is_bin_node(node: &IrNode) -> bool {
    match &node.kind {
        NodeKind::Operator {
            role: MathRole::Binary,
            ..
        } => true,
        NodeKind::RoleOverride {
            role: MathRole::Ordinary,
            body,
        } => matches!(
            body.kind,
            NodeKind::Operator {
                role: MathRole::Binary,
                ..
            }
        ),
        _ => false,
    }
}

fn class(is_bin: bool, node: &IrNode) -> MathRole {
    if is_bin {
        MathRole::Binary
    } else {
        node.role()
    }
}

fn neighbor_role(nodes: &[IrNode], index: isize, step: isize) -> Option<MathRole> {
    let mut cursor = index;
    while cursor >= 0 && (cursor as usize) < nodes.len() {
        let node = &nodes[cursor as usize];
        if !is_space_node(node) {
            return Some(class(is_bin_node(node), node));
        }
        cursor += step;
    }
    None
}

fn normalize_boundary(nodes: &mut [IrNode], boundary: usize) {
    if boundary == 0 || boundary >= nodes.len() {
        return;
    }
    let left = (0..boundary)
        .rev()
        .find(|&index| !is_space_node(&nodes[index]));
    let right = (boundary..nodes.len()).find(|&index| !is_space_node(&nodes[index]));
    if let Some(left) = left {
        adjust_bin(nodes, left);
    }
    if let Some(right) = right {
        adjust_bin(nodes, right);
    }
}

fn adjust_bin(nodes: &mut [IrNode], index: usize) {
    if !is_bin_node(&nodes[index]) {
        return;
    }
    let before = neighbor_role(nodes, index as isize - 1, -1);
    let after = neighbor_role(nodes, index as isize + 1, 1);
    let unary = matches!(
        before,
        None | Some(
            MathRole::Binary
                | MathRole::Operator
                | MathRole::Relation
                | MathRole::Opening
                | MathRole::Punctuation
        )
    );
    let dangling = matches!(
        after,
        None | Some(MathRole::Relation | MathRole::Closing | MathRole::Punctuation)
    );
    let should_be_binary = !(unary || dangling);
    let wrapped = matches!(
        nodes[index].kind,
        NodeKind::RoleOverride {
            role: MathRole::Ordinary,
            ..
        }
    );
    if should_be_binary && wrapped {
        if let NodeKind::RoleOverride { body, .. } = &mut nodes[index].kind {
            let inner = (**body).clone();
            nodes[index] = inner;
        }
    } else if !should_be_binary && !wrapped {
        let inner = nodes[index].clone();
        nodes[index] = IrNode {
            id: 0,
            kind: NodeKind::RoleOverride {
                role: MathRole::Ordinary,
                body: Box::new(inner),
            },
            presentation: Default::default(),
            span: None,
            extensions: Default::default(),
        };
    }
}

fn visit_children(node: &IrNode, visit: &mut dyn FnMut(&IrNode)) {
    match &node.kind {
        NodeKind::Row { children } => {
            for child in children {
                visit(child);
            }
        }
        NodeKind::Fraction {
            numerator,
            denominator,
        } => {
            visit(numerator);
            visit(denominator);
        }
        NodeKind::Radical { radicand, degree } => {
            visit(radicand);
            if let Some(degree) = degree {
                visit(degree);
            }
        }
        NodeKind::Scripts {
            base,
            superscript,
            subscript,
            ..
        } => {
            visit(base);
            if let Some(superscript) = superscript {
                visit(superscript);
            }
            if let Some(subscript) = subscript {
                visit(subscript);
            }
        }
        NodeKind::Fenced { body, middle, .. } => {
            visit(body);
            for part in middle {
                visit(&part.body);
            }
        }
        NodeKind::Accent { base, .. }
        | NodeKind::Style { body: base, .. }
        | NodeKind::SizeMode { body: base, .. }
        | NodeKind::Frame { body: base, .. }
        | NodeKind::Strike { body: base, .. }
        | NodeKind::Phantom { body: base, .. }
        | NodeKind::Smash { body: base, .. }
        | NodeKind::Lap { body: base, .. }
        | NodeKind::Color { body: base, .. }
        | NodeKind::RoleOverride { body: base, .. }
        | NodeKind::Group { body: base } => visit(base),
        NodeKind::Brace {
            body, annotation, ..
        } => {
            visit(body);
            if let Some(annotation) = annotation {
                visit(annotation);
            }
        }
        NodeKind::Grid { rows, .. } => {
            for row in rows {
                for cell in row {
                    visit(cell);
                }
            }
        }
        NodeKind::Over {
            annotation, base, ..
        }
        | NodeKind::Under {
            annotation, base, ..
        } => {
            visit(annotation);
            visit(base);
        }
        NodeKind::StretchyArrow { above, below, .. } => {
            visit(above);
            if let Some(below) = below {
                visit(below);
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
            visit(base);
            for child in [top, bottom, top_left, bottom_left, top_right, bottom_right]
                .into_iter()
                .flatten()
            {
                visit(child);
            }
        }
        NodeKind::Identifier { .. }
        | NodeKind::Number { .. }
        | NodeKind::Operator { .. }
        | NodeKind::LargeOperator { .. }
        | NodeKind::OperatorName { .. }
        | NodeKind::Delimiter { .. }
        | NodeKind::Text { .. }
        | NodeKind::Space { .. }
        | NodeKind::Middle { .. } => {}
    }
}

fn visit_children_mut(node: &mut IrNode, visit: &mut dyn FnMut(&mut IrNode)) {
    match &mut node.kind {
        NodeKind::Row { children } => {
            for child in children {
                visit(child);
            }
        }
        NodeKind::Fraction {
            numerator,
            denominator,
        } => {
            visit(numerator);
            visit(denominator);
        }
        NodeKind::Radical { radicand, degree } => {
            visit(radicand);
            if let Some(degree) = degree {
                visit(degree);
            }
        }
        NodeKind::Scripts {
            base,
            superscript,
            subscript,
            ..
        } => {
            visit(base);
            if let Some(superscript) = superscript {
                visit(superscript);
            }
            if let Some(subscript) = subscript {
                visit(subscript);
            }
        }
        NodeKind::Fenced { body, middle, .. } => {
            visit(body);
            for part in middle {
                visit(&mut part.body);
            }
        }
        NodeKind::Accent { base, .. }
        | NodeKind::Style { body: base, .. }
        | NodeKind::SizeMode { body: base, .. }
        | NodeKind::Frame { body: base, .. }
        | NodeKind::Strike { body: base, .. }
        | NodeKind::Phantom { body: base, .. }
        | NodeKind::Smash { body: base, .. }
        | NodeKind::Lap { body: base, .. }
        | NodeKind::Color { body: base, .. }
        | NodeKind::RoleOverride { body: base, .. }
        | NodeKind::Group { body: base } => visit(base),
        NodeKind::Brace {
            body, annotation, ..
        } => {
            visit(body);
            if let Some(annotation) = annotation {
                visit(annotation);
            }
        }
        NodeKind::Grid { rows, .. } => {
            for row in rows {
                for cell in row {
                    visit(cell);
                }
            }
        }
        NodeKind::Over {
            annotation, base, ..
        }
        | NodeKind::Under {
            annotation, base, ..
        } => {
            visit(annotation);
            visit(base);
        }
        NodeKind::StretchyArrow { above, below, .. } => {
            visit(above);
            if let Some(below) = below {
                visit(below);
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
            visit(base);
            for child in [top, bottom, top_left, bottom_left, top_right, bottom_right]
                .into_iter()
                .flatten()
            {
                visit(child);
            }
        }
        NodeKind::Identifier { .. }
        | NodeKind::Number { .. }
        | NodeKind::Operator { .. }
        | NodeKind::LargeOperator { .. }
        | NodeKind::OperatorName { .. }
        | NodeKind::Delimiter { .. }
        | NodeKind::Text { .. }
        | NodeKind::Space { .. }
        | NodeKind::Middle { .. } => {}
    }
}

#[derive(Default)]
struct TypstScan {
    paren: usize,
    bracket: usize,
    brace: usize,
    in_string: bool,
    string_escape: bool,
    line_comment: bool,
    block_comment: bool,
    pending_slash: bool,
    pending_separator: Option<usize>,
    dollar_open: bool,
    seen_token: bool,
}

#[derive(Default)]
struct TexScan {
    brace: usize,
    bracket: usize,
    env: usize,
    left: usize,
    line_comment: bool,
    pending_backslash: bool,
    in_command: bool,
    command: String,
    pending_separator: Option<usize>,
}

enum Scanner {
    Tex {
        state: TexScan,
        checkpoint: usize,
        blocked: bool,
        frozen: bool,
    },
    Typst {
        state: TypstScan,
        checkpoint: usize,
        blocked: bool,
    },
}

impl Scanner {
    fn new(format: InputFormat) -> Self {
        match format {
            InputFormat::Tex => Self::Tex {
                state: TexScan::default(),
                checkpoint: 0,
                blocked: false,
                frozen: false,
            },
            InputFormat::TypstMath => Self::Typst {
                state: TypstScan::default(),
                checkpoint: 0,
                blocked: false,
            },
            _ => unreachable_format(format),
        }
    }

    fn feed(&mut self, source: &str, start: usize) {
        match self {
            Self::Tex {
                state,
                checkpoint,
                blocked,
                frozen,
            } => feed_tex(state, checkpoint, blocked, frozen, source, start),
            Self::Typst {
                state,
                checkpoint,
                blocked,
            } => feed_typst(state, checkpoint, blocked, source, start),
        }
    }

    fn checkpoint(&self) -> usize {
        match self {
            Self::Tex { checkpoint, .. } | Self::Typst { checkpoint, .. } => *checkpoint,
        }
    }

    fn blocked(&self) -> bool {
        match self {
            Self::Tex { blocked, .. } | Self::Typst { blocked, .. } => *blocked,
        }
    }
}

fn unreachable_format(format: InputFormat) -> ! {
    panic!("stateful prototype only supports tex and typst-math, got {format:?}")
}

fn feed_tex(
    state: &mut TexScan,
    checkpoint: &mut usize,
    blocked: &mut bool,
    frozen: &mut bool,
    source: &str,
    start: usize,
) {
    for (offset, ch) in source[start..].char_indices() {
        let position = start + offset;
        if state.line_comment {
            if ch == '\n' {
                state.line_comment = false;
            }
            continue;
        }
        if state.pending_backslash {
            state.pending_backslash = false;
            if ch.is_ascii_alphabetic() {
                state.in_command = true;
                state.command.clear();
                state.command.push(ch);
            } else {
                let name = ch.to_string();
                on_tex_command(state, blocked, frozen, &name);
            }
            continue;
        }
        if state.in_command {
            if ch.is_ascii_alphabetic() {
                state.command.push(ch);
                continue;
            }
            let name = std::mem::take(&mut state.command);
            state.in_command = false;
            on_tex_command(state, blocked, frozen, &name);
        }
        if state.pending_separator.is_some() {
            if ch.is_whitespace() {
                continue;
            }
            *checkpoint = position;
            state.pending_separator = None;
        }
        match ch {
            '\\' => state.pending_backslash = true,
            '%' => state.line_comment = true,
            '{' => state.brace += 1,
            '}' => state.brace = state.brace.saturating_sub(1),
            '[' => state.bracket += 1,
            ']' => state.bracket = state.bracket.saturating_sub(1),
            '&' if state.brace == 0 && state.bracket == 0 && state.env == 0 && state.left == 0 => {
                *blocked = true;
            }
            '+' | '-' | '=' | '<' | '>' | ','
                if state.brace == 0
                    && state.bracket == 0
                    && state.env == 0
                    && state.left == 0
                    && !*blocked
                    && !*frozen =>
            {
                state.pending_separator = Some(position + ch.len_utf8());
            }
            _ => {}
        }
    }
}

fn on_tex_command(state: &mut TexScan, blocked: &mut bool, frozen: &mut bool, command: &str) {
    match command {
        "begin" => state.env += 1,
        "end" => state.env = state.env.saturating_sub(1),
        "left" => state.left += 1,
        "right" => state.left = state.left.saturating_sub(1),
        "\\" if state.brace == 0 && state.bracket == 0 && state.env == 0 => *blocked = true,
        "over" | "choose" | "atop"
            if state.brace == 0 && state.bracket == 0 && state.env == 0 && state.left == 0 =>
        {
            *blocked = true;
        }
        "displaystyle" | "textstyle" | "scriptstyle" | "scriptscriptstyle" | "color"
            if state.brace == 0 && state.bracket == 0 && state.env == 0 && state.left == 0 =>
        {
            *frozen = true;
        }
        _ => {}
    }
}

fn feed_typst(
    state: &mut TypstScan,
    checkpoint: &mut usize,
    blocked: &mut bool,
    source: &str,
    start: usize,
) {
    for (offset, ch) in source[start..].char_indices() {
        let position = start + offset;
        if state.line_comment {
            if ch == '\n' {
                state.line_comment = false;
            }
            continue;
        }
        if state.block_comment {
            if ch == '/' {
                state.block_comment = false;
            }
            continue;
        }
        if state.in_string {
            if state.string_escape {
                state.string_escape = false;
            } else if ch == '\\' {
                state.string_escape = true;
            } else if ch == '"' {
                state.in_string = false;
            }
            continue;
        }
        if state.pending_slash {
            state.pending_slash = false;
            if ch == '/' {
                state.line_comment = true;
                continue;
            }
            if ch == '*' {
                state.block_comment = true;
                continue;
            }
        }
        if !state.seen_token && !ch.is_whitespace() {
            state.seen_token = true;
            if ch == '$' {
                state.dollar_open = true;
                continue;
            }
        }
        if ch == '$' && state.dollar_open {
            state.dollar_open = false;
            continue;
        }
        if state.paren > 0 || state.bracket > 0 || state.brace > 0 || state.dollar_open {
            state.pending_separator = None;
        } else if let Some(_previous) = state.pending_separator {
            if ch.is_whitespace() {
                continue;
            }
            if matches!(
                ch,
                '=' | '<' | '>' | '-' | '+' | '|' | '.' | ':' | '/' | '^' | '_' | '\''
            ) {
                state.pending_separator = None;
            } else {
                *checkpoint = position;
                state.pending_separator = None;
            }
        }
        match ch {
            '/' => {
                state.pending_slash = true;
            }
            '"' => state.in_string = true,
            '(' => state.paren += 1,
            ')' => state.paren = state.paren.saturating_sub(1),
            '[' => state.bracket += 1,
            ']' => state.bracket = state.bracket.saturating_sub(1),
            '{' => state.brace += 1,
            '}' => state.brace = state.brace.saturating_sub(1),
            '&' | '\\'
                if state.paren == 0
                    && state.bracket == 0
                    && state.brace == 0
                    && !state.dollar_open =>
            {
                *blocked = true;
            }
            _ => {}
        }
        if state.paren > 0 || state.bracket > 0 || state.brace > 0 || state.dollar_open {
            state.pending_separator = None;
            continue;
        }
        if matches!(ch, '+' | '-' | '=' | '<' | '>') && !*blocked {
            state.pending_separator = Some(position + ch.len_utf8());
        }
    }
}

impl Scanner {
    fn checkpoint_value(&self) -> usize {
        self.checkpoint()
    }

    fn is_blocked(&self) -> bool {
        self.blocked()
    }

    fn needs_full_parse(&self) -> bool {
        if self.blocked() {
            return true;
        }
        match self {
            Self::Tex {
                state,
                blocked: false,
                frozen: false,
                ..
            } => state.in_command && matches!(state.command.as_str(), "over" | "choose" | "atop"),
            _ => false,
        }
    }

    fn set_blocked(&mut self) {
        match self {
            Self::Tex { blocked, .. } | Self::Typst { blocked, .. } => *blocked = true,
        }
    }
}
