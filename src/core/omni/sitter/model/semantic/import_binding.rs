use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::{FileId, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportBinding {
    file_id: FileId,
    span: Span,
    source_path: String,
    imported_name: String,
    local_name: String,
    target_file: Option<FileId>,
}

impl ImportBinding {
    pub fn new(
        file_id: FileId,
        span: Span,
        source_path: impl Into<String>,
        imported_name: impl Into<String>,
        local_name: impl Into<String>,
    ) -> Self {
        Self {
            file_id,
            span,
            source_path: source_path.into(),
            imported_name: imported_name.into(),
            local_name: local_name.into(),
            target_file: None,
        }
    }
}

record!(ImportBinding {
    file_id,
    imported_name,
    local_name,
    source_path,
    span,
    target_file
});
