use super::{lexer, sitter_mapper::TypeScriptTreeSitterMapper, symbols};
use crate::core::omni::sitter::{
    mapper_trait::CstToAstMapper,
    model::{document::Analysis, source::SourceFile},
    projection,
};
use tree_sitter::Node;

pub(crate) fn analyze(source: &SourceFile, root: Node<'_>) -> Analysis {
    let mapper = TypeScriptTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = lexer::lex(source, root);
    projection::analyze(source, root, ast, tokens, unit, symbols::declaration)
}
