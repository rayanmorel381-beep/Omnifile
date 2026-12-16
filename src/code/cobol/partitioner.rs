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
        "program_definition" | "copybook_definition" => BoundaryKind::Module,
        "identification_division"
        | "environment_division"
        | "data_division"
        | "procedure_division" => BoundaryKind::Namespace,
        "working_storage_section"
        | "linkage_section"
        | "file_section"
        | "local_storage_section"
        | "section_header" => BoundaryKind::Block,
        "paragraph_header" => BoundaryKind::Function,
        "display_statement" | "perform_statement" | "move_statement" | "copy_statement"
        | "data_description" => BoundaryKind::Statement,
        _ => return None,
    })
}
