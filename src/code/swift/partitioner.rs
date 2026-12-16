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
        "class_declaration" => BoundaryKind::Class,
        "protocol_declaration" => BoundaryKind::Interface,
        "function_declaration"
        | "protocol_function_declaration"
        | "init_declaration"
        | "deinit_declaration" => BoundaryKind::Function,
        "function_body" | "class_body" | "protocol_body" | "computed_property" => {
            BoundaryKind::Block
        }
        "property_declaration" | "import_declaration" => BoundaryKind::Statement,
        _ => return None,
    })
}
