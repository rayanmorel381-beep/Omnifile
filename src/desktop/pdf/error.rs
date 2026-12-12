//! PDF-specific error kinds and source-position helpers.

/// Enumerates the failures that can occur while parsing or validating PDF input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfErrorKind {
    /// The input does not start with a plausible PDF header.
    InvalidHeader,
    /// An object declaration or reference looked malformed.
    InvalidObject,
    /// A PDF string literal was opened but never closed.
    UnterminatedString,
    /// An array was opened but never closed.
    UnterminatedArray,
    /// A dictionary was opened but never closed.
    UnterminatedDictionary,
    /// A hexadecimal string contained invalid digits or structure.
    InvalidHexString,
    /// The `startxref` marker required by PDF structure was not found.
    MissingStartxref,
    /// The configured maximum number of parsed objects was exceeded.
    MaxObjectsExceeded,
    /// An underlying filesystem or I/O operation failed.
    IoError,
}

/// Human-readable line and column information derived from a byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdfErrorPosition {
    pub line: usize,
    pub column: usize,
}

/// Concrete PDF error containing the error kind and offending byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdfError {
    pub kind: PdfErrorKind,
    pub offset: usize,
}

impl PdfError {
    pub(crate) const fn new(kind: PdfErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    /// Converts the stored byte offset into a 1-based line and column pair.
    pub fn line_column(&self, input: &[u8]) -> PdfErrorPosition {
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
        PdfErrorPosition { line, column: col }
    }
}
