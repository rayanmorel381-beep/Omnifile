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
        "create_table" | "create_view" => BoundaryKind::Struct,
        "create_function" | "create_procedure" | "create_trigger" => BoundaryKind::Function,
        "begin_end_block" | "batch" => BoundaryKind::Block,
        "select_statement" | "insert_statement" | "update_statement" | "delete_statement"
        | "declare_statement" | "exec_statement" => BoundaryKind::Statement,
        _ => return None,
    })
}
