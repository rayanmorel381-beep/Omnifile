//! CSV-specific error kinds and source-position helpers.

/// Enumerates the failures that can occur while parsing or validating CSV.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvErrorKind {
    /// A quote appeared where the CSV grammar did not allow it.
    UnexpectedQuote,
    /// A quoted field was opened but never closed.
    UnterminatedQuotedField,
    /// The input contained bytes that were not valid UTF-8.
    InvalidUtf8,
    /// Extra characters appeared after a closing quote in a field.
    TrailingCharactersAfterQuote,
    /// A record had a different number of columns than expected.
    InconsistentColumnCount,
    /// The configured maximum number of rows was exceeded.
    MaxRowsExceeded,
    /// The configured maximum number of columns was exceeded.
    MaxColumnsExceeded,
    /// A field exceeded the configured maximum length.
    MaxFieldLengthExceeded,
    /// The overall node-count limit for the parse was exceeded.
    MaxNodeCountExceeded,
    /// An underlying filesystem or I/O operation failed.
    IoError,
}

/// Human-readable line and column information derived from a byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvErrorPosition {
    pub line: usize,
    pub column: usize,
}

/// Concrete CSV error containing the error kind and offending byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvError {
    pub kind: CsvErrorKind,
    pub offset: usize,
}

impl CsvError {
    pub(crate) const fn new(kind: CsvErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    /// Converts the stored byte offset into a 1-based line and column pair.
    pub fn line_column(&self, input: &[u8]) -> CsvErrorPosition {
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

        CsvErrorPosition { line, column: col }
    }
}
