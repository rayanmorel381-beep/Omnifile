use super::spans::collect_cst_nodes;
use super::spans::first_identifier;
use super::spans::is_lexical_scope;
use super::spans::lexical_scope;
use super::spans::node_span;
use super::spans::symbol_id;
use crate::core::omni::sitter::model::semantic::Call;
use crate::core::omni::sitter::model::source::SourceFile;
use crate::core::omni::sitter::model::source::Span;
use tree_sitter::Node;

pub(in crate::core::omni) fn extract_calls(source: &SourceFile, root: Node) -> Vec<Call> {
    let mut calls = Vec::new();
    let receiver_types = extract_receiver_types(source, root);
    collect_cst_nodes(root, &mut |node| {
        if !matches!(
            node.kind(),
            "call_expression" | "method_invocation" | "call"
        ) {
            return;
        }
        let callee = node
            .child_by_field_name("function")
            .or_else(|| node.child_by_field_name("name"))
            .or_else(|| node.child_by_field_name("method"))
            .or_else(|| node.named_child(0));
        let Some(callee) = callee else {
            return;
        };
        let span = node_span(source, node);
        let method = ["property", "attribute", "field", "method"]
            .into_iter()
            .find_map(|field| callee.child_by_field_name(field));
        let name_node = method.unwrap_or(callee);
        let name_node = if matches!(
            callee.kind(),
            "member_expression" | "attribute" | "field_expression"
        ) {
            callee
        } else {
            name_node
        };
        let name = crate::core::omni::lexer::node_text(source, name_node).to_owned();
        let mut call = Call::new(symbol_id(source, 3, span.start), span, name);
        let receiver = ["object", "receiver", "operand", "argument"]
            .into_iter()
            .find_map(|field| callee.child_by_field_name(field))
            .or_else(|| {
                ["object", "receiver"]
                    .into_iter()
                    .filter_map(|field| node.child_by_field_name(field))
                    .next()
            });
        if let Some(receiver) = receiver {
            call.set_receiver(node_span(source, receiver));
            let receiver_name = crate::core::omni::lexer::node_text(source, receiver);
            let call_scope = lexical_scope(source, node);
            let mut candidates = receiver_types
                .iter()
                .filter(|(name, _, scope)| name == receiver_name && scope.contains(call_scope))
                .collect::<Vec<_>>();
            candidates.sort_by_key(|(_, _, scope)| scope.len());
            if let Some((_, type_name, _)) = candidates.first() {
                call.set_receiver_type(type_name.clone());
            }
        }
        if let Some(arguments) = node.child_by_field_name("arguments") {
            let mut cursor = arguments.walk();
            for argument in arguments.named_children(&mut cursor) {
                call.add_argument(node_span(source, argument));
            }
        }
        calls.push(call);
    });
    calls
}

pub(super) fn extract_receiver_types(
    source: &SourceFile,
    root: Node,
) -> Vec<(String, String, Span)> {
    let mut receiver_types = Vec::new();
    collect_cst_nodes(root, &mut |node| {
        if !matches!(
            node.kind(),
            "variable_declarator" | "init_declarator" | "declaration"
        ) {
            return;
        }
        let Some(name_node) = node
            .child_by_field_name("name")
            .or_else(|| node.child_by_field_name("declarator"))
            .and_then(first_identifier)
        else {
            return;
        };
        let mut type_node = node.child_by_field_name("type").or_else(|| {
            node.child_by_field_name("value")
                .or_else(|| node.child_by_field_name("initializer"))
                .and_then(|initializer| {
                    if matches!(
                        initializer.kind(),
                        "new_expression" | "object_creation_expression"
                    ) {
                        initializer
                            .child_by_field_name("constructor")
                            .or_else(|| initializer.child_by_field_name("type"))
                            .or_else(|| initializer.named_child(0))
                    } else {
                        None
                    }
                })
        });
        let mut ancestor = node.parent();
        while type_node.is_none() {
            let Some(candidate) = ancestor else { break };
            if matches!(
                candidate.kind(),
                "declaration" | "local_variable_declaration" | "field_declaration"
            ) {
                type_node = candidate.child_by_field_name("type");
            }
            if is_lexical_scope(candidate.kind()) {
                break;
            }
            ancestor = candidate.parent();
        }
        let Some(type_node) = type_node else {
            return;
        };
        let name = crate::core::omni::lexer::node_text(source, name_node).to_owned();
        let type_name = crate::core::omni::lexer::node_text(source, type_node)
            .trim()
            .to_owned();
        if !name.is_empty() && !type_name.is_empty() {
            receiver_types.push((name, type_name, lexical_scope(source, node)));
        }
    });
    receiver_types
}
