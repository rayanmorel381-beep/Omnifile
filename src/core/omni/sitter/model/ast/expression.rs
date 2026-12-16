use crate::core::omni::sitter::model::export::{record, variant};

use crate::core::omni::sitter::model::source::Span;

use crate::core::omni::ast::AstNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    Literal,
    Identifier,
    Binary,
    Unary,
    Assignment,
    Call,
    MemberAccess,
    Index,
    Conditional,
    Lambda,
    Cast,
    Constructor,
    Await,
    Yield,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstExpression {
    span: Span,
    kind: ExpressionKind,
    text: String,
    children: Vec<AstNode>,
}

impl AstExpression {
    pub fn new(span: Span, kind: ExpressionKind, text: impl Into<String>) -> Self {
        Self {
            span,
            kind,
            text: text.into(),
            children: Vec::new(),
        }
    }

    pub fn with_children(
        span: Span,
        kind: ExpressionKind,
        text: impl Into<String>,
        children: Vec<AstNode>,
    ) -> Self {
        Self {
            span,
            kind,
            text: text.into(),
            children,
        }
    }
}

record!(AstExpression {
    children,
    kind,
    span,
    text
});
variant!(ExpressionKind {
    Literal,
    Identifier,
    Binary,
    Unary,
    Assignment,
    Call,
    MemberAccess,
    Index,
    Conditional,
    Lambda,
    Cast,
    Constructor,
    Await,
    Yield,
    Unknown
});
