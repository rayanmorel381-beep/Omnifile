use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonNode {
    Module {
        span: Span,
        statements: Vec<PythonNode>,
    },
    Import {
        span: Span,
        names: Vec<PythonImport>,
    },
    FromImport {
        span: Span,
        module: String,
        names: Vec<PythonImport>,
    },
    Class {
        span: Span,
        name: Option<String>,
        bases: Vec<String>,
        body: Vec<PythonNode>,
    },
    Function {
        span: Span,
        name: Option<String>,
        parameters: Vec<PythonParameter>,
        body: Vec<PythonNode>,
        async_: bool,
    },
    Lambda {
        span: Span,
        parameters: Vec<PythonParameter>,
        body: Option<Box<PythonNode>>,
    },
    Variable {
        span: Span,
        name: String,
    },
    Parameter {
        span: Span,
        name: String,
    },
    Block {
        span: Span,
        statements: Vec<PythonNode>,
    },
    Call {
        span: Span,
        function: Option<Box<PythonNode>>,
        arguments: Vec<PythonNode>,
    },
    Expression {
        span: Span,
        text: String,
    },
    Statement {
        span: Span,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonImport {
    pub span: Span,
    pub name: String,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonParameter {
    pub span: Span,
    pub name: Option<String>,
    pub type_annotation: Option<String>,
}
