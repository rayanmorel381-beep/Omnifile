use crate::core::omni::sitter::projection::declarator_name;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "function_definition" => SymbolKind::Function,
        "struct_specifier" | "union_specifier" => SymbolKind::Struct,
        "enum_specifier" => SymbolKind::Enum,
        "field_declaration" => SymbolKind::Field,
        "parameter_declaration" => SymbolKind::Parameter,
        "init_declarator" => SymbolKind::Variable,
        "type_definition" => SymbolKind::TypeAlias,
        _ => return None,
    };
    Some((kind, declarator_name(node)?))
}
