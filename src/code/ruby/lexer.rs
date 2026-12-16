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
        "constant" | "instance_variable" | "class_variable" | "global_variable" => {
            TokenKind::Identifier
        }
        "integer" | "float" | "string_content" | "heredoc_content" | "simple_symbol" | "regex" => {
            TokenKind::Literal
        }
        "module" | "def" | "end" | "begin" | "rescue" | "ensure" | "yield" | "unless" | "until"
        | "alias" | "undef" | "super" => TokenKind::Keyword,
        other => return combined_token_kind(other),
    })
}
