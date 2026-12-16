use super::{ast as dialect, symbols};
use crate::core::omni::sitter::model::{
    ast::{AstExpression, AstFunction, AstParameter, ExpressionKind, Type, TypeKind},
    document::GenericSymbol,
};
use crate::core::omni::{
    ast::AstNode,
    symbols::{Symbol, SymbolKind},
};

pub(super) fn cpp_ast(node: &dialect::CppNode) -> AstNode {
    use dialect::CppNode::*;
    match node {
        TranslationUnit { span, declarations } => AstNode::Declaration {
            span: *span,
            name: None,
            kind: "cpp.translation_unit".into(),
            children: declarations.iter().map(cpp_ast).collect(),
        },
        Namespace {
            span,
            name,
            declarations,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "cpp.namespace".into(),
            children: declarations.iter().map(cpp_ast).collect(),
        },
        Class {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "cpp.class".into(),
            children: members.iter().map(cpp_ast).collect(),
        },
        Struct {
            span,
            name,
            members,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "cpp.struct".into(),
            children: members.iter().map(cpp_ast).collect(),
        },
        Function {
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
                function.add_body_node(cpp_ast(body));
            }
            AstNode::Function(function)
        }
        Variable { span, name, .. } => {
            AstNode::Symbol(Symbol::new(name, SymbolKind::Variable, *span))
        }
        Parameter { span, name, .. } => {
            AstNode::Symbol(Symbol::new(name, SymbolKind::Parameter, *span))
        }
        Block { span, statements } => AstNode::Block {
            span: *span,
            statements: statements.iter().map(cpp_ast).collect(),
        },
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
            let children = children.iter().map(cpp_ast).collect::<Vec<_>>();
            if children.is_empty() {
                AstNode::Unknown {
                    span: *span,
                    kind: format!("cpp.{kind}"),
                    text: text.clone(),
                }
            } else {
                AstNode::Declaration {
                    span: *span,
                    name: None,
                    kind: format!("cpp.{kind}"),
                    children,
                }
            }
        }
    }
}

pub(super) fn cpp_symbols(table: symbols::CppSymbolTable) -> Vec<GenericSymbol> {
    table
        .iter()
        .map(|symbol| GenericSymbol {
            name: symbol.name.clone(),
            kind: cpp_kind(symbol.kind),
            span: symbol.span,
        })
        .collect()
}

fn cpp_kind(kind: symbols::CppSymbolKind) -> SymbolKind {
    use symbols::CppSymbolKind::*;
    match kind {
        Namespace => SymbolKind::Namespace,
        Class => SymbolKind::Class,
        Struct => SymbolKind::Struct,
        Enum => SymbolKind::Enum,
        Function => SymbolKind::Function,
        Method => SymbolKind::Method,
        Variable => SymbolKind::Variable,
        Parameter => SymbolKind::Parameter,
        Type => SymbolKind::Type,
        Field => SymbolKind::Field,
    }
}
