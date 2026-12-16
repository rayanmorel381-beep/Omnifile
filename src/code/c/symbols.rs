use crate::core::omni::sitter::projection::declarator_name;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "function_definition" | "function_declarator" => {
            if node.kind() == "function_declarator"
                && node
                    .parent()
                    .is_some_and(|parent| parent.kind() == "function_definition")
            {
                return None;
            }
            SymbolKind::Function
        }
        "struct_specifier" | "union_specifier" => SymbolKind::Struct,
        "enum_specifier" => SymbolKind::Enum,
        "enumerator" => SymbolKind::EnumVariant,
        "type_definition" => SymbolKind::TypeAlias,
        "init_declarator" => SymbolKind::Variable,
        "field_declaration" => SymbolKind::Field,
        "parameter_declaration" => SymbolKind::Parameter,
        "preproc_def" | "preproc_function_def" => SymbolKind::Macro,
        _ => return None,
    };
    Some((kind, declarator_name(node)?))
}
