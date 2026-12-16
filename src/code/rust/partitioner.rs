use crate::{
    core::omni::sitter::model::partition::{Boundary, BoundaryKind, SourceUnit},
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{TokenKind, TokenStream},
};

pub struct RustPartitioner;

impl RustPartitioner {
    pub fn new() -> Self {
        Self
    }

    pub fn partition(&self, source: &SourceFile, tokens: &TokenStream) -> SourceUnit {
        let file_span = Span::new(source.id(), 0, source.len() as u32);
        let mut unit = SourceUnit::new(file_span);

        unit.add_boundary(Boundary::new(BoundaryKind::File, file_span));

        let mut index = 0;

        while index < tokens.len() {
            let Some(token) = tokens.get(index) else {
                break;
            };

            if token.kind() != TokenKind::Keyword {
                index += 1;
                continue;
            }

            let Some(keyword) = source.slice(token.start() as usize, token.end() as usize) else {
                index += 1;
                continue;
            };

            let kind = match keyword {
                "mod" => Some(BoundaryKind::Module),
                "struct" => Some(BoundaryKind::Struct),
                "enum" => Some(BoundaryKind::Enum),
                "trait" => Some(BoundaryKind::Interface),
                "impl" => Some(BoundaryKind::Class),
                "fn" => Some(BoundaryKind::Function),
                _ => None,
            };

            if let Some(kind) = kind {
                let end = find_boundary_end(source, tokens, index);

                unit.add_boundary(Boundary::new(
                    kind,
                    Span::new(source.id(), token.start(), end),
                ));
            }

            index += 1;
        }

        unit
    }
}

impl Default for RustPartitioner {
    fn default() -> Self {
        Self::new()
    }
}

fn find_boundary_end(source: &SourceFile, tokens: &TokenStream, start: usize) -> u32 {
    let mut depth = 0u32;
    let mut found_body = false;
    let mut index = start;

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
                found_body = true;
            }
            "}" => {
                if found_body {
                    depth = depth.saturating_sub(1);

                    if depth == 0 {
                        return token.end();
                    }
                }
            }
            ";" if !found_body => {
                return token.end();
            }
            _ => {}
        }

        index += 1;
    }

    tokens
        .last()
        .map(|token| token.end())
        .unwrap_or(source.len() as u32)
}

pub(super) fn from_cst(source: &SourceFile, root: tree_sitter::Node<'_>) -> SourceUnit {
    crate::core::omni::sitter::projection::partitions(source, root, boundary_kind)
}

fn boundary_kind(kind: &str) -> Option<BoundaryKind> {
    Some(match kind {
        "mod_item" => BoundaryKind::Module,
        "struct_item" | "union_item" => BoundaryKind::Struct,
        "trait_item" => BoundaryKind::Interface,
        "enum_item" => BoundaryKind::Enum,
        "function_item" | "closure_expression" => BoundaryKind::Function,
        "block" | "declaration_list" => BoundaryKind::Block,
        "impl_item" | "use_declaration" | "let_declaration" | "const_item" | "static_item" => {
            BoundaryKind::Statement
        }
        _ => return None,
    })
}
