//! JSON-specific error kinds and source-position helpers.

/// Enumerates the failures that can occur while parsing or validating JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonErrorKind {
    /// The parser reached end-of-input unexpectedly.
    Eof,
    /// Extra non-whitespace characters appeared after a complete JSON value.
    TrailingCharacters,
    /// A token appeared where the JSON grammar did not allow it.
    UnexpectedToken,
    /// A literal such as `true`, `false`, or `null` was malformed.
    InvalidLiteral,
    /// A numeric literal was malformed.
    InvalidNumber,
    /// A string escape sequence was invalid.
    InvalidEscape,
    /// A Unicode escape sequence was malformed.
    InvalidUnicodeEscape,
    /// A surrogate pair was malformed or incomplete.
    InvalidUnicodeSurrogate,
    /// A control character appeared unescaped inside a string.
    ControlCharacterInString,
    /// The input contained bytes that were not valid UTF-8.
    InvalidUtf8,
    /// The configured maximum nesting depth was exceeded.
    MaxDepthExceeded,
    /// A string exceeded the configured maximum allowed length.
    MaxStringLengthExceeded,
    /// An array exceeded the configured maximum number of items.
    MaxArrayLengthExceeded,
    /// An object exceeded the configured maximum number of entries.
    MaxObjectLengthExceeded,
    /// The overall node-count limit for the parse was exceeded.
    MaxNodeCountExceeded,
    /// A duplicate key was found in an object while duplicates were disallowed.
    DuplicateObjectKey,
    /// An underlying filesystem or I/O operation failed.
    IoError,
}

/// Human-readable line and column information derived from a byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonErrorPosition {
    pub line: usize,
    pub column: usize,
}

/// Concrete JSON error containing the error kind and offending byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonError {
    pub kind: JsonErrorKind,
    pub offset: usize,
}

impl JsonError {
    /// Creates a new JSON error from a kind and raw byte offset.
    pub(crate) const fn new(kind: JsonErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    /// Converts the stored byte offset into a 1-based line and column pair.
    pub fn line_column(&self, input: &[u8]) -> JsonErrorPosition {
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

        JsonErrorPosition { line, column: col }
    }
}
