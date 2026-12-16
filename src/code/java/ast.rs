use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JavaNode {
    CompilationUnit {
        span: Span,
        package: Option<JavaPackage>,
        imports: Vec<JavaImport>,
        declarations: Vec<JavaNode>,
    },
    Package {
        span: Span,
        name: String,
    },
    Import {
        span: Span,
        name: String,
        static_import: bool,
    },
    Class {
        span: Span,
        name: Option<String>,
        members: Vec<JavaNode>,
    },
    Interface {
        span: Span,
        name: Option<String>,
        members: Vec<JavaNode>,
    },
    Enum {
        span: Span,
        name: Option<String>,
        members: Vec<JavaNode>,
    },
    Method {
        span: Span,
        name: Option<String>,
        return_type: Option<String>,
        parameters: Vec<JavaParameter>,
        body: Option<Box<JavaNode>>,
    },
    Constructor {
        span: Span,
        name: Option<String>,
        parameters: Vec<JavaParameter>,
        body: Option<Box<JavaNode>>,
    },
    Field {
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
        statements: Vec<JavaNode>,
    },
    Statement {
        span: Span,
        text: String,
    },
    Expression {
        span: Span,
        text: String,
    },
    Syntax {
        span: Span,
        kind: String,
        text: String,
        children: Vec<JavaNode>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaPackage {
    pub span: Span,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaImport {
    pub span: Span,
    pub name: String,
    pub static_import: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaParameter {
    pub span: Span,
    pub name: Option<String>,
    pub type_name: Option<String>,
}
