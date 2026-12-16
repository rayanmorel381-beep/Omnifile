use crate::core::omni::sitter::projection::named_child;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let kind = match node.kind() {
        "class_declaration" => match node.child_by_field_name("declaration_kind")?.kind() {
            "class" | "actor" => SymbolKind::Class,
            "struct" => SymbolKind::Struct,
            "enum" => SymbolKind::Enum,
            "extension" => SymbolKind::Impl,
            _ => return None,
        },
        "protocol_declaration" => SymbolKind::Interface,
        "function_declaration" | "protocol_function_declaration" => {
            if node
                .parent()
                .is_some_and(|parent| matches!(parent.kind(), "class_body" | "protocol_body"))
            {
                SymbolKind::Method
            } else {
                SymbolKind::Function
            }
        }
        "property_declaration" | "protocol_property_declaration" => SymbolKind::Field,
        "typealias_declaration" | "associatedtype_declaration" => SymbolKind::TypeAlias,
        "parameter" | "lambda_parameter" => SymbolKind::Parameter,
        "macro_declaration" => SymbolKind::Macro,
        _ => return None,
    };
    let name = node
        .child_by_field_name("name")
        .or_else(|| named_child(node, "simple_identifier"))?;
    Some((
        kind,
        name.child_by_field_name("bound_identifier").unwrap_or(name),
    ))
}
