use crate::{
    core::omni::sitter::model::source::SourceFile,
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

pub struct RustLexer;

impl RustLexer {
    pub fn new() -> Self {
        Self
    }

    pub fn lex(&self, source: &SourceFile) -> TokenStream {
        let text = source.text();
        let mut stream = TokenStream::new();
        let mut index = 0;

        while index < text.len() {
            let byte = text.as_bytes()[index];

            if byte.is_ascii_whitespace() {
                let start = index;

                while index < text.len() && text.as_bytes()[index].is_ascii_whitespace() {
                    index += 1;
                }

                let kind = if text.as_bytes()[start] == b'\n' {
                    TokenKind::Newline
                } else {
                    TokenKind::Whitespace
                };

                stream.push(Token::new(kind, source_span(source, start, index)));

                continue;
            }

            if text[index..].starts_with("//") {
                let start = index;
                index += 2;

                while index < text.len() && text.as_bytes()[index] != b'\n' {
                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Comment,
                    source_span(source, start, index),
                ));

                continue;
            }

            if text[index..].starts_with("/*") {
                let start = index;
                index += 2;

                while index + 1 < text.len() && !text[index..].starts_with("*/") {
                    index += 1;
                }

                if index + 1 < text.len() {
                    index += 2;
                }

                stream.push(Token::new(
                    TokenKind::Comment,
                    source_span(source, start, index),
                ));

                continue;
            }

            if byte == b'"' {
                let start = index;
                index += 1;

                while index < text.len() {
                    if text.as_bytes()[index] == b'\\' {
                        index = (index + 2).min(text.len());
                    } else if text.as_bytes()[index] == b'"' {
                        index += 1;
                        break;
                    } else {
                        index += 1;
                    }
                }

                stream.push(Token::new(
                    TokenKind::Literal,
                    source_span(source, start, index),
                ));

                continue;
            }

            if byte == b'\'' {
                let start = index;
                index += 1;

                while index < text.len() {
                    if text.as_bytes()[index] == b'\\' {
                        index = (index + 2).min(text.len());
                    } else if text.as_bytes()[index] == b'\'' {
                        index += 1;
                        break;
                    } else {
                        index += 1;
                    }
                }

                stream.push(Token::new(
                    TokenKind::Literal,
                    source_span(source, start, index),
                ));

                continue;
            }

            if byte.is_ascii_digit() {
                let start = index;
                index += 1;

                while index < text.len() {
                    let current = text.as_bytes()[index];

                    if current.is_ascii_alphanumeric() || current == b'_' || current == b'.' {
                        index += 1;
                    } else {
                        break;
                    }
                }

                stream.push(Token::new(
                    TokenKind::Literal,
                    source_span(source, start, index),
                ));

                continue;
            }

            if byte.is_ascii_alphabetic() || byte == b'_' {
                let start = index;
                index += 1;

                while index < text.len() {
                    let current = text.as_bytes()[index];

                    if current.is_ascii_alphanumeric() || current == b'_' {
                        index += 1;
                    } else {
                        break;
                    }
                }

                let value = &text[start..index];
                let kind = if is_keyword(value) {
                    TokenKind::Keyword
                } else {
                    TokenKind::Identifier
                };

                stream.push(Token::new(kind, source_span(source, start, index)));

                continue;
            }

            let start = index;

            let three = if index + 3 <= text.len() {
                &text[index..index + 3]
            } else {
                ""
            };

            let two = if index + 2 <= text.len() {
                &text[index..index + 2]
            } else {
                ""
            };

            if matches!(three, ">>=" | "<<=" | "..=" | "&&=" | "||=" | "===" | "!==") {
                index += 3;
                stream.push(Token::new(
                    TokenKind::Operator,
                    source_span(source, start, index),
                ));
                continue;
            }

            if matches!(
                two,
                "::" | "->"
                    | "=>"
                    | "=="
                    | "!="
                    | "<="
                    | ">="
                    | "&&"
                    | "||"
                    | "+="
                    | "-="
                    | "*="
                    | "/="
                    | "%="
                    | "&="
                    | "|="
                    | "^="
                    | "<<"
                    | ">>"
                    | ".."
            ) {
                index += 2;
                stream.push(Token::new(
                    TokenKind::Operator,
                    source_span(source, start, index),
                ));
                continue;
            }

            index += 1;

            let kind = if matches!(
                byte,
                b'{' | b'}' | b'(' | b')' | b'[' | b']' | b';' | b',' | b'.' | b':' | b'?'
            ) {
                TokenKind::Punctuation
            } else if matches!(
                byte,
                b'+' | b'-'
                    | b'*'
                    | b'/'
                    | b'%'
                    | b'='
                    | b'<'
                    | b'>'
                    | b'!'
                    | b'&'
                    | b'|'
                    | b'^'
                    | b'~'
            ) {
                TokenKind::Operator
            } else {
                TokenKind::Unknown
            };

            stream.push(Token::new(kind, source_span(source, start, index)));
        }

        stream
    }
}

impl Default for RustLexer {
    fn default() -> Self {
        Self::new()
    }
}

fn source_span(
    source: &SourceFile,
    start: usize,
    end: usize,
) -> crate::core::omni::sitter::model::source::Span {
    crate::core::omni::sitter::model::source::Span::new(source.id(), start as u32, end as u32)
}

fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "yield"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "try"
    )
}
