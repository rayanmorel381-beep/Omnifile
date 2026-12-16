use crate::core::omni::sitter::model::export::variant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    Identifier,
    Keyword,
    Literal,
    Operator,
    Punctuation,
    Comment,
    Whitespace,
    Newline,
    Unknown,
    Eof,
}

variant!(TokenKind {
    Identifier,
    Keyword,
    Literal,
    Operator,
    Punctuation,
    Comment,
    Whitespace,
    Newline,
    Unknown,
    Eof
});
