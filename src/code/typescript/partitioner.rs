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
        "class_declaration" | "abstract_class_declaration" => BoundaryKind::Class,
        "interface_declaration" => BoundaryKind::Interface,
        "enum_declaration" => BoundaryKind::Enum,
        "internal_module" => BoundaryKind::Namespace,
        "function_declaration"
        | "generator_function_declaration"
        | "function_signature"
        | "arrow_function" => BoundaryKind::Function,
        "method_definition" | "method_signature" | "abstract_method_signature" => {
            BoundaryKind::Method
        }
        "statement_block" | "class_body" | "interface_body" => BoundaryKind::Block,
        "lexical_declaration"
        | "type_alias_declaration"
        | "import_statement"
        | "export_statement" => BoundaryKind::Statement,
        "jsx_element" | "jsx_self_closing_element" => BoundaryKind::Expression,
        _ => return None,
    })
}
