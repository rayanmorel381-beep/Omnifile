use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

pub struct PythonLexer;

impl PythonLexer {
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

            if byte == b'\n' {
                let start = index;
                index += 1;

                stream.push(Token::new(
                    TokenKind::Newline,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte == b'\r' {
                let start = index;
                index += 1;

                if index < bytes.len() && bytes[index] == b'\n' {
                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Newline,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte == b' ' || byte == b'\t' || byte == b'\x0c' {
                let start = index;
                index += 1;

                while index < bytes.len() && matches!(bytes[index], b' ' | b'\t' | b'\x0c') {
                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Whitespace,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte == b'#' {
                let start = index;
                index += 1;

                while index < bytes.len() && bytes[index] != b'\n' && bytes[index] != b'\r' {
                    index += 1;
                }

                stream.push(Token::new(
                    TokenKind::Comment,
                    Span::new(source.id(), start as u32, index as u32),
                ));

                continue;
            }

            if byte == b'\'' || byte == b'"' {
                let start = index;
                let quote = byte;

                if index + 2 < bytes.len() && bytes[index + 1] == quote && bytes[index + 2] == quote
                {
                    index += 3;

                    while index + 2 < bytes.len()
                        && !(bytes[index] == quote
                            && bytes[index + 1] == quote
                            && bytes[index + 2] == quote)
                    {
                        index += 1;
                    }

                    if index + 2 < bytes.len() {
                        index += 3;
                    }

                    stream.push(Token::new(
                        TokenKind::Literal,
                        Span::new(source.id(), start as u32, index as u32),
                    ));

                    continue;
                }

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

            if byte.is_ascii_alphabetic() || byte == b'_' {
                let start = index;
                index += 1;

                while index < bytes.len()
                    && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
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

            if index + 2 < bytes.len() {
                let triple = &text[index..index + 3];

                if matches!(triple, "**=" | "//=" | ">>=" | "<<=") {
                    index += 3;

                    stream.push(Token::new(
                        TokenKind::Operator,
                        Span::new(source.id(), start as u32, index as u32),
                    ));

                    continue;
                }
            }

            if index + 1 < bytes.len() {
                let pair = &text[index..index + 2];

                if matches!(
                    pair,
                    "==" | "!="
                        | "<="
                        | ">="
                        | "->"
                        | "+="
                        | "-="
                        | "*="
                        | "/="
                        | "%="
                        | "//"
                        | "**"
                        | "<<"
                        | ">>"
                        | "&="
                        | "|="
                        | "^="
                        | ":="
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

impl Default for PythonLexer {
    fn default() -> Self {
        Self::new()
    }
}

fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "and"
            | "as"
            | "assert"
            | "async"
            | "await"
            | "break"
            | "case"
            | "class"
            | "continue"
            | "def"
            | "del"
            | "elif"
            | "else"
            | "except"
            | "False"
            | "finally"
            | "for"
            | "from"
            | "global"
            | "if"
            | "import"
            | "in"
            | "is"
            | "lambda"
            | "match"
            | "None"
            | "nonlocal"
            | "not"
            | "or"
            | "pass"
            | "raise"
            | "return"
            | "True"
            | "try"
            | "type"
            | "while"
            | "with"
            | "yield"
    )
}

fn is_punctuation(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'{' | b'}' | b'[' | b']' | b':' | b',' | b'.' | b';' | b'@'
    )
}

fn is_operator(byte: u8) -> bool {
    matches!(
        byte,
        b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'!' | b'<' | b'>' | b'&' | b'|' | b'^' | b'~'
    )
}
