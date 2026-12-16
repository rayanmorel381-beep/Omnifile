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
        "bracketed_identifier"
        | "quoted_identifier"
        | "variable"
        | "temp_name"
        | "sqlcmd_variable" => TokenKind::Identifier,
        "number" | "string" => TokenKind::Literal,
        "GO" | "TOP" | "OUTPUT" | "EXEC" | "EXECUTE" | "TRY" | "CATCH" | "DECLARE" | "BEGIN"
        | "TRANSACTION" => TokenKind::Keyword,
        other => return combined_token_kind(other),
    })
}
