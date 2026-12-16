use crate::core::omni::sitter::{
    model::{
        partition::{BoundaryKind, SourceUnit},
        source::SourceFile,
    },
    projection,
};
use tree_sitter::Node;

pub(super) fn partition(source: &SourceFile, root: Node<'_>) -> SourceUnit {
    projection::partitions(source, root, boundary_kind)
}

fn boundary_kind(kind: &str) -> Option<BoundaryKind> {
    Some(match kind {
        "module" => BoundaryKind::Module,
        "class" | "singleton_class" => BoundaryKind::Class,
        "method" | "singleton_method" => BoundaryKind::Method,
        "do_block" | "block" | "body_statement" => BoundaryKind::Block,
        "assignment" | "return" => BoundaryKind::Statement,
        _ => return None,
    })
}
