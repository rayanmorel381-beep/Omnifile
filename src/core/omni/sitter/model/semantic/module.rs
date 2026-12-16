use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::{FileId, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticModule {
    id: u64,
    name: Option<String>,
    path: Option<String>,
    span: Span,
    file_id: FileId,
    parent: Option<u64>,
    children: Vec<u64>,
    imports: Vec<u64>,
}

impl SemanticModule {
    pub fn new(id: u64, file_id: FileId, span: Span, name: Option<String>) -> Self {
        Self {
            id,
            name,
            path: None,
            span,
            file_id,
            parent: None,
            children: Vec::new(),
            imports: Vec::new(),
        }
    }
}

record!(SemanticModule {
    children,
    file_id,
    id,
    imports,
    name,
    parent,
    path,
    span
});
