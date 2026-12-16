use super::{ast::*, lexer::*, parser::*, partitioner::*, sitter_mapper::*, symbols::*};
use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::symbols::CstSymbolExtractor;

use crate::{
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::SourceFile, core::omni::sitter::model::token::TokenStream,
};

pub fn analyze(source: &SourceFile) -> (CppNode, TokenStream, SourceUnit, CppSymbolTable) {
    let tokens = CppLexer::new().lex(source);
    let ast = CppParser::new().parse(source, &tokens);
    let unit = CppPartitioner::new().partition(source, &tokens);
    let mut symbols = CppSymbolTable::new();
    collect_symbols(&ast, &mut symbols);
    (ast, tokens, unit, symbols)
}

fn collect_symbols(node: &CppNode, symbols: &mut CppSymbolTable) {
    match node {
        CppNode::TranslationUnit { declarations, .. } => {
            for child in declarations {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Namespace {
            span,
            name,
            declarations,
        } => {
            if let Some(name) = name {
                symbols.insert(CppSymbol::new(name, CppSymbolKind::Namespace, *span));
            }
            for child in declarations {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Class {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(CppSymbol::new(name, CppSymbolKind::Class, *span));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Struct {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(CppSymbol::new(name, CppSymbolKind::Struct, *span));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Function {
            span,
            name,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                symbols.insert(CppSymbol::new(name, CppSymbolKind::Function, *span));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(CppSymbol::new(
                        name,
                        CppSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        CppNode::Variable { span, name, .. } => {
            symbols.insert(CppSymbol::new(name, CppSymbolKind::Variable, *span))
        }
        CppNode::Parameter { span, name, .. } => {
            symbols.insert(CppSymbol::new(name, CppSymbolKind::Parameter, *span))
        }
        CppNode::Block { statements, .. } => {
            for child in statements {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Syntax { children, .. } => {
            for child in children {
                collect_symbols(child, symbols);
            }
        }
        CppNode::Expression { .. } | CppNode::Statement { .. } => {}
    }
}

pub(crate) fn enrich(
    source: &SourceFile,
    root: tree_sitter::Node<'_>,
) -> crate::core::omni::sitter::model::document::Analysis {
    use super::normalize::{cpp_ast, cpp_symbols};
    use crate::core::omni::sitter::model::document::Analysis;

    let (_, _, _, symbols) = analyze(source);
    let mapper = CppTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = extract_tokens_from_cst(source, root, &combined_token_kind);
    let semantics = CstSymbolExtractor.extract_all(source, root);

    Analysis::new(unit, tokens, cpp_symbols(symbols), cpp_ast(&ast), semantics)
}
