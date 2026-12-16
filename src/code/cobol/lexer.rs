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
        "WORD" | "entry_name" => TokenKind::Identifier,
        "number" | "integer" | "string" | "h_string" | "n_string" | "x_string" => {
            TokenKind::Literal
        }
        "comment" | "comment_entry" => TokenKind::Comment,
        "PROGRAM_ID" | "PROGRAM-ID" | "IDENTIFICATION" | "PROCEDURE" | "DIVISION" | "SECTION"
        | "WORKING_STORAGE" | "DISPLAY" | "STOP" | "RUN" | "MOVE" | "PERFORM" | "PIC" | "PIC_X"
        | "OCCURS" | "COPY" | "GOBACK" => TokenKind::Keyword,
        word if word.len() > 1 && word.bytes().all(|c| c.is_ascii_uppercase() || c == b'_') => {
            TokenKind::Keyword
        }
        other => return combined_token_kind(other),
    })
}
