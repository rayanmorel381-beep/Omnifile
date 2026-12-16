use crate::{
    core::omni::sitter::model::source::SourceFile,
    core::omni::sitter::model::token::{TokenKind, TokenStream},
};

use super::ast::RustNode;

pub struct RustParser;

impl RustParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, source: &SourceFile, tokens: &TokenStream) -> RustNode {
        let span = match (tokens.first(), tokens.last()) {
            (Some(first), Some(last)) => crate::core::omni::sitter::model::source::Span::new(
                source.id(),
                first.start(),
                last.end(),
            ),
            _ => crate::core::omni::sitter::model::source::Span::new(
                source.id(),
                0,
                source.len() as u32,
            ),
        };

        let mut syntax = TokenStream::with_capacity(tokens.len());
        for token in tokens.iter() {
            if !matches!(
                token.kind(),
                TokenKind::Whitespace | TokenKind::Newline | TokenKind::Comment
            ) {
                syntax.push(token.clone());
            }
        }
        let items = self.parse_items(source, &syntax);

        RustNode::Crate { span, items }
    }

    fn parse_items(&self, source: &SourceFile, tokens: &TokenStream) -> Vec<RustNode> {
        let mut items = Vec::new();
        let mut index = 0;

        while index < tokens.len() {
            let Some(token) = tokens.get(index) else {
                break;
            };

            if token.kind() != TokenKind::Keyword {
                index += 1;
                continue;
            }

            let keyword = source
                .slice(token.start() as usize, token.end() as usize)
                .unwrap_or("");

            match keyword {
                "fn" => {
                    if let Some((node, next)) = self.parse_function(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                "struct" => {
                    if let Some((node, next)) = self.parse_struct(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                "enum" => {
                    if let Some((node, next)) = self.parse_enum(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                "trait" => {
                    if let Some((node, next)) = self.parse_trait(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                "mod" => {
                    if let Some((node, next)) = self.parse_module(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                "use" => {
                    if let Some((node, next)) = self.parse_use(source, tokens, index) {
                        items.push(node);
                        index = next;
                        continue;
                    }
                }
                _ => {}
            }

            index += 1;
        }

        items
    }

    fn parse_function(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let fn_token = tokens.get(start)?;
        let name_token = tokens.get(start + 1)?;

        if name_token.kind() != TokenKind::Identifier {
            return None;
        }

        let name = source
            .slice(name_token.start() as usize, name_token.end() as usize)?
            .to_string();

        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        let span = crate::core::omni::sitter::model::source::Span::new(
            source.id(),
            fn_token.start(),
            end_token.end(),
        );

        let parameters = tokens
            .get(start + 2)
            .filter(|token| token.kind() == TokenKind::Identifier)
            .and_then(|token| {
                let name = source.slice(token.start() as usize, token.end() as usize)?;
                Some(vec![super::ast::RustParameter::new(
                    crate::core::omni::sitter::model::source::Span::new(
                        source.id(),
                        token.start(),
                        token.end(),
                    ),
                    Some(name.to_owned()),
                    None,
                )])
            })
            .unwrap_or_default();

        Some((
            RustNode::Function {
                span,
                name: Some(name),
                parameters,
                return_type: None,
                body: None,
                async_: false,
                unsafe_: false,
            },
            end_index + 1,
        ))
    }

    fn parse_struct(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let start_token = tokens.get(start)?;
        let name_token = tokens.get(start + 1)?;

        let name = if name_token.kind() == TokenKind::Identifier {
            source
                .slice(name_token.start() as usize, name_token.end() as usize)
                .map(str::to_string)
        } else {
            None
        };

        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        Some((
            RustNode::Struct {
                span: crate::core::omni::sitter::model::source::Span::new(
                    source.id(),
                    start_token.start(),
                    end_token.end(),
                ),
                name,
                fields: Vec::new(),
            },
            end_index + 1,
        ))
    }

    fn parse_enum(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let start_token = tokens.get(start)?;
        let name_token = tokens.get(start + 1)?;

        let name = if name_token.kind() == TokenKind::Identifier {
            source
                .slice(name_token.start() as usize, name_token.end() as usize)
                .map(str::to_string)
        } else {
            None
        };

        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        Some((
            RustNode::Enum {
                span: crate::core::omni::sitter::model::source::Span::new(
                    source.id(),
                    start_token.start(),
                    end_token.end(),
                ),
                name,
                variants: Vec::new(),
            },
            end_index + 1,
        ))
    }

    fn parse_trait(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let start_token = tokens.get(start)?;
        let name_token = tokens.get(start + 1)?;

        let name = if name_token.kind() == TokenKind::Identifier {
            source
                .slice(name_token.start() as usize, name_token.end() as usize)
                .map(str::to_string)
        } else {
            None
        };

        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        Some((
            RustNode::Trait {
                span: crate::core::omni::sitter::model::source::Span::new(
                    source.id(),
                    start_token.start(),
                    end_token.end(),
                ),
                name,
                items: Vec::new(),
            },
            end_index + 1,
        ))
    }

    fn parse_module(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let start_token = tokens.get(start)?;
        let name_token = tokens.get(start + 1)?;

        let name = if name_token.kind() == TokenKind::Identifier {
            source
                .slice(name_token.start() as usize, name_token.end() as usize)
                .map(str::to_string)
        } else {
            None
        };

        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        Some((
            RustNode::Module {
                span: crate::core::omni::sitter::model::source::Span::new(
                    source.id(),
                    start_token.start(),
                    end_token.end(),
                ),
                name,
                items: Vec::new(),
            },
            end_index + 1,
        ))
    }

    fn parse_use(
        &self,
        source: &SourceFile,
        tokens: &TokenStream,
        start: usize,
    ) -> Option<(RustNode, usize)> {
        let start_token = tokens.get(start)?;
        let end_index = find_item_end(source, tokens, start);
        let end_token = tokens.get(end_index)?;

        let path = source
            .slice(start_token.end() as usize, end_token.end() as usize)
            .unwrap_or("")
            .trim()
            .trim_end_matches(';')
            .trim()
            .to_string();

        Some((
            RustNode::Use {
                span: crate::core::omni::sitter::model::source::Span::new(
                    source.id(),
                    start_token.start(),
                    end_token.end(),
                ),
                path,
            },
            end_index + 1,
        ))
    }
}

impl Default for RustParser {
    fn default() -> Self {
        Self::new()
    }
}

fn find_item_end(source: &SourceFile, tokens: &TokenStream, start: usize) -> usize {
    let mut depth = 0usize;
    let mut index = start;
    let mut body_started = false;

    while index < tokens.len() {
        let Some(token) = tokens.get(index) else {
            break;
        };

        let text = source
            .slice(token.start() as usize, token.end() as usize)
            .unwrap_or("");

        match text {
            "{" => {
                depth += 1;
                body_started = true;
            }
            "}" => {
                if body_started {
                    depth = depth.saturating_sub(1);

                    if depth == 0 {
                        return index;
                    }
                }
            }
            ";" if !body_started => return index,
            _ => {}
        }

        index += 1;
    }

    tokens.len().saturating_sub(1)
}
