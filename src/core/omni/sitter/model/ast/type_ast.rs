use crate::core::omni::sitter::model::export::{record, variant};

use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Primitive,
    Named,
    Generic,
    Function,
    Array,
    Tuple,
    Optional,
    Reference,
    Pointer,
    Union,
    Intersection,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    span: Span,
    kind: TypeKind,
    name: Option<String>,
    arguments: Vec<Type>,
    mutable: bool,
}

impl Type {
    pub fn new(span: Span, kind: TypeKind, name: Option<String>) -> Self {
        Self {
            span,
            kind,
            name,
            arguments: Vec::new(),
            mutable: false,
        }
    }
}

record!(Type {
    arguments,
    kind,
    mutable,
    name,
    span
});
variant!(TypeKind {
    Primitive,
    Named,
    Generic,
    Function,
    Array,
    Tuple,
    Optional,
    Reference,
    Pointer,
    Union,
    Intersection,
    Unknown
});
