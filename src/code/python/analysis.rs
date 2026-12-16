use super::{ast::*, lexer::*, parser::*, partitioner::*, sitter_mapper::*, symbols::*};
use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::symbols::CstSymbolExtractor;

use crate::{
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::SourceFile, core::omni::sitter::model::token::TokenStream,
};

pub fn analyze(source: &SourceFile) -> (PythonNode, TokenStream, SourceUnit, PythonSymbolTable) {
    let tokens = PythonLexer::new().lex(source);
    let ast = PythonParser::new().parse(source, &tokens);
    let unit = PythonPartitioner::new().partition(source, &tokens);
    let mut symbols = PythonSymbolTable::new();
    let module_span =
        crate::core::omni::sitter::model::source::Span::new(source.id(), 0, source.len() as u32);
    symbols.insert(PythonSymbol::new(
        source
            .path()
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("<module>"),
        PythonSymbolKind::Module,
        module_span,
    ));
    collect_symbols(&ast, &mut symbols);
    (ast, tokens, unit, symbols)
}

pub(crate) fn enrich(
    source: &SourceFile,
    root: tree_sitter::Node<'_>,
) -> crate::core::omni::sitter::model::document::Analysis {
    use super::normalize::{python_ast, python_symbols};
    use crate::core::omni::sitter::model::document::Analysis;

    let (_, _, _, symbols) = analyze(source);
    let mapper = PythonTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = extract_tokens_from_cst(source, root, &combined_token_kind);
    let semantics = CstSymbolExtractor.extract_all(source, root);

    Analysis::new(
        unit,
        tokens,
        python_symbols(symbols),
        python_ast(&ast),
        semantics,
    )
}

fn collect_symbols(node: &PythonNode, symbols: &mut PythonSymbolTable) {
    match node {
        PythonNode::Class {
            name, span, body, ..
        } => {
            if let Some(name) = name {
                symbols.insert(PythonSymbol::new(name, PythonSymbolKind::Class, *span));
            }
            for child in body {
                collect_symbols(child, symbols);
            }
        }
        PythonNode::Function {
            name,
            span,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                symbols.insert(PythonSymbol::new(name, PythonSymbolKind::Function, *span));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(PythonSymbol::new(
                        name,
                        PythonSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            for child in body {
                collect_symbols(child, symbols);
            }
        }
        PythonNode::Lambda {
            parameters, body, ..
        } => {
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(PythonSymbol::new(
                        name,
                        PythonSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        PythonNode::Import { names, .. } | PythonNode::FromImport { names, .. } => {
            for name in names {
                symbols.insert(PythonSymbol::new(
                    name.alias.as_deref().unwrap_or(&name.name),
                    PythonSymbolKind::Import,
                    name.span,
                ));
            }
        }
        PythonNode::Variable { name, span } => {
            symbols.insert(PythonSymbol::new(name, PythonSymbolKind::Variable, *span));
        }
        PythonNode::Parameter { name, span } => {
            symbols.insert(PythonSymbol::new(name, PythonSymbolKind::Parameter, *span));
        }
        PythonNode::Module { statements, .. } | PythonNode::Block { statements, .. } => {
            for child in statements {
                collect_symbols(child, symbols);
            }
        }
        PythonNode::Call {
            function,
            arguments,
            ..
        } => {
            if let Some(function) = function {
                collect_symbols(function, symbols);
            }
            for argument in arguments {
                collect_symbols(argument, symbols);
            }
        }
        _ => {}
    }
}
