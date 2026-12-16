use super::{ast::*, lexer::*, parser::*, partitioner::*, sitter_mapper::*, symbols::*};
use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::symbols::CstSymbolExtractor;

use crate::{
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::SourceFile, core::omni::sitter::model::token::TokenStream,
};

pub fn analyze(
    source: &SourceFile,
) -> (
    JavaScriptNode,
    TokenStream,
    SourceUnit,
    JavaScriptSymbolTable,
) {
    let tokens = JavaScriptLexer::new().lex(source);
    let ast = JavaScriptParser::new().parse(source, &tokens);
    let unit = JavaScriptPartitioner::new().partition(source, &tokens);
    let mut symbols = JavaScriptSymbolTable::new();
    collect_symbols(&ast, &mut symbols);
    (ast, tokens, unit, symbols)
}

fn collect_symbols(node: &JavaScriptNode, symbols: &mut JavaScriptSymbolTable) {
    match node {
        JavaScriptNode::Program { statements, .. } | JavaScriptNode::Block { statements, .. } => {
            for child in statements {
                collect_symbols(child, symbols);
            }
        }
        JavaScriptNode::Import {
            span, specifiers, ..
        } => {
            for specifier in specifiers {
                if let Some(name) = specifier.local.as_deref() {
                    symbols.insert(JavaScriptSymbol::new(
                        name,
                        JavaScriptSymbolKind::Import,
                        specifier.span,
                    ));
                }
            }
            if specifiers.is_empty() {
                symbols.insert(JavaScriptSymbol::new(
                    "<import>",
                    JavaScriptSymbolKind::Import,
                    *span,
                ));
            }
        }
        JavaScriptNode::Export { declaration, .. } => {
            if let Some(declaration) = declaration {
                collect_symbols(declaration, symbols);
            }
        }
        JavaScriptNode::Function {
            span,
            name,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                symbols.insert(JavaScriptSymbol::new(
                    name,
                    JavaScriptSymbolKind::Function,
                    *span,
                ));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(JavaScriptSymbol::new(
                        name,
                        JavaScriptSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        JavaScriptNode::ArrowFunction {
            parameters, body, ..
        } => {
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(JavaScriptSymbol::new(
                        name,
                        JavaScriptSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        JavaScriptNode::Class {
            span,
            name,
            members,
        } => {
            if let Some(name) = name {
                symbols.insert(JavaScriptSymbol::new(
                    name,
                    JavaScriptSymbolKind::Class,
                    *span,
                ));
            }
            for child in members {
                collect_symbols(child, symbols);
            }
        }
        JavaScriptNode::Method {
            span,
            name,
            parameters,
            body,
            ..
        } => {
            if let Some(name) = name {
                symbols.insert(JavaScriptSymbol::new(
                    name,
                    JavaScriptSymbolKind::Method,
                    *span,
                ));
            }
            for parameter in parameters {
                if let Some(name) = parameter.name.as_deref() {
                    symbols.insert(JavaScriptSymbol::new(
                        name,
                        JavaScriptSymbolKind::Parameter,
                        parameter.span,
                    ));
                }
            }
            if let Some(body) = body {
                collect_symbols(body, symbols);
            }
        }
        JavaScriptNode::Variable {
            span,
            name,
            kind,
            initializer,
        } => {
            let symbol_kind = match kind {
                JavaScriptVariableKind::Const => JavaScriptSymbolKind::Constant,
                JavaScriptVariableKind::Let | JavaScriptVariableKind::Var => {
                    JavaScriptSymbolKind::Variable
                }
            };
            symbols.insert(JavaScriptSymbol::new(name, symbol_kind, *span));
            if let Some(initializer) = initializer {
                collect_symbols(initializer, symbols);
            }
        }
        JavaScriptNode::Parameter { span, name } => symbols.insert(JavaScriptSymbol::new(
            name,
            JavaScriptSymbolKind::Parameter,
            *span,
        )),
        JavaScriptNode::Call {
            callee, arguments, ..
        } => {
            if let Some(callee) = callee {
                collect_symbols(callee, symbols);
            }
            for argument in arguments {
                collect_symbols(argument, symbols);
            }
        }
        JavaScriptNode::Syntax { children, .. } => {
            for child in children {
                collect_symbols(child, symbols);
            }
        }
        JavaScriptNode::Expression { .. } | JavaScriptNode::Statement { .. } => {}
    }
}

pub(crate) fn enrich(
    source: &SourceFile,
    root: tree_sitter::Node<'_>,
) -> crate::core::omni::sitter::model::document::Analysis {
    use super::normalize::{javascript_ast, javascript_symbols};
    use crate::core::omni::sitter::model::document::Analysis;

    let (_, _, _, symbols) = analyze(source);
    let mapper = JavaScriptTreeSitterMapper;
    let ast = mapper.map_cst_to_ast(source, root, source.id());
    let unit = mapper.map_cst_to_source_unit(source, root);
    let tokens = extract_tokens_from_cst(source, root, &combined_token_kind);
    let semantics = CstSymbolExtractor.extract_all(source, root);

    Analysis::new(
        unit,
        tokens,
        javascript_symbols(symbols),
        javascript_ast(&ast),
        semantics,
    )
}
