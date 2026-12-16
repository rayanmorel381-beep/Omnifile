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
        "__global__" | "__device__" | "__host__" | "__shared__" | "__constant__"
        | "__managed__" | "__launch_bounds__" | "__restrict__" => TokenKind::Keyword,
        "<<<" | ">>>" => TokenKind::Operator,
        "raw_string_content" => TokenKind::Literal,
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
