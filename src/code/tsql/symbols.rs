use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "create_table" | "create_view" => SymbolKind::Struct,
        "create_procedure" | "create_function" | "create_trigger" => SymbolKind::Function,
        "parameter" => SymbolKind::Parameter,
        _ => return None,
    };
    Some((kind, node.child_by_field_name("name")?))
}
