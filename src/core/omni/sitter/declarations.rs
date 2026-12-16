use super::{
    model::{semantic::SemanticSymbol, source::SourceFile},
    spans::declaration_name,
};
use crate::core::omni::symbols::{SymbolKind, extract_with};
use tree_sitter::Node;

pub(in crate::core::omni) fn extract_symbols(
    source: &SourceFile,
    root: Node,
) -> Vec<SemanticSymbol> {
    extract_with(source, root, &|node| {
        let kind = cst_symbol_kind(node)?;
        let name_node = if node.kind() == "identifier" {
            node
        } else {
            declaration_name(node)?
        };
        Some((kind, name_node))
    })
}

pub(super) fn symbol_kind(kind: &str) -> Option<SymbolKind> {
    match kind {
        "function_declaration" | "function_definition" | "function_item" => {
            Some(SymbolKind::Function)
        }
        "method_declaration" | "method_definition" | "method" => Some(SymbolKind::Method),
        "class_declaration" | "class_definition" | "class_specifier" => Some(SymbolKind::Class),
        "namespace_definition" => Some(SymbolKind::Namespace),
        "struct_item" | "struct_specifier" => Some(SymbolKind::Struct),
        "interface_declaration" => Some(SymbolKind::Interface),
        "enum_item" | "enum_declaration" | "enum_specifier" => Some(SymbolKind::Enum),
        "enum_variant" | "variant" => Some(SymbolKind::EnumVariant),
        "trait_item" => Some(SymbolKind::Trait),
        "impl_item" => Some(SymbolKind::Impl),
        "const_item" | "const_declaration" => Some(SymbolKind::Constant),
        "static_item" => Some(SymbolKind::Static),
        "type_item" | "type_alias_declaration" => Some(SymbolKind::TypeAlias),
        "mod_item" | "module" => Some(SymbolKind::Module),
        "parameter_declaration"
        | "formal_parameter"
        | "parameter"
        | "required_parameter"
        | "optional_parameter"
        | "typed_parameter"
        | "typed_default_parameter"
        | "default_parameter" => Some(SymbolKind::Parameter),
        "field_declaration" | "field_definition" => Some(SymbolKind::Field),
        "let_declaration" | "variable_declarator" => Some(SymbolKind::Variable),
        _ => None,
    }
}

pub(super) fn cst_symbol_kind(node: Node) -> Option<SymbolKind> {
    if node.kind() == "function_item" && has_ancestor_kind(node, "impl_item") {
        return Some(SymbolKind::Method);
    }
    if node.kind() == "identifier"
        && node
            .parent()
            .is_some_and(|parent| parent.kind() == "parameters")
    {
        return Some(SymbolKind::Parameter);
    }
    symbol_kind(node.kind())
}

pub(super) fn has_ancestor_kind(node: Node, kind: &str) -> bool {
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if parent.kind() == kind {
            return true;
        }
        ancestor = parent.parent();
    }
    false
}
