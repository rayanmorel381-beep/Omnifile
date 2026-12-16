use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::Span;

use crate::core::omni::ast::AstNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstModule {
    span: Span,
    name: Option<String>,
    path: Option<String>,
    children: Vec<AstNode>,
}

record!(AstModule {
    children,
    name,
    path,
    span
});
