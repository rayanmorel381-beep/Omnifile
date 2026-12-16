use crate::{
    core::omni::sitter::model::partition::{Boundary, BoundaryKind, SourceUnit},
    core::omni::sitter::model::source::{SourceFile, Span},
    core::omni::sitter::model::token::{TokenKind, TokenStream},
};

pub struct PythonPartitioner;

impl PythonPartitioner {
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
            .filter(|token| !matches!(token.kind(), TokenKind::Whitespace | TokenKind::Comment))
            .collect();

        let mut index = 0;

        while index < tokens.len() {
            let token = tokens[index];

            if token.is(TokenKind::Keyword) {
                let kind = source
                    .slice_span(token.span())
                    .map(|text| match text {
                        "class" => BoundaryKind::Class,
                        "def" => BoundaryKind::Function,
                        "async" => BoundaryKind::Function,
                        "import" | "from" => BoundaryKind::Module,
                        _ => BoundaryKind::Statement,
                    })
                    .unwrap_or(BoundaryKind::Statement);

                let start = token.start();

                if let Some(end) = find_boundary_end(&tokens, index) {
                    unit.add_boundary(Boundary::new(kind, Span::new(source.id(), start, end)));
                }
            }

            index += 1;
        }
    }
}

impl Default for PythonPartitioner {
    fn default() -> Self {
        Self::new()
    }
}

fn find_boundary_end(
    tokens: &[&crate::core::omni::sitter::model::token::Token],
    start: usize,
) -> Option<u32> {
    for token in &tokens[start..] {
        if token.is(TokenKind::Newline) {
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
        "class_definition" => BoundaryKind::Class,
        "function_definition" | "lambda" => BoundaryKind::Function,
        "block" => BoundaryKind::Block,
        "assignment"
        | "import_statement"
        | "import_from_statement"
        | "return_statement"
        | "decorated_definition" => BoundaryKind::Statement,
        _ => return None,
    })
}
