use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

use super::ast::JavaNode;

pub struct JavaParser;

impl JavaParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, source: &SourceFile, tokens: &TokenStream) -> JavaNode {
        let span = tokens
            .first()
            .and_then(|first| {
                tokens
                    .last()
                    .and_then(|last| first.span().merge(last.span()))
            })
            .unwrap_or_else(|| Span::empty(source.id(), 0));

        let tokens = significant(tokens);
        let mut package = None;
        let mut imports = Vec::new();
        let mut index = 0;
        while index < tokens.len() {
            let value = text(source, &tokens[index]);
            if value == "package" || value == "import" {
                let boundary = find_semicolon(source, &tokens, index, tokens.len());
                let name = (index + 1..boundary)
                    .map(|position| text(source, &tokens[position]))
                    .collect::<Vec<_>>()
                    .join("");
                let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
                if value == "package" {
                    package = Some(super::ast::JavaPackage { span, name });
                } else {
                    imports.push(super::ast::JavaImport {
                        span,
                        name: name.trim_start_matches("static ").to_owned(),
                        static_import: name.starts_with("static "),
                    });
                }
                index = boundary + 1;
            } else {
                index += 1;
            }
        }
        let declarations = parse_declarations(source, &tokens, 0, tokens.len());

        JavaNode::CompilationUnit {
            span,
            package,
            imports,
            declarations,
        }
    }
}

fn significant(tokens: &TokenStream) -> Vec<Token> {
    tokens
        .iter()
        .filter(|token| {
            !matches!(
                token.kind(),
                TokenKind::Whitespace | TokenKind::Newline | TokenKind::Comment
            )
        })
        .cloned()
        .collect()
}

fn text<'a>(source: &'a SourceFile, token: &Token) -> &'a str {
    source
        .slice(token.start() as usize, token.end() as usize)
        .unwrap_or("")
}

fn parse_declarations(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<JavaNode> {
    let mut result = Vec::new();
    let mut index = start;
    while index < end {
        let value = text(source, &tokens[index]);
        if matches!(value, "class" | "interface" | "enum") {
            let name = tokens
                .get(index + 1)
                .filter(|token| token.is(TokenKind::Identifier))
                .map(|token| text(source, token).to_owned());
            let open = (index + 1..end).find(|position| text(source, &tokens[*position]) == "{");
            let boundary = open
                .and_then(|position| matching(source, tokens, position, end))
                .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
            let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
            let members = open
                .map(|position| {
                    let close = matching(source, tokens, position, end).unwrap_or(position);
                    parse_declarations(source, tokens, position + 1, close)
                })
                .unwrap_or_default();
            result.push(match value {
                "interface" => JavaNode::Interface {
                    span,
                    name,
                    members,
                },
                "enum" => JavaNode::Enum {
                    span,
                    name,
                    members,
                },
                _ => JavaNode::Class {
                    span,
                    name,
                    members,
                },
            });
            index = boundary + 1;
            continue;
        }
        if let Some(open) = (index..end).find(|position| text(source, &tokens[*position]) == "(")
            && open > index
            && tokens[open - 1].is(TokenKind::Identifier)
        {
            let close = matching(source, tokens, open, end).unwrap_or(open);
            let name = text(source, &tokens[open - 1]).to_owned();
            let body_open = tokens
                .get(close + 1)
                .is_some_and(|token| text(source, token) == "{")
                .then_some(close + 1);
            let boundary = body_open
                .and_then(|position| matching(source, tokens, position, end))
                .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
            let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
            let parameters = parse_parameters(source, tokens, open + 1, close);
            let body = body_open.map(|position| {
                Box::new(JavaNode::Block {
                    span: Span::new(
                        source.id(),
                        tokens[position].start(),
                        tokens[boundary].end(),
                    ),
                    statements: parse_statements(source, tokens, position + 1, boundary),
                })
            });
            result.push(JavaNode::Method {
                span,
                name: Some(name),
                return_type: None,
                parameters,
                body,
            });
            index = boundary + 1;
            continue;
        }
        let boundary = find_semicolon(source, tokens, index, end);
        if boundary > index && tokens[index].is(TokenKind::Identifier) {
            let name = text(source, &tokens[boundary.saturating_sub(1)]).to_owned();
            result.push(JavaNode::Field {
                span: Span::new(source.id(), tokens[index].start(), tokens[boundary].end()),
                name,
                type_name: None,
            });
        }
        index = boundary + 1;
    }
    result
}

fn parse_parameters(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<super::ast::JavaParameter> {
    let mut result = Vec::new();
    let mut part = start;
    for index in start..=end {
        if index == end || text(source, &tokens[index]) == "," {
            if part < index {
                let name_position = (part..index)
                    .rev()
                    .find(|position| tokens[*position].is(TokenKind::Identifier));
                let name = name_position.map(|position| text(source, &tokens[position]).to_owned());
                result.push(super::ast::JavaParameter {
                    span: Span::new(
                        source.id(),
                        tokens[part].start(),
                        tokens[index.saturating_sub(1)].end(),
                    ),
                    name,
                    type_name: None,
                });
            }
            part = index + 1;
        }
    }
    result
}

fn parse_statements(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<JavaNode> {
    let mut result = Vec::new();
    let mut part = start;
    for index in start..=end {
        if index == end || text(source, &tokens[index]) == ";" {
            if part < index {
                result.push(JavaNode::Statement {
                    span: Span::new(
                        source.id(),
                        tokens[part].start(),
                        tokens[index.saturating_sub(1)].end(),
                    ),
                    text: (part..index)
                        .map(|position| text(source, &tokens[position]))
                        .collect::<Vec<_>>()
                        .join(" "),
                });
            }
            part = index + 1;
        }
    }
    result
}

fn find_semicolon(source: &SourceFile, tokens: &[Token], start: usize, end: usize) -> usize {
    (start..end)
        .find(|position| text(source, &tokens[*position]) == ";")
        .unwrap_or(end.saturating_sub(1))
}

fn matching(source: &SourceFile, tokens: &[Token], start: usize, end: usize) -> Option<usize> {
    let open = text(source, &tokens[start]);
    let close = match open {
        "(" => ")",
        "{" => "}",
        "[" => "]",
        _ => return None,
    };
    let mut depth: usize = 0;
    for (position, token) in tokens.iter().enumerate().take(end).skip(start) {
        let value = text(source, token);
        if value == open {
            depth += 1;
        }
        if value == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(position);
            }
        }
    }
    None
}

impl Default for JavaParser {
    fn default() -> Self {
        Self::new()
    }
}
