use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::Span;

use super::TokenKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    kind: TokenKind,
    span: Span,
}

impl Token {
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub const fn kind(&self) -> TokenKind {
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

    pub fn is(&self, kind: TokenKind) -> bool {
        self.kind == kind
    }
}

record!(Token { kind, span });
