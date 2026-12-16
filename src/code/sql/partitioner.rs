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
        "create_table" | "create_view" | "create_materialized_view" => BoundaryKind::Struct,
        "create_function" | "create_procedure" | "create_trigger" => BoundaryKind::Function,
        "create_schema" | "create_database" => BoundaryKind::Namespace,
        "block" | "column_definitions" => BoundaryKind::Block,
        "statement" | "select" | "insert" | "delete" | "update" | "transaction" => {
            BoundaryKind::Statement
        }
        _ => return None,
    })
}
