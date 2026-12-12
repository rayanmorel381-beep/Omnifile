//! Lightweight PDF value representation used by the parser API.

/// Lightweight PDF metadata returned by the parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfValue {
    /// Summary information about a parsed PDF document.
    Document {
        /// The parsed PDF version as `(major, minor)`.
        version: (u8, u8),
        /// The number of active pages in the page tree.
        page_count: usize,
    },
}

impl PdfValue {
    /// Returns `true` when the value represents a document summary.
    pub fn is_document(&self) -> bool {
        matches!(self, PdfValue::Document { .. })
    }

    /// Returns the parsed PDF version tuple `(major, minor)`.
    pub fn version(&self) -> (u8, u8) {
        match self {
            PdfValue::Document { version, .. } => *version,
        }
    }

    /// Returns the active page count.
    pub fn page_count(&self) -> usize {
        match self {
            PdfValue::Document { page_count, .. } => *page_count,
        }
    }
}
