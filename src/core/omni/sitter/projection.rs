use super::{
    model::{
        partition::{Boundary, BoundaryKind, SourceUnit},
        source::SourceFile,
    },
    spans::{collect_cst_nodes, node_span},
};
#[cfg(omni_projection)]
use crate::core::omni::{
    ast::AstNode,
    sitter::model::document::Analysis,
    sitter::model::token::TokenStream,
    symbols::{Declaration, extract_with, semantic_data},
};
use tree_sitter::Node;

pub(crate) type BoundaryRule = fn(&str) -> Option<BoundaryKind>;

#[cfg(omni_projection)]
pub(crate) fn analyze(
    source: &SourceFile,
    root: Node<'_>,
    ast: AstNode,
    tokens: TokenStream,
    unit: SourceUnit,
    declaration: Declaration,
) -> Analysis {
    let symbols = extract_with(source, root, &declaration);
    Analysis::new(
        unit,
        tokens,
        Vec::new(),
        ast,
        semantic_data(source, root, symbols),
    )
}

pub(crate) fn partitions(source: &SourceFile, root: Node<'_>, rule: BoundaryRule) -> SourceUnit {
    let mut unit = SourceUnit::new(node_span(source, root));
    unit.add_boundary(Boundary::new(BoundaryKind::File, node_span(source, root)));
    collect_cst_nodes(root, &mut |node| {
        if let Some(kind) = rule(node.kind()) {
            unit.add_boundary(Boundary::new(kind, node_span(source, node)));
        }
    });
    unit
}

#[cfg(any(feature = "sql", feature = "cobol", feature = "swift"))]
pub(crate) fn named_child<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .find(|child| child.kind() == kind)
}

#[cfg(any(feature = "c", feature = "cuda", feature = "opencl"))]
pub(crate) fn declarator_name(mut node: Node<'_>) -> Option<Node<'_>> {
    loop {
        if matches!(
            node.kind(),
            "identifier"
                | "field_identifier"
                | "type_identifier"
                | "namespace_identifier"
                | "operator_name"
                | "destructor_name"
        ) {
            return Some(node);
        }
        node = node
            .child_by_field_name("declarator")
            .or_else(|| node.child_by_field_name("name"))
            .or_else(|| {
                if node.kind() != "parenthesized_declarator"
                    && node.kind() != "reference_declarator"
                {
                    return None;
                }
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .find(|child| child.kind() != "ms_call_modifier")
            })?;
    }
}
