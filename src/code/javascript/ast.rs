use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JavaScriptNode {
    Program {
        span: Span,
        statements: Vec<JavaScriptNode>,
    },
    Import {
        span: Span,
        source: String,
        specifiers: Vec<JavaScriptImportSpecifier>,
    },
    Export {
        span: Span,
        declaration: Option<Box<JavaScriptNode>>,
    },
    Function {
        span: Span,
        name: Option<String>,
        parameters: Vec<JavaScriptParameter>,
        body: Option<Box<JavaScriptNode>>,
        async_: bool,
        generator: bool,
    },
    ArrowFunction {
        span: Span,
        parameters: Vec<JavaScriptParameter>,
        body: Option<Box<JavaScriptNode>>,
        async_: bool,
    },
    Class {
        span: Span,
        name: Option<String>,
        members: Vec<JavaScriptNode>,
    },
    Method {
        span: Span,
        name: Option<String>,
        parameters: Vec<JavaScriptParameter>,
        body: Option<Box<JavaScriptNode>>,
        async_: bool,
        static_: bool,
    },
    Variable {
        span: Span,
        name: String,
        kind: JavaScriptVariableKind,
        initializer: Option<Box<JavaScriptNode>>,
    },
    Parameter {
        span: Span,
        name: String,
    },
    Block {
        span: Span,
        statements: Vec<JavaScriptNode>,
    },
    Call {
        span: Span,
        callee: Option<Box<JavaScriptNode>>,
        arguments: Vec<JavaScriptNode>,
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
        children: Vec<JavaScriptNode>,
    },
}

impl JavaScriptNode {
    pub const fn span(&self) -> Span {
        match self {
            Self::Program { span, .. }
            | Self::Import { span, .. }
            | Self::Export { span, .. }
            | Self::Function { span, .. }
            | Self::ArrowFunction { span, .. }
            | Self::Class { span, .. }
            | Self::Method { span, .. }
            | Self::Variable { span, .. }
            | Self::Parameter { span, .. }
            | Self::Block { span, .. }
            | Self::Call { span, .. }
            | Self::Expression { span, .. }
            | Self::Statement { span, .. } => *span,
            Self::Syntax { span, .. } => *span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JavaScriptVariableKind {
    Var,
    Let,
    Const,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaScriptParameter {
    pub span: Span,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaScriptImportSpecifier {
    pub span: Span,
    pub imported: Option<String>,
    pub local: Option<String>,
}
