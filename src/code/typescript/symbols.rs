use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "class_declaration" | "abstract_class_declaration" => SymbolKind::Class,
        "interface_declaration" => SymbolKind::Interface,
        "enum_declaration" => SymbolKind::Enum,
        "enum_assignment" => SymbolKind::EnumVariant,
        "internal_module" => SymbolKind::Namespace,
        "type_alias_declaration" => SymbolKind::TypeAlias,
        "type_parameter" | "required_parameter" | "optional_parameter" => SymbolKind::Parameter,
        "function_declaration" | "generator_function_declaration" | "function_signature" => {
            SymbolKind::Function
        }
        "method_definition" | "method_signature" | "abstract_method_signature" => {
            SymbolKind::Method
        }
        "property_signature" | "public_field_definition" => SymbolKind::Field,
        "variable_declarator" => SymbolKind::Variable,
        _ => return None,
    };
    let name = node
        .child_by_field_name("name")
        .or_else(|| node.child_by_field_name("pattern"))?;
    Some((kind, name))
}
