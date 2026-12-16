use crate::core::omni::sitter::projection::named_child;
use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    match node.kind() {
        "program_definition" => {
            let division = named_child(node, "identification_division")?;
            Some((SymbolKind::Module, named_child(division, "program_name")?))
        }
        "section_header" => Some((SymbolKind::Namespace, node.child_by_field_name("name")?)),
        "paragraph_header" => Some((SymbolKind::Function, node.child_by_field_name("name")?)),
        "data_description" => Some((SymbolKind::Variable, named_child(node, "entry_name")?)),
        "constant_entry" => Some((SymbolKind::Constant, node.child_by_field_name("name")?)),
        _ => None,
    }
}
