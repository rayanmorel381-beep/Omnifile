#[cfg(omni_projection)]
use super::{
    lexer::node_text, sitter::model::source::SourceFile, sitter::spans::node_span,
    symbols::Declaration,
};
use super::{
    sitter::model::{
        ast::{AstExpression, AstFunction, AstModule, Type},
        source::Span,
    },
    symbols::Symbol,
};
#[cfg(omni_projection)]
use tree_sitter::Node;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AstNode {
    Module(AstModule),
    Function(AstFunction),
    Expression(AstExpression),
    Symbol(Symbol),
    Type(Type),
    Statement {
        span: Span,
        text: String,
    },
    Block {
        span: Span,
        statements: Vec<AstNode>,
    },
    Declaration {
        span: Span,
        name: Option<String>,
        kind: String,
        children: Vec<AstNode>,
    },
    Syntax {
        span: Span,
        kind: String,
        children: Vec<AstNode>,
    },
    Unknown {
        span: Span,
        kind: String,
        text: String,
    },
}

#[cfg(omni_projection)]
pub(crate) fn lower(source: &SourceFile, node: Node<'_>, declaration: Declaration) -> AstNode {
    lower_node(source, node, declaration, 0)
}

#[cfg(omni_projection)]
fn lower_node(
    source: &SourceFile,
    node: Node<'_>,
    declaration: Declaration,
    depth: usize,
) -> AstNode {
    let span = node_span(source, node);
    let kind = node.kind().to_owned();
    if depth == 32 {
        return AstNode::Unknown {
            span,
            kind,
            text: node_text(source, node).to_owned(),
        };
    }
    let mut cursor = node.walk();
    let children = node
        .named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .map(|child| lower_node(source, child, declaration, depth + 1))
        .collect();
    if let Some((_, name)) = declaration(node) {
        AstNode::Declaration {
            span,
            name: Some(node_text(source, name).to_owned()),
            kind,
            children,
        }
    } else {
        AstNode::Syntax {
            span,
            kind,
            children,
        }
    }
}
