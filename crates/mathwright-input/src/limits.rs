//! Input-specific limits shared by all frontends.

use mathwright_ir::{MathIrDocument, NodeKind};

use crate::error::InputError;

/// Category of an exceeded input limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputLimitKind {
    /// Input source length in bytes.
    InputBytes,
    /// Parser recursion depth.
    RecursionDepth,
    /// Total Math IR nodes.
    Nodes,
    /// Maximum IR tree depth.
    Depth,
    /// Maximum source-map entries.
    SourceMapEntries,
    /// Maximum grid rows.
    GridRows,
    /// Maximum grid columns.
    GridColumns,
}

impl InputLimitKind {
    /// Returns the stable machine-readable name.
    pub const fn as_str(self) -> &'static str {
        match self {
            InputLimitKind::InputBytes => "input_bytes",
            InputLimitKind::RecursionDepth => "recursion_depth",
            InputLimitKind::Nodes => "nodes",
            InputLimitKind::Depth => "depth",
            InputLimitKind::SourceMapEntries => "source_map_entries",
            InputLimitKind::GridRows => "grid_rows",
            InputLimitKind::GridColumns => "grid_columns",
        }
    }
}

/// Limits applied by frontends before returning Math IR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputLimits {
    /// Maximum input source length in bytes.
    pub max_input_bytes: u64,
    /// Maximum parser recursion depth.
    pub max_recursion_depth: u64,
    /// Maximum Math IR node count.
    pub max_nodes: u64,
    /// Maximum Math IR tree depth.
    pub max_depth: u64,
    /// Maximum source-map entries.
    pub max_source_map_entries: u64,
    /// Maximum grid or matrix rows.
    pub max_grid_rows: u64,
    /// Maximum grid or matrix columns.
    pub max_grid_columns: u64,
}

impl Default for InputLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 4096,
            max_recursion_depth: 64,
            max_nodes: 16384,
            max_depth: 64,
            max_source_map_entries: 4096,
            max_grid_rows: 128,
            max_grid_columns: 128,
        }
    }
}

fn input_bytes_within(len: usize, max_input_bytes: u64) -> bool {
    len as u64 <= max_input_bytes
}

impl InputLimits {
    /// Checks the raw input length before format-specific parsing.
    pub fn check_input_bytes(&self, len: usize) -> Result<(), InputError> {
        if !input_bytes_within(len, self.max_input_bytes) {
            return Err(InputError::limit_actual(
                InputLimitKind::InputBytes,
                self.max_input_bytes,
                len as u64,
            ));
        }
        Ok(())
    }
}

/// Validates a canonical document against input limits.
pub fn validate_ir_limits(
    document: &MathIrDocument,
    limits: &InputLimits,
) -> Result<(), InputError> {
    if document.source_map.len() as u64 > limits.max_source_map_entries {
        return Err(InputError::limit_actual(
            InputLimitKind::SourceMapEntries,
            limits.max_source_map_entries,
            document.source_map.len() as u64,
        ));
    }
    let mut nodes = 0u64;
    check_node(&document.expression, 0, limits, &mut nodes)
}

fn check_node(
    node: &mathwright_ir::IrNode,
    depth: u64,
    limits: &InputLimits,
    nodes: &mut u64,
) -> Result<(), InputError> {
    *nodes += 1;
    if *nodes > limits.max_nodes {
        return Err(InputError::limit_actual(
            InputLimitKind::Nodes,
            limits.max_nodes,
            *nodes,
        ));
    }
    if depth > limits.max_depth {
        return Err(InputError::limit_actual(
            InputLimitKind::Depth,
            limits.max_depth,
            depth,
        ));
    }
    if let NodeKind::Grid { rows, .. } = &node.kind {
        if rows.len() as u64 > limits.max_grid_rows {
            return Err(InputError::limit_actual(
                InputLimitKind::GridRows,
                limits.max_grid_rows,
                rows.len() as u64,
            ));
        }
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0) as u64;
        if columns > limits.max_grid_columns {
            return Err(InputError::limit_actual(
                InputLimitKind::GridColumns,
                limits.max_grid_columns,
                columns,
            ));
        }
    }
    let mut error = None;
    node.visit_children(&mut |child| {
        if error.is_none()
            && let Err(found) = check_node(child, depth + 1, limits, nodes)
        {
            error = Some(found);
        }
    });
    if let Some(error) = error {
        return Err(error);
    }
    Ok(())
}

#[cfg(kani)]
mod kani_proofs {
    use super::input_bytes_within;

    #[kani::proof]
    fn input_bytes_predicate_accepts_exactly_within_limit() {
        let max_input_bytes: u64 = kani::any();
        let len: usize = kani::any();
        assert_eq!(
            input_bytes_within(len, max_input_bytes),
            len as u64 <= max_input_bytes
        );
    }
}
