//! Unified error model for format-neutral parsing and conversion operations.

/// Additional location and snippet metadata attached to a [`ConvertError`].
///
/// This information is used to turn low-level parser offsets into more useful
/// diagnostics for users and auditors, including the related format, line,
/// column, and a nearby excerpt of the offending input when available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorContext {
    /// Optional format label such as `json` or `yaml`.
    pub format: Option<&'static str>,
    /// Absolute byte offset where the error was detected.
    pub offset: usize,
    /// 1-based line number derived from the offset.
    pub line: usize,
    /// 1-based column number derived from the offset.
    pub column: usize,
    /// Optional nearby source excerpt used in error messages.
    pub snippet: Option<String>,
}

impl ErrorContext {
    /// Creates a new context object from raw position and snippet information.
    pub fn new(
        format: Option<&'static str>,
        offset: usize,
        line: usize,
        column: usize,
        snippet: Option<String>,
    ) -> Self {
        Self {
            format,
            offset,
            line,
            column,
            snippet,
        }
    }
}

/// Format-neutral error type returned by the public core facade.
///
/// `ConvertError` is used whenever the caller interacts with Omnifile through
/// `omnifile::api`, regardless of the underlying source or target format.
#[derive(Debug, Clone, PartialEq)]
pub struct ConvertError {
    /// Broad category and human-readable message for the failure.
    pub kind: ConvertErrorKind,
    /// Optional location metadata attached by the parsing layer.
    pub context: Option<ErrorContext>,
}

/// Broad error categories used by [`ConvertError`].
///
/// These categories intentionally remain small and stable so callers can handle
/// errors consistently without depending on any one format's internal details.
#[derive(Debug, Clone, PartialEq)]
pub enum ConvertErrorKind {
    /// The source input could not be parsed for the requested format.
    ParseError(String),
    /// The input parsed partially but violated a stronger structural invariant.
    InvalidStructure(String),
    /// The requested source/target conversion pair is not supported.
    UnsupportedConversion,
    /// A known file format has no enabled implementation for this operation.
    UnsupportedFormat(String),
}

impl ConvertError {
    /// Constructs a parse-oriented error with a caller-provided message.
    pub fn parse(msg: impl Into<String>) -> Self {
        Self {
            kind: ConvertErrorKind::ParseError(msg.into()),
            context: None,
        }
    }

    /// Constructs a structure-oriented error with a caller-provided message.
    pub fn structure(msg: impl Into<String>) -> Self {
        Self {
            kind: ConvertErrorKind::InvalidStructure(msg.into()),
            context: None,
        }
    }

    /// Constructs an error indicating that the requested conversion is unsupported.
    pub fn unsupported() -> Self {
        Self {
            kind: ConvertErrorKind::UnsupportedConversion,
            context: None,
        }
    }

    pub(super) fn unsupported_format(message: String) -> Self {
        Self {
            kind: ConvertErrorKind::UnsupportedFormat(message),
            context: None,
        }
    }

    /// Attaches detailed position metadata to the error and returns the updated value.
    pub fn with_context(mut self, context: ErrorContext) -> Self {
        self.context = Some(context);
        self
    }

    /// Returns the stored human-readable message when the error kind carries one.
    pub fn message(&self) -> Option<&str> {
        match &self.kind {
            ConvertErrorKind::ParseError(msg)
            | ConvertErrorKind::InvalidStructure(msg)
            | ConvertErrorKind::UnsupportedFormat(msg) => Some(msg.as_str()),
            ConvertErrorKind::UnsupportedConversion => None,
        }
    }

    /// Returns the `(line, column)` pair if source context is available.
    pub fn location(&self) -> Option<(usize, usize)> {
        self.context.as_ref().map(|ctx| (ctx.line, ctx.column))
    }

    /// Returns the nearby source snippet when one was attached to the error.
    pub fn snippet(&self) -> Option<&str> {
        self.context.as_ref().and_then(|ctx| ctx.snippet.as_deref())
    }
}

impl core::fmt::Display for ConvertError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.kind {
            ConvertErrorKind::ParseError(msg) => write!(f, "parse error: {msg}")?,
            ConvertErrorKind::InvalidStructure(msg) => write!(f, "invalid structure: {msg}")?,
            ConvertErrorKind::UnsupportedConversion => f.write_str("unsupported conversion")?,
            ConvertErrorKind::UnsupportedFormat(msg) => write!(f, "unsupported format: {msg}")?,
        }

        if let Some(context) = &self.context {
            if let Some(format) = context.format {
                write!(f, " [{}]", format)?;
            }
            write!(f, " at line {}, column {}", context.line, context.column)?;
            if let Some(snippet) = context.snippet.as_deref()
                && !snippet.is_empty()
            {
                write!(f, " near `{snippet}`")?;
            }
        }

        Ok(())
    }
}

impl std::error::Error for ConvertError {}

impl From<std::io::Error> for ConvertError {
    fn from(value: std::io::Error) -> Self {
        Self::parse(value.to_string())
    }
}

use std::fmt;
pub type ExchangeResult<T> = Result<T, ExchangeError>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExchangeError {
    Invalid(&'static str),
    Unsupported(&'static str),
    UnexpectedEof,
    Utf8,
}
impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) => write!(f, "invalid exchange document: {s}"),
            Self::Unsupported(s) => write!(f, "unsupported exchange feature: {s}"),
            Self::UnexpectedEof => f.write_str("unexpected end of exchange document"),
            Self::Utf8 => f.write_str("invalid UTF-8 in exchange document"),
        }
    }
}
impl std::error::Error for ExchangeError {}
