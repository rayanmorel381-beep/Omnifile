use crate::{
    core::omni::sitter::model::partition::{Boundary, BoundaryKind, SourceUnit},
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{TokenKind, TokenStream},
};

pub struct JavaPartitioner;

impl JavaPartitioner {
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
                let kind = source
                    .slice_span(token.span())
                    .map(|text| match text {
                        "package" => BoundaryKind::Module,
                        "class" => BoundaryKind::Class,
                        "interface" => BoundaryKind::Interface,
                        "enum" => BoundaryKind::Enum,
                        _ => BoundaryKind::Statement,
                    })
                    .unwrap_or(BoundaryKind::Statement);

                let start = token.start();

                if let Some(end) = find_boundary_end(source, &tokens, index) {
                    unit.add_boundary(Boundary::new(kind, Span::new(source.id(), start, end)));
                }
            }

            index += 1;
        }
    }
}

impl Default for JavaPartitioner {
    fn default() -> Self {
        Self::new()
    }
}

fn find_boundary_end(
    source: &SourceFile,
    tokens: &[&crate::core::omni::sitter::model::token::Token],
    start: usize,
) -> Option<u32> {
    let mut brace_depth = 0usize;
    let mut saw_body = false;

    for token in &tokens[start..] {
        let span = token.span();

        if span.is_empty() {
            continue;
        }

        let text = source.slice_span(span).unwrap_or_default();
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
        "package_declaration" => BoundaryKind::Module,
        "class_declaration" | "record_declaration" => BoundaryKind::Class,
        "interface_declaration" | "annotation_type_declaration" => BoundaryKind::Interface,
        "enum_declaration" => BoundaryKind::Enum,
        "method_declaration" | "constructor_declaration" => BoundaryKind::Method,
        "class_body" | "interface_body" | "block" | "constructor_body" => BoundaryKind::Block,
        "field_declaration" | "import_declaration" => BoundaryKind::Statement,
        _ => return None,
    })
}
