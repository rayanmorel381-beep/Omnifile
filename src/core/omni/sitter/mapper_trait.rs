use super::model::{
    partition::SourceUnit,
    source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub trait CstToAstMapper {
    type AstOutput;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> Self::AstOutput;

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        let span = Span::new(
            source.id(),
            root.start_byte() as u32,
            root.end_byte() as u32,
        );
        SourceUnit::new(span)
    }
}
