use crate::{
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{Token, TokenKind, TokenStream},
};

use super::ast::{PythonNode, PythonParameter};

pub struct PythonParser;

impl PythonParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, source: &SourceFile, tokens: &TokenStream) -> PythonNode {
        let span = tokens
            .first()
            .and_then(|first| {
                tokens
                    .last()
                    .and_then(|last| first.span().merge(last.span()))
            })
            .unwrap_or_else(|| Span::empty(source.id(), 0));

        let mut statements = Vec::new();
        let text = source.text();
        let token_vec: Vec<Token> = tokens.iter().cloned().collect();
        let mut offset = 0;

        for line in text.split_inclusive('\n') {
            let content = line.trim_end_matches(['\r', '\n']);
            let trimmed = content.trim_start();
            let indentation = content.len() - trimmed.len();
            let line_span = Span::new(source.id(), offset as u32, (offset + content.len()) as u32);
            offset += line.len();

            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if let Some(name) = declaration_name(trimmed, "def ")
                .or_else(|| declaration_name(trimmed, "async def "))
            {
                let parameters = self.parse_parameters(source, &token_vec, line_span);
                statements.push(PythonNode::Function {
                    span: line_span,
                    name: Some(name),
                    parameters,
                    body: Vec::new(),
                    async_: trimmed.starts_with("async def "),
                });
            } else if let Some(name) = declaration_name(trimmed, "class ") {
                statements.push(PythonNode::Class {
                    span: line_span,
                    name: Some(name),
                    bases: Vec::new(),
                    body: Vec::new(),
                });
            } else if indentation == 0 {
                if let Some((name, _)) = trimmed.split_once('=') {
                    let name = name.trim();
                    if is_identifier(name) {
                        statements.push(PythonNode::Variable {
                            span: line_span,
                            name: name.to_owned(),
                        });
                    }
                } else {
                    statements.push(PythonNode::Statement {
                        span: line_span,
                        text: trimmed.to_owned(),
                    });
                }
            }
        }

        PythonNode::Module { span, statements }
    }

    fn parse_parameters(
        &self,
        source: &SourceFile,
        tokens: &[Token],
        span: Span,
    ) -> Vec<PythonParameter> {
        let mut parameters = Vec::new();
        let mut inside = false;
        for token in tokens
            .iter()
            .filter(|token| token.start() >= span.start() && token.end() <= span.end())
        {
            let text = source
                .slice(token.start() as usize, token.end() as usize)
                .unwrap_or_default();
            if text == "(" {
                inside = true;
                continue;
            }
            if text == ")" {
                break;
            }
            if inside && token.is(TokenKind::Identifier) {
                parameters.push(PythonParameter {
                    span: token.span(),
                    name: Some(text.to_owned()),
                    type_annotation: None,
                });
            }
        }
        parameters
    }
}

fn declaration_name(line: &str, prefix: &str) -> Option<String> {
    let remainder = line.strip_prefix(prefix)?;
    let name = remainder
        .split(|character: char| character == '(' || character == ':' || character.is_whitespace())
        .next()
        .unwrap_or_default();
    is_identifier(name).then(|| name.to_owned())
}

fn is_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.chars().enumerate().all(|(index, character)| {
            character == '_'
                || character.is_ascii_alphabetic()
                || (index > 0 && character.is_ascii_digit())
        })
}

impl Default for PythonParser {
    fn default() -> Self {
        Self::new()
    }
}
