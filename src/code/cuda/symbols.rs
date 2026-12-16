use crate::core::omni::sitter::projection::declarator_name;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "function_definition" => SymbolKind::Function,
        "namespace_definition" => SymbolKind::Namespace,
        "class_specifier" => SymbolKind::Class,
        "struct_specifier" | "union_specifier" => SymbolKind::Struct,
        "enum_specifier" => SymbolKind::Enum,
        "init_declarator" => SymbolKind::Variable,
        "field_declaration" => SymbolKind::Field,
        "parameter_declaration" => SymbolKind::Parameter,
        "alias_declaration" | "type_definition" => SymbolKind::TypeAlias,
        "preproc_function_def" | "preproc_def" => SymbolKind::Macro,
        _ => return None,
    };
    Some((kind, declarator_name(node)?))
}
