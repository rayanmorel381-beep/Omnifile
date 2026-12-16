use crate::core::omni::sitter::projection::named_child;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "create_table" | "create_view" | "create_materialized_view" => SymbolKind::Struct,
        "create_function" | "create_procedure" | "create_trigger" => SymbolKind::Function,
        "create_type" => SymbolKind::TypeAlias,
        "create_index" | "create_sequence" => SymbolKind::Static,
        "create_schema" | "create_database" => SymbolKind::Namespace,
        "column_definition" => SymbolKind::Field,
        "cte" => SymbolKind::Variable,
        _ => return None,
    };
    let name = node
        .child_by_field_name("name")
        .or_else(|| named_child(node, "object_reference"))
        .or_else(|| named_child(node, "identifier"))?;
    Some((kind, name))
}
