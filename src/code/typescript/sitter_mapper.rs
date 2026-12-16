use super::{ast, partitioner};
use crate::core::omni::ast::AstNode;
use crate::core::omni::sitter::{
    mapper_trait::CstToAstMapper,
    model::{
        partition::SourceUnit,
        source::{FileId, SourceFile},
    },
};
use tree_sitter::Node;

pub(super) struct TypeScriptTreeSitterMapper;

impl CstToAstMapper for TypeScriptTreeSitterMapper {
    type AstOutput = AstNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node<'_>, _: FileId) -> AstNode {
        ast::lower(source, root)
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node<'_>) -> SourceUnit {
        partitioner::partition(source, root)
    }
}
