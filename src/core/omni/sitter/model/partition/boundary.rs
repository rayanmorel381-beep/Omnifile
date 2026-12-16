use crate::core::omni::sitter::model::export::{record, variant};

use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoundaryKind {
    File,
    Module,
    Namespace,
    Class,
    Struct,
    Enum,
    Interface,
    Function,
    Method,
    Block,
    Statement,
    Expression,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Boundary {
    kind: BoundaryKind,
    span: Span,
}

impl Boundary {
    pub const fn new(kind: BoundaryKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub const fn kind(&self) -> BoundaryKind {
        self.kind
    }

    pub const fn span(&self) -> Span {
        self.span
    }

    pub const fn start(&self) -> u32 {
        self.span.start
    }

    pub const fn end(&self) -> u32 {
        self.span.end
    }

    pub const fn len(&self) -> u32 {
        self.span.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.span.is_empty()
    }

    pub fn contains(&self, span: Span) -> bool {
        self.span.contains(span)
    }

    pub fn intersects(&self, span: Span) -> bool {
        self.span.intersects(span)
    }
}

record!(Boundary { kind, span });
variant!(BoundaryKind {
    File,
    Module,
    Namespace,
    Class,
    Struct,
    Enum,
    Interface,
    Function,
    Method,
    Block,
    Statement,
    Expression
});
