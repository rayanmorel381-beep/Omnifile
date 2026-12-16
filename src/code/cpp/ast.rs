use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CppNode {
    TranslationUnit {
        span: Span,
        declarations: Vec<CppNode>,
    },
    Namespace {
        span: Span,
        name: Option<String>,
        declarations: Vec<CppNode>,
    },
    Class {
        span: Span,
        name: Option<String>,
        members: Vec<CppNode>,
    },
    Struct {
        span: Span,
        name: Option<String>,
        members: Vec<CppNode>,
    },
    Function {
        span: Span,
        name: Option<String>,
        return_type: Option<String>,
        parameters: Vec<CppParameter>,
        body: Option<Box<CppNode>>,
    },
    Variable {
        span: Span,
        name: String,
        type_name: Option<String>,
    },
    Parameter {
        span: Span,
        name: String,
        type_name: Option<String>,
    },
    Block {
        span: Span,
        statements: Vec<CppNode>,
    },
    Expression {
        span: Span,
        text: String,
    },
    Statement {
        span: Span,
        text: String,
    },
    Syntax {
        span: Span,
        kind: String,
        text: String,
        children: Vec<CppNode>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CppParameter {
    pub span: Span,
    pub name: Option<String>,
    pub type_name: Option<String>,
}
