use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustNode {
    Crate {
        span: Span,
        items: Vec<RustNode>,
    },
    Module {
        span: Span,
        name: Option<String>,
        items: Vec<RustNode>,
    },
    Function {
        span: Span,
        name: Option<String>,
        parameters: Vec<RustParameter>,
        return_type: Option<String>,
        body: Option<Box<RustNode>>,
        async_: bool,
        unsafe_: bool,
    },
    Struct {
        span: Span,
        name: Option<String>,
        fields: Vec<RustNode>,
    },
    Enum {
        span: Span,
        name: Option<String>,
        variants: Vec<RustNode>,
    },
    Trait {
        span: Span,
        name: Option<String>,
        items: Vec<RustNode>,
    },
    Impl {
        span: Span,
        target: Option<String>,
        items: Vec<RustNode>,
    },
    Use {
        span: Span,
        path: String,
    },
    Variable {
        span: Span,
        name: String,
        type_name: Option<String>,
    },
    Expression {
        span: Span,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustParameter {
    pub span: Span,
    pub name: Option<String>,
    pub type_name: Option<String>,
}

impl RustParameter {
    pub const fn new(span: Span, name: Option<String>, type_name: Option<String>) -> Self {
        Self {
            span,
            name,
            type_name,
        }
    }
}
