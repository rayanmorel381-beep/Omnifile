use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

pub struct JavaLexer;

impl JavaLexer {
    pub fn new() -> Self {
        Self
    }

    pub fn lex(&self, source: &SourceFile) -> TokenStream {
        let text = source.text();
        let bytes = text.as_bytes();
        let mut stream = TokenStream::new();
        let mut index = 0;

        while index < bytes.len() {
            let byte = bytes[index];

            if byte.is_ascii_whitespace() {
                let start = index;
                index += 1;

                while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                    index += 1;
                }

                let kind = if bytes[start..index].contains(&b'\n') {
                    TokenKind::Newline
                } else {
                    TokenKind::Whitespace
                };

                stream.push(Token::new(
                    kind,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte == b'/' && index + 1 < bytes.len() {
                if bytes[index + 1] == b'/' {
                    let start = index;
                    index += 2;

                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }

                    stream.push(Token::new(
                        TokenKind::Comment,
                        Span::new(source.id(), start as u32, index as u32),
                    ));

                    continue;
                }

                if bytes[index + 1] == b'*' {
                    let start = index;
                    index += 2;

                    while index + 1 < bytes.len()
                        && !(bytes[index] == b'*' && bytes[index + 1] == b'/')
                    {
                        index += 1;
                    }

                    if index + 1 < bytes.len() {
                        index += 2;
                    }

                    stream.push(Token::new(
                        TokenKind::Comment,
                        Span::new(source.id(), start as u32, index as u32),
                    ));

                    continue;
                }
            }

            if byte == b'"' || byte == b'\'' {
                let start = index;
                let quote = byte;
                index += 1;

                while index < bytes.len() {
                    if bytes[index] == b'\\' {
                        index = (index + 2).min(bytes.len());
                        continue;
                    }

                    if bytes[index] == quote {
                        index += 1;
                        break;
                    }

                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Literal,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$' {
                let start = index;
                index += 1;

                while index < bytes.len()
                    && (bytes[index].is_ascii_alphanumeric()
                        || bytes[index] == b'_'
                        || bytes[index] == b'$')
                {
                    index += 1;
                }

                let value = &text[start..index];

                let kind = if is_keyword(value) {
                    TokenKind::Keyword
                } else {
                    TokenKind::Identifier
                };

                stream.push(Token::new(
                    kind,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte.is_ascii_digit() {
                let start = index;
                index += 1;

                while index < bytes.len()
                    && (bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'.' | b'_'))
                {
                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Literal,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            let start = index;

            if index + 1 < bytes.len() {
                let pair = &text[index..index + 2];

                if matches!(
                    pair,
                    "==" | "!="
                        | "<="
                        | ">="
                        | "&&"
                        | "||"
                        | "++"
                        | "--"
                        | "+="
                        | "-="
                        | "*="
                        | "/="
                        | "%="
                        | "<<"
                        | ">>"
                        | "->"
                        | "::"
                ) {
                    index += 2;

                    stream.push(Token::new(
                        TokenKind::Operator,
                        Span::new(source.id(), start as u32, index as u32),
                    ));

                    continue;
                }
            }

            let kind = if is_punctuation(byte) {
                TokenKind::Punctuation
            } else if is_operator(byte) {
                TokenKind::Operator
            } else {
                TokenKind::Unknown
            };

            index += 1;

            stream.push(Token::new(
                kind,
                Span::new(source.id(), start as u32, index as u32),
            ));
        }

        stream
    }
}

impl Default for JavaLexer {
    fn default() -> Self {
        Self::new()
    }
}

fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "abstract"
            | "assert"
            | "boolean"
            | "break"
            | "byte"
            | "case"
            | "catch"
            | "char"
            | "class"
            | "const"
            | "continue"
            | "default"
            | "do"
            | "double"
            | "else"
            | "enum"
            | "extends"
            | "final"
            | "finally"
            | "float"
            | "for"
            | "goto"
            | "if"
            | "implements"
            | "import"
            | "instanceof"
            | "int"
            | "interface"
            | "long"
            | "native"
            | "new"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "record"
            | "return"
            | "short"
            | "static"
            | "strictfp"
            | "super"
            | "switch"
            | "synchronized"
            | "this"
            | "throw"
            | "throws"
            | "transient"
            | "try"
            | "var"
            | "void"
            | "volatile"
            | "while"
            | "true"
            | "false"
            | "null"
            | "sealed"
            | "permits"
            | "non-sealed"
            | "yield"
    )
}

fn is_punctuation(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'{' | b'}' | b'[' | b']' | b';' | b',' | b'.' | b':' | b'?'
    )
}

fn is_operator(byte: u8) -> bool {
    matches!(
        byte,
        b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~'
    )
}
