use super::{ast as dialect, symbols};
use crate::core::omni::sitter::model::{
    ast::{AstExpression, AstFunction, AstParameter, ExpressionKind},
    document::GenericSymbol,
};
use crate::core::omni::{
    ast::AstNode,
    symbols::{Symbol, SymbolKind},
};

pub(super) fn javascript_ast(node: &dialect::JavaScriptNode) -> AstNode {
    use dialect::JavaScriptNode::*;
    match node {
        Program { span, statements } | Block { span, statements } => AstNode::Block {
            span: *span,
            statements: statements.iter().map(javascript_ast).collect(),
        },
        Import {
            span,
            source,
            specifiers,
        } => AstNode::Declaration {
            span: *span,
            name: Some(source.clone()),
            kind: "javascript.import".into(),
            children: specifiers
                .iter()
                .map(|specifier| AstNode::Declaration {
                    span: specifier.span,
                    name: specifier.local.clone(),
                    kind: "javascript.import_specifier".into(),
                    children: specifier
                        .imported
                        .iter()
                        .map(|imported| AstNode::Statement {
                            span: specifier.span,
                            text: imported.clone(),
                        })
                        .collect(),
                })
                .collect(),
        },
        Export { span, declaration } => AstNode::Declaration {
            span: *span,
            name: None,
            kind: "javascript.export".into(),
            children: declaration
                .iter()
                .map(|node| javascript_ast(node))
                .collect(),
        },
        Function {
            span,
            name,
            parameters,
            body,
            async_,
            generator,
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            function.set_async(*async_);
            function.set_generator(*generator);
            for parameter in parameters {
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    None,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(javascript_ast(body));
            }
            AstNode::Function(function)
        }
        Method {
            span,
            name,
            parameters,
            body,
            async_,
            ..
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            function.set_async(*async_);
            for parameter in parameters {
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    None,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(javascript_ast(body));
            }
            AstNode::Function(function)
        }
        ArrowFunction {
            span,
            parameters,
            body,
            async_,
        } => {
            let mut function = AstFunction::new(*span, None);
            function.set_async(*async_);
            for parameter in parameters {
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    None,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(javascript_ast(body));
            }
            AstNode::Function(function)
        }
        Class {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "javascript.class".into(),
            children: members.iter().map(javascript_ast).collect(),
        },
        Variable {
            span,
            name,
            initializer,
            ..
        } => AstNode::Declaration {
            span: *span,
            name: Some(name.clone()),
            kind: "javascript.variable".to_owned(),
            children: std::iter::once(AstNode::Symbol(Symbol::new(
                name,
                SymbolKind::Variable,
                *span,
            )))
            .chain(initializer.iter().map(|node| javascript_ast(node)))
            .collect(),
        },
        Parameter { span, name } => {
            AstNode::Symbol(Symbol::new(name, SymbolKind::Parameter, *span))
        }
        Call {
            span,
            callee,
            arguments,
        } => AstNode::Expression(AstExpression::with_children(
            *span,
            ExpressionKind::Call,
            "call",
            callee
                .iter()
                .map(|node| javascript_ast(node))
                .chain(arguments.iter().map(javascript_ast))
                .collect(),
        )),
        Expression { span, text } => {
            AstNode::Expression(AstExpression::new(*span, ExpressionKind::Unknown, text))
        }
        Statement { span, text } => AstNode::Statement {
            span: *span,
            text: text.clone(),
        },
        Syntax {
            span,
            kind,
            text,
            children,
        } => {
            let children = children.iter().map(javascript_ast).collect::<Vec<_>>();
            if children.is_empty() {
                AstNode::Unknown {
                    span: *span,
                    kind: format!("javascript.{kind}"),
                    text: text.clone(),
                }
            } else {
                AstNode::Declaration {
                    span: *span,
                    name: None,
                    kind: format!("javascript.{kind}"),
                    children,
                }
            }
        }
    }
}

pub(super) fn javascript_symbols(table: symbols::JavaScriptSymbolTable) -> Vec<GenericSymbol> {
    table
        .iter()
        .map(|symbol| GenericSymbol {
            name: symbol.name.clone(),
            kind: javascript_kind(symbol.kind),
            span: symbol.span,
        })
        .collect()
}

fn javascript_kind(kind: symbols::JavaScriptSymbolKind) -> SymbolKind {
    use symbols::JavaScriptSymbolKind::*;
    match kind {
        Variable => SymbolKind::Variable,
        Constant => SymbolKind::Constant,
        Function => SymbolKind::Function,
        Class => SymbolKind::Class,
        Method => SymbolKind::Method,
        Parameter => SymbolKind::Parameter,
        Property => SymbolKind::Field,
        Import => SymbolKind::Import,
        Export => SymbolKind::Import,
        Namespace => SymbolKind::Namespace,
    }
}
