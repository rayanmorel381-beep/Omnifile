use crate::core::omni::sitter::model::source::SourceFile;
use crate::core::omni::sitter::model::source::Span;
use tree_sitter::Node;

pub(in crate::core::omni) fn collect_cst_nodes(root: Node, visit: &mut impl FnMut(Node)) {
    visit(root);
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        collect_cst_nodes(child, visit);
    }
}

pub(in crate::core::omni) fn node_span(source: &SourceFile, node: Node) -> Span {
    Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    )
}

pub(in crate::core::omni) fn lexical_scope(source: &SourceFile, node: Node) -> Span {
    let mut current = node.parent();
    while let Some(candidate) = current {
        if is_lexical_scope(candidate.kind()) {
            return node_span(source, candidate);
        }
        current = candidate.parent();
    }
    Span::new(source.id(), 0, source.len() as u32)
}

pub(super) fn is_lexical_scope(kind: &str) -> bool {
    matches!(
        kind,
        "program"
            | "module"
            | "module_body"
            | "translation_unit"
            | "source_file"
            | "block"
            | "statement_block"
            | "compound_statement"
            | "function_body"
            | "class_body"
            | "class_definition"
            | "class_declaration"
            | "function_definition"
            | "function_declaration"
            | "function_item"
            | "method_declaration"
            | "method_definition"
            | "lambda_expression"
            | "arrow_function"
    )
}

pub(in crate::core::omni) fn symbol_id(source: &SourceFile, namespace: u64, start: u32) -> u64 {
    ((source.id().0 as u64) << 48) | (namespace << 40) | u64::from(start)
}

#[cfg(omni_native_ast)]
pub(super) fn declaration_name(node: Node) -> Option<Node> {
    node.child_by_field_name("name")
        .or_else(|| node.child_by_field_name("declarator"))
        .or_else(|| node.child_by_field_name("pattern"))
        .or_else(|| node.child_by_field_name("type"))
        .or_else(|| node.child_by_field_name("left"))
        .and_then(first_identifier)
}

pub(super) fn first_identifier(node: Node) -> Option<Node> {
    if matches!(
        node.kind(),
        "identifier" | "type_identifier" | "field_identifier" | "property_identifier"
    ) {
        return Some(node);
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor).find_map(first_identifier)
}
