use crate::{
    core::omni::sitter::model::partition::{Boundary, BoundaryKind, SourceUnit},
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{TokenKind, TokenStream},
};

pub struct CppPartitioner;

impl CppPartitioner {
    pub fn new() -> Self {
        Self
    }

    pub fn partition(&self, source: &SourceFile, tokens: &TokenStream) -> SourceUnit {
        let span = Span::new(source.id(), 0, source.text().len() as u32);

        let mut unit = SourceUnit::new(span);

        unit.add_boundary(Boundary::new(BoundaryKind::File, span));

        self.collect_boundaries(&mut unit, source, tokens);

        unit
    }

    fn collect_boundaries(&self, unit: &mut SourceUnit, source: &SourceFile, tokens: &TokenStream) {
        let tokens: Vec<_> = tokens
            .iter()
            .filter(|token| {
                !matches!(
                    token.kind(),
                    TokenKind::Whitespace | TokenKind::Newline | TokenKind::Comment
                )
            })
            .collect();

        let mut index = 0;

        while index < tokens.len() {
            let token = tokens[index];

            if token.is(TokenKind::Keyword) {
                let start = token.start();

                let kind = source
                    .slice_span(token.span())
                    .map(|text| match text {
                        "namespace" => BoundaryKind::Namespace,
                        "class" => BoundaryKind::Class,
                        "struct" => BoundaryKind::Struct,
                        _ => BoundaryKind::Statement,
                    })
                    .unwrap_or(BoundaryKind::Statement);

                if let Some(end) = find_declaration_end(source, &tokens, index) {
                    unit.add_boundary(Boundary::new(kind, Span::new(source.id(), start, end)));

                    index += 1;
                    continue;
                }
            }

            index += 1;
        }
    }
}

impl Default for CppPartitioner {
    fn default() -> Self {
        Self::new()
    }
}

fn find_declaration_end(
    source: &SourceFile,
    tokens: &[&crate::core::omni::sitter::model::token::Token],
    start: usize,
) -> Option<u32> {
    let mut brace_depth = 0usize;
    let mut saw_body = false;

    for token in &tokens[start..] {
        if token.span().is_empty() {
            continue;
        }

        if token.end() <= token.start() {
            continue;
        }

        let text = source.slice_span(token.span()).unwrap_or_default();
        if token.is(TokenKind::Punctuation) && text == "{" {
            brace_depth += 1;
            saw_body = true;
        } else if token.is(TokenKind::Punctuation) && text == "}" {
            brace_depth = brace_depth.saturating_sub(1);
            if saw_body && brace_depth == 0 {
                return Some(token.end());
            }
        } else if token.is(TokenKind::Punctuation) && text == ";" && brace_depth == 0 {
            return Some(token.end());
        }
    }

    tokens
        .get(start)
        .and_then(|_| tokens.last().map(|token| token.end()))
}

pub(super) fn from_cst(source: &SourceFile, root: tree_sitter::Node<'_>) -> SourceUnit {
    crate::core::omni::sitter::projection::partitions(source, root, boundary_kind)
}

fn boundary_kind(kind: &str) -> Option<BoundaryKind> {
    Some(match kind {
        "namespace_definition" => BoundaryKind::Namespace,
        "class_specifier" => BoundaryKind::Class,
        "struct_specifier" | "union_specifier" => BoundaryKind::Struct,
        "enum_specifier" => BoundaryKind::Enum,
        "function_definition" => BoundaryKind::Function,
        "compound_statement" | "declaration_list" => BoundaryKind::Block,
        "template_declaration" | "declaration" | "preproc_include" => BoundaryKind::Statement,
        _ => return None,
    })
}
