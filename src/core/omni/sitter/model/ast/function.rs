use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::Span;

use super::Type;
use crate::core::omni::ast::AstNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstParameter {
    span: Span,
    name: Option<String>,
    type_: Option<Type>,
    mutable: bool,
    variadic: bool,
}

impl AstParameter {
    pub fn new(span: Span, name: Option<String>, type_: Option<Type>) -> Self {
        Self {
            span,
            name,
            type_,
            mutable: false,
            variadic: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstFunction {
    span: Span,
    name: Option<String>,
    parameters: Vec<AstParameter>,
    return_type: Option<Type>,
    body: Vec<AstNode>,
    async_: bool,
    generator: bool,
    unsafe_: bool,
    public: bool,
}

impl AstFunction {
    pub fn new(span: Span, name: Option<String>) -> Self {
        Self {
            span,
            name,
            parameters: Vec::new(),
            return_type: None,
            body: Vec::new(),
            async_: false,
            generator: false,
            unsafe_: false,
            public: false,
        }
    }

    pub fn add_parameter(&mut self, parameter: AstParameter) {
        self.parameters.push(parameter);
    }

    pub fn add_body_node(&mut self, node: AstNode) {
        self.body.push(node);
    }

    pub fn set_return_type(&mut self, type_: Type) {
        self.return_type = Some(type_);
    }

    pub fn set_async(&mut self, value: bool) {
        self.async_ = value;
    }

    pub fn set_generator(&mut self, value: bool) {
        self.generator = value;
    }

    pub fn set_unsafe(&mut self, value: bool) {
        self.unsafe_ = value;
    }
}

record!(AstParameter {
    mutable,
    name,
    span,
    type_,
    variadic
});
record!(AstFunction {
    async_,
    body,
    generator,
    name,
    parameters,
    public,
    return_type,
    span,
    unsafe_
});
