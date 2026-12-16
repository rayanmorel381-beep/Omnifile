use super::{ast as dialect, symbols};
use crate::core::omni::sitter::model::{
    ast::{AstExpression, AstFunction, AstParameter, ExpressionKind, Type, TypeKind},
    document::GenericSymbol,
};
use crate::core::omni::{
    ast::AstNode,
    symbols::{Symbol, SymbolKind},
};

pub(super) fn python_ast(node: &dialect::PythonNode) -> AstNode {
    use dialect::PythonNode::*;
    match node {
        Module { span, statements } | Block { span, statements } => AstNode::Block {
            span: *span,
            statements: statements.iter().map(python_ast).collect(),
        },
        Import { span, names } => AstNode::Declaration {
            span: *span,
            name: None,
            kind: "python.import".into(),
            children: names
                .iter()
                .map(|n| AstNode::Symbol(Symbol::new(n.name.clone(), SymbolKind::Import, n.span)))
                .collect(),
        },
        FromImport {
            span,
            module,
            names,
        } => AstNode::Declaration {
            span: *span,
            name: Some(module.clone()),
            kind: "python.from_import".into(),
            children: names
                .iter()
                .map(|n| AstNode::Symbol(Symbol::new(n.name.clone(), SymbolKind::Import, n.span)))
                .collect(),
        },
        Class {
            span,
            name,
            bases,
            body,
        } => {
            let mut children = bases
                .iter()
                .map(|b| AstNode::Symbol(Symbol::new(b.clone(), SymbolKind::Type, *span)))
                .collect::<Vec<_>>();
            children.extend(body.iter().map(python_ast));
            AstNode::Declaration {
                span: *span,
                name: name.clone(),
                kind: "python.class".into(),
                children,
            }
        }
        Function {
            span,
            name,
            parameters,
            body,
            async_,
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            function.set_async(*async_);
            for parameter in parameters {
                let type_ = parameter
                    .type_annotation
                    .as_ref()
                    .map(|t| Type::new(parameter.span, TypeKind::Named, Some(t.clone())));
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    type_,
                ));
            }
            for stmt in body {
                function.add_body_node(python_ast(stmt));
            }
            AstNode::Function(function)
        }
        Lambda {
            span,
            parameters,
            body,
        } => {
            let mut function = AstFunction::new(*span, None);
            for parameter in parameters {
                let type_ = parameter
                    .type_annotation
                    .as_ref()
                    .map(|t| Type::new(parameter.span, TypeKind::Named, Some(t.clone())));
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    type_,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(python_ast(body));
            }
            AstNode::Function(function)
        }
        Variable { span, name } => AstNode::Symbol(Symbol::new(name, SymbolKind::Variable, *span)),
        Parameter { span, name } => {
            AstNode::Symbol(Symbol::new(name, SymbolKind::Parameter, *span))
        }
        Call {
            span,
            function,
            arguments,
        } => AstNode::Expression(AstExpression::with_children(
            *span,
            ExpressionKind::Call,
            "call",
            function
                .iter()
                .map(|f| python_ast(f))
                .chain(arguments.iter().map(python_ast))
                .collect(),
        )),
        Expression { span, text } => {
            AstNode::Expression(AstExpression::new(*span, ExpressionKind::Unknown, text))
        }
        Statement { span, text } => AstNode::Statement {
            span: *span,
            text: text.clone(),
        },
    }
}

pub(super) fn python_symbols(table: symbols::PythonSymbolTable) -> Vec<GenericSymbol> {
    table
        .iter()
        .map(|symbol| GenericSymbol {
            name: symbol.name.clone(),
            kind: python_kind(symbol.kind),
            span: symbol.span,
        })
        .collect()
}

fn python_kind(kind: symbols::PythonSymbolKind) -> SymbolKind {
    use symbols::PythonSymbolKind::*;
    match kind {
        Module => SymbolKind::Module,
        Class => SymbolKind::Class,
        Function => SymbolKind::Function,
        Method => SymbolKind::Method,
        Variable => SymbolKind::Variable,
        Parameter => SymbolKind::Parameter,
        Import => SymbolKind::Import,
        Attribute => SymbolKind::Field,
        Type => SymbolKind::Type,
    }
}
