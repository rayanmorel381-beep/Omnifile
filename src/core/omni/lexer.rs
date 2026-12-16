use super::sitter::model::{
    source::{SourceFile, Span},
    token::{Token, TokenKind, TokenStream},
};
use tree_sitter::Node;

pub(crate) fn extract_tokens_from_cst(
    source: &SourceFile,
    root: Node,
    token_type_map: &dyn Fn(&str) -> Option<TokenKind>,
) -> TokenStream {
    let mut tokens = Vec::new();
    collect_tokens(source, root, token_type_map, &mut tokens);
    TokenStream::from(include_trivia(source, tokens))
}

fn include_trivia(source: &SourceFile, tokens: Vec<Token>) -> Vec<Token> {
    let mut complete = Vec::with_capacity(tokens.len());
    let mut offset = 0;
    for token in tokens {
        let start = token.start() as usize;
        if offset < start {
            append_gap_tokens(source, offset, start, &mut complete);
        }
        offset = token.end() as usize;
        complete.push(token);
    }
    if offset < source.len() {
        append_gap_tokens(source, offset, source.len(), &mut complete);
    }
    complete
}

fn append_gap_tokens(source: &SourceFile, start: usize, end: usize, tokens: &mut Vec<Token>) {
    let mut offset = start;
    while offset < end {
        let character = source.text()[offset..end]
            .chars()
            .next()
            .expect("gap starts at a character boundary");
        let whitespace = character.is_whitespace();
        let token_start = offset;
        let mut contains_newline = false;
        while offset < end {
            let character = source.text()[offset..end]
                .chars()
                .next()
                .expect("gap ends at a character boundary");
            if character.is_whitespace() != whitespace {
                break;
            }
            contains_newline |= matches!(character, '\n' | '\r');
            offset += character.len_utf8();
        }
        let kind = if !whitespace {
            TokenKind::Unknown
        } else if contains_newline {
            TokenKind::Newline
        } else {
            TokenKind::Whitespace
        };
        tokens.push(Token::new(
            kind,
            Span::new(source.id(), token_start as u32, offset as u32),
        ));
    }
}

fn collect_tokens(
    source: &SourceFile,
    node: Node,
    token_type_map: &dyn Fn(&str) -> Option<TokenKind>,
    tokens: &mut Vec<Token>,
) {
    if node.child_count() == 0 {
        let kind_str = node.kind();
        if let Some(kind) = token_type_map(kind_str) {
            let span = Span::new(
                source.id(),
                node.start_byte() as u32,
                node.end_byte() as u32,
            );
            tokens.push(Token::new(kind, span));
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_tokens(source, child, token_type_map, tokens);
    }
}

fn tree_sitter_node_kind_to_token_kind(ts_kind: &str) -> Option<TokenKind> {
    match ts_kind {
        "identifier"
        | "type_identifier"
        | "field_identifier"
        | "property_identifier"
        | "shorthand_property_identifier"
        | "shorthand_property_identifier_pattern"
        | "namespace_identifier"
        | "label_name"
        | "name" => Some(TokenKind::Identifier),
        "number_literal" | "integer_literal" | "float_literal" | "string_literal" | "string"
        | "string_fragment" | "template_string" | "char_literal" | "escape_sequence"
        | "raw_string_literal" | "system_lib_string" => Some(TokenKind::Literal),
        "comment" | "line_comment" | "block_comment" => Some(TokenKind::Comment),
        "(" | ")" | "{" | "}" | "[" | "]" | ";" | "," | "." | ":" | "@" | "#" | "$" => {
            Some(TokenKind::Punctuation)
        }
        "::" | "->" | "=>" | "+" | "-" | "*" | "/" | "%" | "=" | "==" | "!=" | "<" | ">" | "<="
        | ">=" | "&&" | "||" | "!" | "&" | "|" | "^" | "~" | "<<" | ">>" | "++" | "--" | "+="
        | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" | "?" | "..." | ".."
        | "..=" | "??" | "?." | "**" | "**=" | "//" | "//=" => Some(TokenKind::Operator),
        "fn" | "function" | "def" | "let" | "const" | "var" | "mut" | "if" | "else" | "while"
        | "for" | "loop" | "break" | "continue" | "return" | "struct" | "enum" | "class"
        | "interface" | "impl" | "implement" | "trait" | "type" | "use" | "import" | "mod"
        | "module" | "pub" | "public" | "private" | "priv" | "protected" | "static" | "async"
        | "await" | "match" | "case" | "default" | "switch" | "try" | "catch" | "finally"
        | "throw" | "new" | "delete" | "this" | "self" | "super" | "true" | "false" | "null"
        | "nil" | "None" => Some(TokenKind::Keyword),
        _ => None,
    }
}

pub(crate) fn combined_token_kind(ts_kind: &str) -> Option<TokenKind> {
    Some(tree_sitter_node_kind_to_token_kind(ts_kind).unwrap_or(TokenKind::Unknown))
}

pub(crate) fn node_text<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a str {
    let start = node.start_byte();
    let end = node.end_byte();
    source.slice(start, end).unwrap_or("")
}
