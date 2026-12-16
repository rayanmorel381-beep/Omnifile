use super::imports::has_import_ancestor;
use super::spans::collect_cst_nodes;
use super::spans::lexical_scope;
use super::spans::node_span;
use super::spans::symbol_id;
use crate::core::omni::sitter::model::semantic::Reference;
use crate::core::omni::sitter::model::semantic::ReferenceKind;
use crate::core::omni::sitter::model::semantic::SemanticSymbol;
use crate::core::omni::sitter::model::source::SourceFile;
use std::collections::HashSet;
use tree_sitter::Node;

pub(in crate::core::omni) fn extract_references(
    source: &SourceFile,
    root: Node,
    symbols: &[SemanticSymbol],
) -> Vec<Reference> {
    let declarations: HashSet<_> = symbols.iter().map(SemanticSymbol::span).collect();
    let mut references = Vec::new();
    collect_cst_nodes(root, &mut |node| {
        if !matches!(
            node.kind(),
            "identifier"
                | "type_identifier"
                | "field_identifier"
                | "property_identifier"
                | "scoped_identifier"
        ) {
            return;
        }
        let span = node_span(source, node);
        if declarations.contains(&span) {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        if is_declaration_name(parent, node)
            || is_member_property(parent, node) && !is_call_callee(node)
        {
            return;
        }
        let kind = if node.kind() == "type_identifier" {
            ReferenceKind::Type
        } else if has_import_ancestor(node) {
            ReferenceKind::Import
        } else if is_call_callee(node) {
            ReferenceKind::Call
        } else if is_assignment_target(parent, node) {
            ReferenceKind::Write
        } else {
            ReferenceKind::Read
        };
        let name = crate::core::omni::lexer::node_text(source, node).to_owned();
        let mut reference = Reference::new(symbol_id(source, 2, span.start), span, name, kind);
        reference.set_scope_span(lexical_scope(source, node));
        references.push(reference);
    });
    references
}

pub(super) fn is_call_callee(node: Node) -> bool {
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if matches!(
            parent.kind(),
            "call_expression" | "method_invocation" | "call"
        ) {
            let is_callee = ["function", "name", "method"]
                .into_iter()
                .filter_map(|field| parent.child_by_field_name(field))
                .any(|callee| {
                    callee == node
                        || callee.start_byte() <= node.start_byte()
                            && node.end_byte() <= callee.end_byte()
                });
            if is_callee {
                return true;
            }
        }
        ancestor = parent.parent();
    }
    false
}

pub(super) fn is_member_property(parent: Node, node: Node) -> bool {
    matches!(
        parent.kind(),
        "attribute" | "member_expression" | "field_expression"
    ) && ["attribute", "property", "field"]
        .into_iter()
        .filter_map(|field| parent.child_by_field_name(field))
        .any(|property| property == node)
}

pub(super) fn is_assignment_target(parent: Node, node: Node) -> bool {
    matches!(
        parent.kind(),
        "assignment" | "augmented_assignment" | "assignment_expression" | "update_expression"
    ) && ["left", "argument"]
        .into_iter()
        .filter_map(|field| parent.child_by_field_name(field))
        .any(|target| {
            target == node
                || target.start_byte() <= node.start_byte() && node.end_byte() <= target.end_byte()
        })
}

pub(super) fn is_declaration_name(parent: Node, node: Node) -> bool {
    if parent.kind() == "parameters" {
        return true;
    }
    let declaration_kinds = [
        "function_declaration",
        "function_definition",
        "function_item",
        "method_declaration",
        "method_definition",
        "class_declaration",
        "class_definition",
        "class_specifier",
        "struct_item",
        "struct_specifier",
        "enum_item",
        "enum_declaration",
        "enum_specifier",
        "interface_declaration",
        "trait_item",
        "impl_item",
        "const_item",
        "static_item",
        "type_item",
        "type_alias_declaration",
        "variable_declarator",
        "field_declaration",
        "namespace_definition",
        "mod_item",
        "parameter_declaration",
        "formal_parameter",
        "parameter",
        "required_parameter",
        "optional_parameter",
        "typed_parameter",
        "typed_default_parameter",
        "default_parameter",
    ];
    if declaration_kinds.contains(&parent.kind()) {
        return ["name", "declarator", "pattern", "type", "left"]
            .into_iter()
            .filter_map(|field| parent.child_by_field_name(field))
            .any(|declaration| {
                declaration == node
                    || declaration.start_byte() <= node.start_byte()
                        && node.end_byte() <= declaration.end_byte()
            });
    }
    false
}
