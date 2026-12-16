use crate::core::omni::ast::AstNode;
use crate::core::omni::sitter::model::source::SourceFile;
use tree_sitter::Node;

pub(super) fn lower(source: &SourceFile, root: Node<'_>) -> AstNode {
    crate::core::omni::ast::lower(source, root, super::symbols::declaration)
}
