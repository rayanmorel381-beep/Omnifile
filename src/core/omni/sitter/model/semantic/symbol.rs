use crate::core::omni::sitter::model::export::{record, variant};

use super::super::source::Span;
use crate::core::omni::symbols::SymbolKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolVisibility {
    Private,
    Public,
    Protected,
    Internal,
    External,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticSymbol {
    id: u64,
    name: String,
    kind: SymbolKind,
    span: Span,
    declaration_span: Span,
    parent: Option<u64>,
    visibility: SymbolVisibility,
    mutable: bool,
    definition: bool,
    scope_span: Option<Span>,
}

impl SemanticSymbol {
    pub fn new(id: u64, name: impl Into<String>, kind: SymbolKind, span: Span) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            span,
            declaration_span: span,
            parent: None,
            visibility: SymbolVisibility::Private,
            mutable: false,
            definition: true,
            scope_span: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn kind(&self) -> SymbolKind {
        self.kind
    }

    pub const fn span(&self) -> Span {
        self.span
    }

    pub fn visibility(&self) -> SymbolVisibility {
        self.visibility
    }

    pub fn set_scope_span(&mut self, span: Span) {
        self.scope_span = Some(span);
    }
}

record!(SemanticSymbol {
    declaration_span,
    definition,
    id,
    kind,
    mutable,
    name,
    parent,
    scope_span,
    span,
    visibility
});
variant!(SymbolVisibility {
    Private,
    Public,
    Protected,
    Internal,
    External
});
