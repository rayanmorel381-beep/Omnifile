use crate::core::omni::sitter::model::export::{record, variant};

use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    Read,
    Write,
    ReadWrite,
    Call,
    Type,
    Import,
    Inheritance,
    Implementation,
    Override,
    Macro,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    id: u64,
    span: Span,
    name: String,
    target: Option<u64>,
    kind: ReferenceKind,
    parent: Option<u64>,
    scope_span: Option<Span>,
}

impl Reference {
    pub fn new(id: u64, span: Span, name: impl Into<String>, kind: ReferenceKind) -> Self {
        Self {
            id,
            span,
            name: name.into(),
            target: None,
            kind,
            parent: None,
            scope_span: None,
        }
    }

    pub fn kind(&self) -> ReferenceKind {
        self.kind
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn span(&self) -> Span {
        self.span
    }

    pub fn set_scope_span(&mut self, span: Span) {
        self.scope_span = Some(span);
    }
}

record!(Reference {
    id,
    kind,
    name,
    parent,
    scope_span,
    span,
    target
});
variant!(ReferenceKind {
    Read,
    Write,
    ReadWrite,
    Call,
    Type,
    Import,
    Inheritance,
    Implementation,
    Override,
    Macro,
    Unknown
});
