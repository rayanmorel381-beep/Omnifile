//! Markdown-specific error kinds and source-position helpers.

/// Enumerates the failures that can occur while parsing or validating Markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MdErrorKind {
    /// The parser reached end-of-input unexpectedly.
    Eof,
    /// A heading line was malformed.
    InvalidHeading,
    /// A list structure was malformed or inconsistent.
    InvalidList,
    /// A Markdown table row or separator was malformed.
    InvalidTable,
    /// A fenced code block was opened but never closed.
    UnterminatedCodeBlock,
    /// An inline code span was opened but never closed.
    UnterminatedCodeSpan,
    /// The configured nesting depth limit was exceeded.
    MaxDepthExceeded,
    /// A line exceeded the configured maximum allowed length.
    MaxLineLengthExceeded,
    /// The overall node-count limit for the parse was exceeded.
    MaxNodeCountExceeded,
    /// A list exceeded the configured maximum number of items.
    MaxListLengthExceeded,
    /// The input contained bytes that were not valid UTF-8.
    InvalidUtf8,
    /// An underlying filesystem or I/O operation failed.
    IoError,
}

/// Human-readable line and column information derived from a byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MdErrorPosition {
    pub line: usize,
    pub column: usize,
}

/// Concrete Markdown error containing the error kind and offending byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MdError {
    pub kind: MdErrorKind,
    pub offset: usize,
}

impl MdError {
    pub(crate) const fn new(kind: MdErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    /// Converts the stored byte offset into a 1-based line and column pair.
    pub fn line_column(&self, input: &[u8]) -> MdErrorPosition {
        let end = core::cmp::min(self.offset, input.len());
        let mut line = 1usize;
        let mut col = 1usize;
        let mut idx = 0usize;

        while idx < end {
            if input[idx] == b'\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            idx += 1;
        }

        MdErrorPosition { line, column: col }
    }
}
