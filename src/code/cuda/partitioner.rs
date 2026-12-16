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
        "namespace_definition" => BoundaryKind::Namespace,
        "class_specifier" => BoundaryKind::Class,
        "template_declaration" => BoundaryKind::Statement,
        "kernel_call_syntax" => BoundaryKind::Expression,
        "declaration_list" | "field_declaration_list" | "compound_statement" => BoundaryKind::Block,
        "function_definition" => BoundaryKind::Function,
        "struct_specifier" | "union_specifier" => BoundaryKind::Struct,
        "enum_specifier" => BoundaryKind::Enum,
        "declaration" | "preproc_include" => BoundaryKind::Statement,
        _ => return None,
    })
}
