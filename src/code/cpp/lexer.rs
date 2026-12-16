use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

pub struct CppLexer;

impl CppLexer {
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

                let kind = if text.as_bytes()[start..index].contains(&b'\n') {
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

            if byte == b'"' || byte == b'\'' {
                let quote = byte;
                let start = index;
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

            let start = index;

            if index + 1 < bytes.len() {
                let pair = &text[index..index + 2];

                if matches!(
                    pair,
                    "::" | "->"
                        | "=="
                        | "!="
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

impl Default for CppLexer {
    fn default() -> Self {
        Self::new()
    }
}

fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "alignas"
            | "alignof"
            | "and"
            | "and_eq"
            | "asm"
            | "auto"
            | "bitand"
            | "bitor"
            | "bool"
            | "break"
            | "case"
            | "catch"
            | "char"
            | "char8_t"
            | "char16_t"
            | "char32_t"
            | "class"
            | "compl"
            | "concept"
            | "const"
            | "consteval"
            | "constexpr"
            | "constinit"
            | "const_cast"
            | "continue"
            | "co_await"
            | "co_return"
            | "co_yield"
            | "decltype"
            | "default"
            | "delete"
            | "do"
            | "double"
            | "dynamic_cast"
            | "else"
            | "enum"
            | "explicit"
            | "export"
            | "extern"
            | "false"
            | "float"
            | "for"
            | "friend"
            | "goto"
            | "if"
            | "inline"
            | "int"
            | "long"
            | "mutable"
            | "namespace"
            | "new"
            | "noexcept"
            | "not"
            | "not_eq"
            | "nullptr"
            | "operator"
            | "or"
            | "or_eq"
            | "private"
            | "protected"
            | "public"
            | "register"
            | "reinterpret_cast"
            | "requires"
            | "return"
            | "short"
            | "signed"
            | "sizeof"
            | "static"
            | "static_assert"
            | "static_cast"
            | "struct"
            | "switch"
            | "template"
            | "this"
            | "thread_local"
            | "throw"
            | "true"
            | "try"
            | "typedef"
            | "typeid"
            | "typename"
            | "union"
            | "unsigned"
            | "using"
            | "virtual"
            | "void"
            | "volatile"
            | "wchar_t"
            | "while"
            | "xor"
            | "xor_eq"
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
