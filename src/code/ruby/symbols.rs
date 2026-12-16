use crate::core::omni::symbols::SymbolKind;
use tree_sitter::Node;

pub(super) fn declaration(node: Node<'_>) -> Option<(SymbolKind, Node<'_>)> {
    let (kind, field) = match node.kind() {
        "class" => (SymbolKind::Class, "name"),
        "module" => (SymbolKind::Module, "name"),
        "method" | "singleton_method" => (SymbolKind::Method, "name"),
        "optional_parameter"
        | "keyword_parameter"
        | "splat_parameter"
        | "hash_splat_parameter"
        | "block_parameter" => (SymbolKind::Parameter, "name"),
        "assignment" => {
            let name = node.child_by_field_name("left")?;
            return match name.kind() {
                "constant" => Some((SymbolKind::Constant, name)),
                "identifier" | "instance_variable" | "class_variable" | "global_variable" => {
                    Some((SymbolKind::Variable, name))
                }
                _ => None,
            };
        }
        _ => return None,
    };
    Some((kind, node.child_by_field_name(field)?))
}
