use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::Span;

use super::{Boundary, BoundaryKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceUnit {
    span: Span,
    boundaries: Vec<Boundary>,
}

impl SourceUnit {
    pub fn new(span: Span) -> Self {
        Self {
            span,
            boundaries: Vec::new(),
        }
    }

    pub fn with_boundaries(span: Span, boundaries: Vec<Boundary>) -> Self {
        Self { span, boundaries }
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn boundaries(&self) -> &[Boundary] {
        &self.boundaries
    }

    pub fn boundaries_mut(&mut self) -> &mut Vec<Boundary> {
        &mut self.boundaries
    }

    pub fn add_boundary(&mut self, boundary: Boundary) {
        self.boundaries.push(boundary);
    }

    pub fn len(&self) -> u32 {
        self.span.len()
    }

    pub fn is_empty(&self) -> bool {
        self.span.is_empty()
    }

    pub fn contains(&self, span: Span) -> bool {
        self.span.contains(span)
    }

    pub fn boundaries_of_kind(&self, kind: BoundaryKind) -> impl Iterator<Item = &Boundary> {
        self.boundaries
            .iter()
            .filter(move |boundary| boundary.kind() == kind)
    }

    pub fn clear_boundaries(&mut self) {
        self.boundaries.clear();
    }
}

impl IntoIterator for SourceUnit {
    type Item = Boundary;
    type IntoIter = std::vec::IntoIter<Boundary>;

    fn into_iter(self) -> Self::IntoIter {
        self.boundaries.into_iter()
    }
}

impl<'a> IntoIterator for &'a SourceUnit {
    type Item = &'a Boundary;
    type IntoIter = std::slice::Iter<'a, Boundary>;

    fn into_iter(self) -> Self::IntoIter {
        self.boundaries.iter()
    }
}

record!(SourceUnit { boundaries, span });
