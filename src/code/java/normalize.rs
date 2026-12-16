use super::{ast as dialect, symbols};
use crate::core::omni::sitter::model::{
    ast::{AstExpression, AstFunction, AstParameter, ExpressionKind, Type, TypeKind},
    document::GenericSymbol,
};
use crate::core::omni::{
    ast::AstNode,
    symbols::{Symbol, SymbolKind},
};

pub(super) fn java_ast(node: &dialect::JavaNode) -> AstNode {
    use dialect::JavaNode::*;
    match node {
        CompilationUnit {
            span, declarations, ..
        } => AstNode::Declaration {
            span: *span,
            name: None,
            kind: "java.compilation_unit".into(),
            children: declarations.iter().map(java_ast).collect(),
        },
        Package { span, name } => AstNode::Declaration {
            span: *span,
            name: Some(name.clone()),
            kind: "java.package".into(),
            children: Vec::new(),
        },
        Import { span, name, .. } => AstNode::Declaration {
            span: *span,
            name: Some(name.clone()),
            kind: "java.import".into(),
            children: Vec::new(),
        },
        Class {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "java.class".into(),
            children: members.iter().map(java_ast).collect(),
        },
        Interface {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "java.interface".into(),
            children: members.iter().map(java_ast).collect(),
        },
        Enum {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "java.enum".into(),
            children: members.iter().map(java_ast).collect(),
        },
        Method {
            span,
            name,
            return_type,
            parameters,
            body,
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            for parameter in parameters {
                let type_ = parameter
                    .type_name
                    .as_ref()
                    .map(|name| Type::new(parameter.span, TypeKind::Named, Some(name.clone())));
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    type_,
                ));
            }
            if let Some(return_type) = return_type {
                function.set_return_type(Type::new(
                    *span,
                    TypeKind::Named,
                    Some(return_type.clone()),
                ));
            }
            if let Some(body) = body {
                function.add_body_node(java_ast(body));
            }
            AstNode::Function(function)
        }
        Constructor {
            span,
            name,
            parameters,
            body,
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            for parameter in parameters {
                let type_ = parameter
                    .type_name
                    .as_ref()
                    .map(|name| Type::new(parameter.span, TypeKind::Named, Some(name.clone())));
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    type_,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(java_ast(body));
            }
            AstNode::Function(function)
        }
        Field { span, name, .. } => AstNode::Symbol(Symbol::new(name, SymbolKind::Field, *span)),
        Parameter { span, name, .. } => {
            AstNode::Symbol(Symbol::new(name, SymbolKind::Parameter, *span))
        }
        Block { span, statements } => AstNode::Block {
            span: *span,
            statements: statements.iter().map(java_ast).collect(),
        },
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
            let children = children.iter().map(java_ast).collect::<Vec<_>>();
            if children.is_empty() {
                AstNode::Unknown {
                    span: *span,
                    kind: format!("java.{kind}"),
                    text: text.clone(),
                }
            } else {
                AstNode::Declaration {
                    span: *span,
                    name: None,
                    kind: format!("java.{kind}"),
                    children,
                }
            }
        }
        Expression { span, text } => {
            AstNode::Expression(AstExpression::new(*span, ExpressionKind::Unknown, text))
        }
    }
}

pub(super) fn java_symbols(table: symbols::JavaSymbolTable) -> Vec<GenericSymbol> {
    table
        .iter()
        .map(|symbol| GenericSymbol {
            name: symbol.name.clone(),
            kind: java_kind(symbol.kind),
            span: symbol.span,
        })
        .collect()
}

fn java_kind(kind: symbols::JavaSymbolKind) -> SymbolKind {
    use symbols::JavaSymbolKind::*;
    match kind {
        Package => SymbolKind::Module,
        Class => SymbolKind::Class,
        Interface => SymbolKind::Interface,
        Enum => SymbolKind::Enum,
        Record => SymbolKind::Type,
        Method => SymbolKind::Method,
        Constructor => SymbolKind::Constructor,
        Field => SymbolKind::Field,
        Parameter => SymbolKind::Parameter,
        Variable => SymbolKind::Variable,
        Type => SymbolKind::Type,
    }
}
