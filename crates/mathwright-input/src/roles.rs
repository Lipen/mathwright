//! TeX-compatible unary binary role settlement shared by non-TeX frontends.

use mathwright_ir::{IrNode, MathRole, NodeKind};

/// Settles binary operators that are unary or dangling into an ordinary role override.
pub(crate) fn settle_binaries(
    nodes: Vec<IrNode>,
    mut wrap: impl FnMut(MathRole, IrNode) -> IrNode,
) -> Vec<IrNode> {
    let roles: Vec<Option<MathRole>> = nodes
        .iter()
        .map(|node| {
            if matches!(node.kind, NodeKind::Space { .. }) {
                None
            } else {
                Some(node.role())
            }
        })
        .collect();
    let mut out = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.into_iter().enumerate() {
        let is_binary = matches!(
            node.kind,
            NodeKind::Operator {
                role: MathRole::Binary,
                ..
            }
        );
        if is_binary && should_demote(&roles, index) {
            out.push(wrap(MathRole::Ordinary, node));
        } else {
            out.push(node);
        }
    }
    out
}

fn should_demote(roles: &[Option<MathRole>], index: usize) -> bool {
    let before = neighbor(roles, index, true);
    let after = neighbor(roles, index, false);
    let unary = matches!(
        before,
        None | Some(MathRole::Binary)
            | Some(MathRole::Operator)
            | Some(MathRole::Relation)
            | Some(MathRole::Opening)
            | Some(MathRole::Punctuation)
    );
    let dangling = matches!(
        after,
        None | Some(MathRole::Relation) | Some(MathRole::Closing) | Some(MathRole::Punctuation)
    );
    unary || dangling
}

fn neighbor(roles: &[Option<MathRole>], index: usize, before: bool) -> Option<MathRole> {
    if before {
        roles[..index].iter().rev().flatten().copied().next()
    } else {
        roles[index + 1..].iter().flatten().copied().next()
    }
}
