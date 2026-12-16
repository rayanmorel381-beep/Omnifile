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
        "private_property_identifier" | "jsx_namespace_name" => TokenKind::Identifier,
        "string_fragment" | "regex_pattern" | "jsx_text" | "number" => TokenKind::Literal,
        "any" | "never" | "unknown" | "keyof" | "infer" | "readonly" | "satisfies" | "declare"
        | "namespace" | "interface" | "abstract" | "extends" | "implements" | "as" | "asserts" => {
            TokenKind::Keyword
        }
        other => return combined_token_kind(other),
    })
}
