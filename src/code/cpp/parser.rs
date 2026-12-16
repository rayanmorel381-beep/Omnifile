use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

use super::ast::{CppNode, CppParameter};

pub struct CppParser;

impl CppParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, source: &SourceFile, tokens: &TokenStream) -> CppNode {
        let span = tokens
            .first()
            .and_then(|first| {
                tokens
                    .last()
                    .and_then(|last| first.span().merge(last.span()))
            })
            .unwrap_or_else(|| {
                crate::core::omni::sitter::model::source::Span::empty(source.id(), 0)
            });

        let tokens = significant(tokens);
        let declarations = parse_declarations(source, &tokens, 0, tokens.len());

        CppNode::TranslationUnit { span, declarations }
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
) -> Vec<CppNode> {
    let mut nodes = Vec::new();
    let mut index = start;
    while index < end {
        let value = text(source, &tokens[index]);
        if matches!(value, "namespace" | "class" | "struct") {
            let name = tokens
                .get(index + 1)
                .filter(|token| token.is(TokenKind::Identifier))
                .map(|token| text(source, token).to_owned());
            let open = (index + 1..end).find(|position| text(source, &tokens[*position]) == "{");
            let boundary = open
                .and_then(|position| matching(source, tokens, position, end))
                .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
            let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
            let children = open
                .map(|position| {
                    let close = matching(source, tokens, position, end).unwrap_or(position);
                    parse_declarations(source, tokens, position + 1, close)
                })
                .unwrap_or_default();
            nodes.push(match value {
                "namespace" => CppNode::Namespace {
                    span,
                    name,
                    declarations: children,
                },
                "class" => CppNode::Class {
                    span,
                    name,
                    members: children,
                },
                _ => CppNode::Struct {
                    span,
                    name,
                    members: children,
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
            let name_token = &tokens[open - 1];
            let name = text(source, name_token).to_owned();
            if !matches!(name.as_str(), "if" | "for" | "while" | "switch" | "catch") {
                let after = close + 1;
                let body_open = tokens
                    .get(after)
                    .is_some_and(|token| text(source, token) == "{")
                    .then_some(after);
                let boundary = body_open
                    .and_then(|position| matching(source, tokens, position, end))
                    .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
                let params = parse_parameters(source, tokens, open + 1, close);
                let return_type = (index..open - 1)
                    .map(|position| text(source, &tokens[position]))
                    .collect::<Vec<&str>>()
                    .join(" ");
                let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
                let body = body_open.map(|position| {
                    Box::new(CppNode::Block {
                        span: Span::new(
                            source.id(),
                            tokens[position].start(),
                            tokens[boundary].end(),
                        ),
                        statements: parse_statements(source, tokens, position + 1, boundary),
                    })
                });
                nodes.push(CppNode::Function {
                    span,
                    name: Some(name),
                    return_type: (!return_type.is_empty()).then_some(return_type),
                    parameters: params,
                    body,
                });
                index = boundary + 1;
                continue;
            }
        }
        let boundary = find_semicolon(source, tokens, index, end);
        if tokens[index].is(TokenKind::Identifier) && boundary > index {
            nodes.push(CppNode::Variable {
                span: Span::new(source.id(), tokens[index].start(), tokens[boundary].end()),
                name: text(source, &tokens[index]).to_owned(),
                type_name: None,
            });
        }
        index = boundary + 1;
    }
    nodes
}

fn parse_parameters(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<CppParameter> {
    let mut result = Vec::new();
    let mut part = start;
    for index in start..=end {
        if index == end || text(source, &tokens[index]) == "," {
            if part < index {
                let name_token = (part..index)
                    .rev()
                    .find(|position| tokens[*position].is(TokenKind::Identifier));
                let name = name_token.map(|position| text(source, &tokens[position]).to_owned());
                let type_name = name_token.and_then(|position| {
                    let value = (part..position)
                        .map(|item| text(source, &tokens[item]))
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!value.is_empty()).then_some(value)
                });
                let last = index.saturating_sub(1);
                result.push(CppParameter {
                    span: Span::new(source.id(), tokens[part].start(), tokens[last].end()),
                    name,
                    type_name,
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
) -> Vec<CppNode> {
    let mut result = Vec::new();
    let mut part = start;
    for index in start..=end {
        if index == end || text(source, &tokens[index]) == ";" {
            if part < index {
                let span = Span::new(
                    source.id(),
                    tokens[part].start(),
                    tokens[index.saturating_sub(1)].end(),
                );
                let value = (part..index)
                    .map(|item| text(source, &tokens[item]))
                    .collect::<Vec<_>>()
                    .join(" ");
                result.push(CppNode::Statement { span, text: value });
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
    let mut depth = 0usize;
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

impl Default for CppParser {
    fn default() -> Self {
        Self::new()
    }
}
