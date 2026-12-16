use super::{ast as dialect, symbols};
use crate::core::omni::sitter::model::{
    ast::{AstExpression, AstFunction, AstParameter, ExpressionKind, Type, TypeKind},
    document::GenericSymbol,
};
use crate::core::omni::{
    ast::AstNode,
    symbols::{Symbol, SymbolKind},
};

pub(super) fn rust_ast(node: &dialect::RustNode) -> AstNode {
    use dialect::RustNode::*;
    match node {
        Crate { span, items } => AstNode::Declaration {
            span: *span,
            name: None,
            kind: "rust.crate".into(),
            children: items.iter().map(rust_ast).collect(),
        },
        Module { span, name, items } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "rust.module".into(),
            children: items.iter().map(rust_ast).collect(),
        },
        Function {
            span,
            name,
            parameters,
            return_type,
            body,
            async_,
            unsafe_,
        } => {
            let mut function = AstFunction::new(*span, name.clone());
            function.set_async(*async_);
            function.set_unsafe(*unsafe_);
            if let Some(return_type) = return_type {
                function.set_return_type(Type::new(
                    *span,
                    TypeKind::Named,
                    Some(return_type.clone()),
                ));
            }
            for parameter in parameters {
                let type_ = parameter
                    .type_name
                    .as_ref()
                    .map(|t| Type::new(parameter.span, TypeKind::Named, Some(t.clone())));
                function.add_parameter(AstParameter::new(
                    parameter.span,
                    parameter.name.clone(),
                    type_,
                ));
            }
            if let Some(body) = body {
                function.add_body_node(rust_ast(body));
            }
            AstNode::Function(function)
        }
        Struct { span, name, fields } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "rust.struct".into(),
            children: fields.iter().map(rust_ast).collect(),
        },
        Enum {
            span,
            name,
            variants,
        } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "rust.enum".into(),
            children: variants.iter().map(rust_ast).collect(),
        },
        Trait { span, name, items } => AstNode::Declaration {
            span: *span,
            name: name.clone(),
            kind: "rust.trait".into(),
            children: items.iter().map(rust_ast).collect(),
        },
        Impl {
            span,
            target,
            items,
        } => AstNode::Declaration {
            span: *span,
            name: target.clone(),
            kind: "rust.impl".into(),
            children: items.iter().map(rust_ast).collect(),
        },
        Use { span, path } => AstNode::Declaration {
            span: *span,
            name: Some(path.clone()),
            kind: "rust.use".into(),
            children: Vec::new(),
        },
        Variable {
            span,
            name,
            type_name: _,
        } => AstNode::Symbol(Symbol::new(name, SymbolKind::Variable, *span)),
        Expression { span, text } => {
            AstNode::Expression(AstExpression::new(*span, ExpressionKind::Unknown, text))
        }
    }
}

pub(super) fn rust_symbols(table: symbols::RustSymbolTable) -> Vec<GenericSymbol> {
    table
        .iter()
        .map(|symbol| GenericSymbol {
            name: symbol.name.clone(),
            kind: rust_kind(symbol.kind),
            span: symbol.span,
        })
        .collect()
}

fn rust_kind(kind: symbols::RustSymbolKind) -> SymbolKind {
    use symbols::RustSymbolKind::*;
    match kind {
        Module => SymbolKind::Module,
        Struct => SymbolKind::Struct,
        Enum => SymbolKind::Enum,
        Trait => SymbolKind::Trait,
        Impl => SymbolKind::Impl,
        Function => SymbolKind::Function,
        Const => SymbolKind::Constant,
        Static => SymbolKind::Static,
        Type => SymbolKind::Type,
        Macro => SymbolKind::Macro,
        Variable => SymbolKind::Variable,
        Parameter => SymbolKind::Parameter,
        Field => SymbolKind::Field,
        Variant => SymbolKind::EnumVariant,
    }
}
