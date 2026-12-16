use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

use super::ast::{JavaScriptNode, JavaScriptVariableKind};

pub struct JavaScriptParser;

impl JavaScriptParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, source: &SourceFile, tokens: &TokenStream) -> JavaScriptNode {
        let span = tokens
            .first()
            .and_then(|first| {
                tokens
                    .last()
                    .and_then(|last| first.span().merge(last.span()))
            })
            .unwrap_or_else(|| Span::empty(source.id(), 0));

        let tokens = significant(tokens);
        let statements = parse_statements(source, &tokens, 0, tokens.len());

        JavaScriptNode::Program { span, statements }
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

fn parse_statements(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<JavaScriptNode> {
    let mut result = Vec::new();
    let mut index = start;
    while index < end {
        let value = text(source, &tokens[index]);
        if value == "import" {
            let boundary = find_semicolon(source, tokens, index, end);
            let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
            result.push(JavaScriptNode::Import {
                span,
                source: (index..=boundary)
                    .map(|position| text(source, &tokens[position]))
                    .collect::<Vec<_>>()
                    .join(" "),
                specifiers: Vec::new(),
            });
            index = boundary + 1;
            continue;
        }
        if value == "export" {
            let child = parse_statements(source, tokens, index + 1, end)
                .into_iter()
                .next()
                .map(Box::new);
            let boundary = child
                .as_ref()
                .map(|node| node.span().end)
                .unwrap_or(tokens[index].end());
            result.push(JavaScriptNode::Export {
                span: Span::new(source.id(), tokens[index].start(), boundary),
                declaration: child,
            });
            break;
        }
        if value == "function"
            || (value == "async"
                && tokens
                    .get(index + 1)
                    .is_some_and(|token| text(source, token) == "function"))
        {
            let async_ = value == "async";
            let keyword_index = if async_ { index + 1 } else { index };
            let name = tokens
                .get(keyword_index + 1)
                .filter(|token| token.is(TokenKind::Identifier))
                .map(|token| text(source, token).to_owned());
            if let Some(open) =
                (keyword_index + 1..end).find(|position| text(source, &tokens[*position]) == "(")
            {
                let close = matching(source, tokens, open, end).unwrap_or(open);
                let body_open = tokens
                    .get(close + 1)
                    .filter(|token| text(source, token) == "{")
                    .map(|_| close + 1);
                let boundary = body_open
                    .and_then(|position| matching(source, tokens, position, end))
                    .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
                let parameters = parse_parameters(source, tokens, open + 1, close);
                let body = body_open.map(|position| {
                    Box::new(JavaScriptNode::Block {
                        span: Span::new(
                            source.id(),
                            tokens[position].start(),
                            tokens[boundary].end(),
                        ),
                        statements: parse_statements(source, tokens, position + 1, boundary),
                    })
                });
                result.push(JavaScriptNode::Function {
                    span: Span::new(source.id(), tokens[index].start(), tokens[boundary].end()),
                    name,
                    parameters,
                    body,
                    async_,
                    generator: false,
                });
                index = boundary + 1;
                continue;
            }
        }
        if value == "class" {
            let name = tokens
                .get(index + 1)
                .filter(|token| token.is(TokenKind::Identifier))
                .map(|token| text(source, token).to_owned());
            let open = (index + 1..end).find(|position| text(source, &tokens[*position]) == "{");
            let boundary = open
                .and_then(|position| matching(source, tokens, position, end))
                .unwrap_or_else(|| find_semicolon(source, tokens, index, end));
            let members = open
                .map(|position| {
                    let close = matching(source, tokens, position, end).unwrap_or(position);
                    parse_statements(source, tokens, position + 1, close)
                })
                .unwrap_or_default();
            result.push(JavaScriptNode::Class {
                span: Span::new(source.id(), tokens[index].start(), tokens[boundary].end()),
                name,
                members,
            });
            index = boundary + 1;
            continue;
        }
        if matches!(value, "const" | "let" | "var") {
            let name = tokens
                .get(index + 1)
                .filter(|token| token.is(TokenKind::Identifier))
                .map(|token| text(source, token).to_owned())
                .unwrap_or_default();
            let boundary = find_semicolon(source, tokens, index, end);
            let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
            let arrow =
                (index + 2..boundary).find(|position| text(source, &tokens[*position]) == "=>");
            let initializer = arrow.map(|arrow_position| {
                let parameters = parse_parameters(source, tokens, index + 2, arrow_position);
                let body_start = arrow_position + 1;
                let body_span = Span::new(
                    source.id(),
                    tokens[arrow_position].end(),
                    tokens[boundary].end(),
                );
                let body = if body_start <= boundary && text(source, &tokens[body_start]) == "{" {
                    let body_end = boundary
                        .saturating_sub(usize::from(text(source, &tokens[boundary]) == "}"));
                    JavaScriptNode::Block {
                        span: body_span,
                        statements: parse_statements(source, tokens, body_start + 1, body_end),
                    }
                } else {
                    let expression = (body_start..=boundary)
                        .map(|position| text(source, &tokens[position]))
                        .collect::<Vec<_>>()
                        .join(" ");
                    JavaScriptNode::Expression {
                        span: body_span,
                        text: expression,
                    }
                };
                Box::new(JavaScriptNode::ArrowFunction {
                    span,
                    parameters,
                    body: Some(Box::new(body)),
                    async_: false,
                })
            });
            result.push(JavaScriptNode::Variable {
                span,
                name,
                kind: variable_kind(value),
                initializer,
            });
            index = boundary + 1;
            continue;
        }
        let boundary = find_semicolon(source, tokens, index, end);
        let span = Span::new(source.id(), tokens[index].start(), tokens[boundary].end());
        let value = (index..=boundary)
            .map(|position| text(source, &tokens[position]))
            .collect::<Vec<_>>()
            .join(" ");
        result.push(JavaScriptNode::Statement { span, text: value });
        index = boundary + 1;
    }
    result
}

fn variable_kind(value: &str) -> JavaScriptVariableKind {
    match value {
        "const" => JavaScriptVariableKind::Const,
        "let" => JavaScriptVariableKind::Let,
        _ => JavaScriptVariableKind::Var,
    }
}

fn parse_parameters(
    source: &SourceFile,
    tokens: &[Token],
    start: usize,
    end: usize,
) -> Vec<super::ast::JavaScriptParameter> {
    let mut result = Vec::new();
    let mut part = start;
    for index in start..=end {
        if index == end || text(source, &tokens[index]) == "," {
            if part < index {
                let first = tokens[part].start();
                let last = tokens[index.saturating_sub(1)].end();
                let name = (part..index)
                    .find(|position| tokens[*position].is(TokenKind::Identifier))
                    .map(|position| text(source, &tokens[position]).to_owned());
                result.push(super::ast::JavaScriptParameter {
                    span: Span::new(source.id(), first, last),
                    name,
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

impl Default for JavaScriptParser {
    fn default() -> Self {
        Self::new()
    }
}
