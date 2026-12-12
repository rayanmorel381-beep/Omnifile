//! YAML-specific error kinds and source-position helpers.

/// Enumerates the failures that can occur while parsing or validating YAML.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YamlErrorKind {
    /// The parser reached end-of-input unexpectedly.
    Eof,
    /// Indentation was malformed, inconsistent, or used tabs where spaces were required.
    InvalidIndentation,
    /// A token appeared where the YAML subset handled by the parser did not allow it.
    UnexpectedToken,
    /// A mapping key was malformed or missing.
    InvalidMappingKey,
    /// A scalar value could not be classified or parsed safely.
    InvalidScalar,
    /// The input uses a YAML feature intentionally not supported by this implementation.
    UnsupportedFeature,
    /// The configured nesting depth limit was exceeded.
    MaxDepthExceeded,
    /// A scalar exceeded the configured maximum length.
    MaxScalarLengthExceeded,
    /// A sequence exceeded the configured maximum number of items.
    MaxSequenceLengthExceeded,
    /// A mapping exceeded the configured maximum number of entries.
    MaxMappingLengthExceeded,
    /// The overall node-count limit for the parse was exceeded.
    MaxNodeCountExceeded,
    /// An underlying filesystem or I/O operation failed.
    IoError,
}

/// Human-readable line and column information derived from a byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YamlErrorPosition {
    pub line: usize,
    pub column: usize,
}

/// Concrete YAML error containing the error kind and offending byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YamlError {
    pub kind: YamlErrorKind,
    pub offset: usize,
}

impl YamlError {
    pub(crate) const fn new(kind: YamlErrorKind, offset: usize) -> Self {
        Self { kind, offset }
    }

    /// Converts the stored byte offset into a 1-based line and column pair.
    pub fn line_column(&self, input: &[u8]) -> YamlErrorPosition {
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

        YamlErrorPosition { line, column: col }
    }
}
