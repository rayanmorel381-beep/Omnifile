use crate::core::omni::lexer::{combined_token_kind, extract_tokens_from_cst};
use crate::core::omni::sitter::model::{
    source::SourceFile,
    token::{TokenKind, TokenStream},
};
use tree_sitter::Node;

pub(super) fn lex(source: &SourceFile, root: Node<'_>) -> TokenStream {
    extract_tokens_from_cst(source, root, &classify)
}

fn classify(kind: &str) -> Option<TokenKind> {
    Some(match kind {
        "kernel"
        | "__kernel"
        | "global"
        | "__global"
        | "local"
        | "__local"
        | "constant"
        | "__constant"
        | "private"
        | "__private"
        | "generic"
        | "__generic"
        | "read_only"
        | "write_only"
        | "read_write"
        | "vector_type"
        | "access_qualifier"
        | "address_space_qualifier" => TokenKind::Keyword,
        "primitive_type"
        | "sized_type_specifier"
        | "typedef"
        | "unsigned"
        | "static"
        | "extern"
        | "sizeof"
        | "switch"
        | "case"
        | "inline" => TokenKind::Keyword,
        "statement_identifier" => TokenKind::Identifier,
        "string_content" | "character" => TokenKind::Literal,
        other => return combined_token_kind(other),
    })
}
