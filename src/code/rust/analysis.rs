use super::{ast::*, lexer::*, parser::*, partitioner::*, sitter_mapper::*, symbols::*};
use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::symbols::CstSymbolExtractor;

use crate::{
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::SourceFile, core::omni::sitter::model::token::TokenStream,
};

pub fn analyze(source: &SourceFile) -> (RustNode, TokenStream, SourceUnit, RustSymbolTable) {
    let tokens = RustLexer::new().lex(source);
    let ast = RustParser::new().parse(source, &tokens);
    let unit = RustPartitioner::new().partition(source, &tokens);
    let mut symbols = RustSymbolTable::new();
    collect_symbols(&ast, &mut symbols);
    (ast, tokens, unit, symbols)
}

fn collect_symbols(node: &RustNode, symbols: &mut RustSymbolTable) {
    collect_symbols_with_parent(node, symbols, None);
}

fn collect_symbols_with_parent(
    node: &RustNode,
    symbols: &mut RustSymbolTable,
    parent: Option<&str>,
) {
    match node {
        RustNode::Crate { items, .. } => {
            for child in items {
                collect_symbols_with_parent(child, symbols, parent);
            }
        }
        RustNode::Module { span, name, items } => {
            if let Some(name) = name {
                let symbol = match parent {
                    Some(parent) => {
                        RustSymbol::with_parent(name, RustSymbolKind::Module, *span, parent)
                    }
                    None => RustSymbol::new(name, RustSymbolKind::Module, *span),
                };
                symbols.insert(symbol);
            }
            for child in items {
                collect_symbols_with_parent(child, symbols, name.as_deref().or(parent));
            }
        }
        RustNode::Function {
            span,
            name,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                let symbol = match parent {
                    Some(parent) => {
                        RustSymbol::with_parent(name, RustSymbolKind::Function, *span, parent)
                    }
                    None => RustSymbol::new(name, RustSymbolKind::Function, *span),
                };
                symbols.insert(symbol);
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    let symbol = match parent {
                        Some(parent) => RustSymbol::with_parent(
                            name,
                            RustSymbolKind::Parameter,
                            parameter.span,
                            parent,
                        ),
                        None => RustSymbol::new(name, RustSymbolKind::Parameter, parameter.span),
                    };
                    symbols.insert(symbol);
                }
            }
            if let Some(body) = body {
                collect_symbols_with_parent(body, symbols, name.as_deref().or(parent));
            }
        }
        RustNode::Struct { span, name, fields } => {
            if let Some(name) = name {
                let symbol = match parent {
                    Some(parent) => {
                        RustSymbol::with_parent(name, RustSymbolKind::Struct, *span, parent)
                    }
                    None => RustSymbol::new(name, RustSymbolKind::Struct, *span),
                };
                symbols.insert(symbol);
            }
            for field in fields {
                collect_symbols_with_parent(field, symbols, name.as_deref().or(parent));
            }
        }
        RustNode::Enum {
            span,
            name,
            variants,
        } => {
            if let Some(name) = name {
                let symbol = match parent {
                    Some(parent) => {
                        RustSymbol::with_parent(name, RustSymbolKind::Enum, *span, parent)
                    }
                    None => RustSymbol::new(name, RustSymbolKind::Enum, *span),
                };
                symbols.insert(symbol);
            }
            for variant in variants {
                collect_symbols_with_parent(variant, symbols, name.as_deref().or(parent));
            }
        }
        RustNode::Trait { span, name, items } => {
            if let Some(name) = name {
                let symbol = match parent {
                    Some(parent) => {
                        RustSymbol::with_parent(name, RustSymbolKind::Trait, *span, parent)
                    }
                    None => RustSymbol::new(name, RustSymbolKind::Trait, *span),
                };
                symbols.insert(symbol);
            }
            for item in items {
                collect_symbols_with_parent(item, symbols, name.as_deref().or(parent));
            }
        }
        RustNode::Impl { target, items, .. } => {
            for item in items {
                match item {
                    RustNode::Function {
                        span,
                        name,
                        parameters,
                        body,
                        ..
                    } => {
                        if let Some(name) = name {
                            let method = match target.as_deref().or(parent) {
                                Some(parent) => RustSymbol::with_parent(
                                    name,
                                    RustSymbolKind::Function,
                                    *span,
                                    parent,
                                ),
                                None => RustSymbol::new(name, RustSymbolKind::Function, *span),
                            };
                            symbols.insert(method);
                        }
                        for parameter in parameters {
                            if let Some(name) = parameter.name.as_deref() {
                                let symbol = RustSymbol::new(
                                    name,
                                    RustSymbolKind::Parameter,
                                    parameter.span,
                                );
                                symbols.insert(symbol);
                            }
                        }
                        if let Some(body) = body {
                            collect_symbols_with_parent(
                                body,
                                symbols,
                                target.as_deref().or(parent),
                            );
                        }
                    }
                    _ => collect_symbols_with_parent(item, symbols, target.as_deref().or(parent)),
                }
            }
        }
        RustNode::Variable { span, name, .. } => {
            let symbol = match parent {
                Some(parent) => {
                    RustSymbol::with_parent(name, RustSymbolKind::Variable, *span, parent)
                }
                None => RustSymbol::new(name, RustSymbolKind::Variable, *span),
            };
            symbols.insert(symbol);
        }
        RustNode::Use { .. } | RustNode::Expression { .. } => {}
    }
}

pub(crate) fn enrich(
    source: &SourceFile,
    root: tree_sitter::Node<'_>,
) -> crate::core::omni::sitter::model::document::Analysis {
    use super::normalize::{rust_ast, rust_symbols};
    use crate::core::omni::sitter::model::document::Analysis;

    let (_, _, _, symbols) = analyze(source);
    let mapper = RustTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = extract_tokens_from_cst(source, root, &combined_token_kind);
    let semantics = CstSymbolExtractor.extract_all(source, root);

    Analysis::new(
        unit,
        tokens,
        rust_symbols(symbols),
        rust_ast(&ast),
        semantics,
    )
}
