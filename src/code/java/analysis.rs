use super::{ast::*, lexer::*, parser::*, partitioner::*, sitter_mapper::*, symbols::*};
use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::symbols::CstSymbolExtractor;

use crate::{
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::SourceFile, core::omni::sitter::model::token::TokenStream,
};

pub fn analyze(source: &SourceFile) -> (JavaNode, TokenStream, SourceUnit, JavaSymbolTable) {
    let tokens = JavaLexer::new().lex(source);
    let ast = JavaParser::new().parse(source, &tokens);
    let unit = JavaPartitioner::new().partition(source, &tokens);
    let mut symbols = JavaSymbolTable::new();
    collect_symbols(&ast, &mut symbols);
    (ast, tokens, unit, symbols)
}

fn collect_symbols(node: &JavaNode, symbols: &mut JavaSymbolTable) {
    match node {
        JavaNode::CompilationUnit {
            package,
            declarations,
            ..
        } => {
            if let Some(package) = package {
                symbols.insert(JavaSymbol::new(
                    &package.name,
                    JavaSymbolKind::Package,
                    package.span,
                ));
            }
            for child in declarations {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Package { span, name } => {
            symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Package, *span))
        }
        JavaNode::Class {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Class, *span));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Interface {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Interface, *span));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Enum {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Enum, *span));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Method {
            span,
            name,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Method, *span));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(JavaSymbol::new(
                        name,
                        JavaSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        JavaNode::Constructor {
            span,
            name,
            parameters,
            body,
        } => {
            if let Some(name) = name {
                symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Constructor, *span));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(JavaSymbol::new(
                        name,
                        JavaSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        JavaNode::Field { span, name, .. } => {
            symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Field, *span))
        }
        JavaNode::Parameter { span, name, .. } => {
            symbols.insert(JavaSymbol::new(name, JavaSymbolKind::Parameter, *span))
        }
        JavaNode::Block { statements, .. } => {
            for child in statements {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Syntax { children, .. } => {
            for child in children {
                collect_symbols(child, symbols);
            }
        }
        JavaNode::Import { .. } | JavaNode::Statement { .. } | JavaNode::Expression { .. } => {}
    }
}

pub(crate) fn enrich(
    source: &SourceFile,
    root: tree_sitter::Node<'_>,
) -> crate::core::omni::sitter::model::document::Analysis {
    use super::normalize::{java_ast, java_symbols};
    use crate::core::omni::sitter::model::document::Analysis;

    let (_, _, _, symbols) = analyze(source);
    let mapper = JavaTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = extract_tokens_from_cst(source, root, &combined_token_kind);
    let semantics = CstSymbolExtractor.extract_all(source, root);

    Analysis::new(
        unit,
        tokens,
        java_symbols(symbols),
        java_ast(&ast),
        semantics,
    )
}
