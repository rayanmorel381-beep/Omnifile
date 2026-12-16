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
        "simple_identifier" | "type_identifier" => TokenKind::Identifier,
        "bin_literal"
        | "oct_literal"
        | "hex_literal"
        | "real_literal"
        | "line_str_text"
        | "multi_line_str_text" => TokenKind::Literal,
        "multiline_comment" => TokenKind::Comment,
        "actor" | "struct" | "protocol" | "extension" | "func" | "associatedtype" | "guard"
        | "defer" | "throws" | "try" | "inout" | "where" | "some" | "any" => TokenKind::Keyword,
        other => return combined_token_kind(other),
    })
}
