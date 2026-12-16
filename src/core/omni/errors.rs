use super::format::Format;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorContext {
    pub format: Option<&'static str>,
    pub offset: usize,
    pub line: usize,
    pub column: usize,
    pub snippet: Option<String>,
}

impl ErrorContext {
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

#[derive(Debug, Clone, PartialEq)]
pub struct ConvertError {
    pub kind: ConvertErrorKind,
    pub context: Option<ErrorContext>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConvertErrorKind {
    ParseError(String),
    InvalidStructure(String),
    UnsupportedConversion,
    UnsupportedFormat(String),
}

impl ConvertError {
    pub fn parse(msg: impl Into<String>) -> Self {
        Self {
            kind: ConvertErrorKind::ParseError(msg.into()),
            context: None,
        }
    }

    pub fn structure(msg: impl Into<String>) -> Self {
        Self {
            kind: ConvertErrorKind::InvalidStructure(msg.into()),
            context: None,
        }
    }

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

    pub fn with_context(mut self, context: ErrorContext) -> Self {
        self.context = Some(context);
        self
    }

    pub fn message(&self) -> Option<&str> {
        match &self.kind {
            ConvertErrorKind::ParseError(msg)
            | ConvertErrorKind::InvalidStructure(msg)
            | ConvertErrorKind::UnsupportedFormat(msg) => Some(msg.as_str()),
            ConvertErrorKind::UnsupportedConversion => None,
        }
    }

    pub fn location(&self) -> Option<(usize, usize)> {
        self.context.as_ref().map(|ctx| (ctx.line, ctx.column))
    }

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

fn line_column_from_offset(input: &[u8], offset: usize) -> (usize, usize) {
    let end = core::cmp::min(offset, input.len());
    let mut line = 1usize;
    let mut column = 1usize;
    let mut idx = 0usize;

    while idx < end {
        if input[idx] == b'\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
        idx += 1;
    }

    (line, column)
}

fn excerpt_around(input: &[u8], offset: usize) -> Option<String> {
    if input.is_empty() {
        return None;
    }

    let anchor = core::cmp::min(offset, input.len().saturating_sub(1));
    let mut start = anchor;
    while start > 0 && !matches!(input[start - 1], b'\n' | b'\r') {
        start -= 1;
    }

    let mut end = anchor;
    while end < input.len() && !matches!(input[end], b'\n' | b'\r') {
        end += 1;
    }

    let excerpt = String::from_utf8_lossy(&input[start..end])
        .replace(['\r', '\n', '\t'], " ")
        .trim()
        .chars()
        .take(120)
        .collect::<String>();

    if excerpt.is_empty() {
        None
    } else {
        Some(excerpt)
    }
}

pub(crate) fn parse_error_with_context(
    fmt: Format,
    input: &[u8],
    offset: usize,
    message: impl Into<String>,
) -> ConvertError {
    let (line, column) = line_column_from_offset(input, offset);
    ConvertError::parse(message).with_context(ErrorContext::new(
        Some(fmt.as_str()),
        offset,
        line,
        column,
        excerpt_around(input, offset),
    ))
}

#[cfg(any(
    omni_code,
    feature = "csv",
    feature = "html",
    feature = "ini",
    feature = "markdown",
    feature = "pdf",
    feature = "toml",
    feature = "txt",
    feature = "xml",
    feature = "yaml",
))]
pub(crate) fn utf8_error(fmt: Format, input: &[u8], error: std::str::Utf8Error) -> ConvertError {
    parse_error_with_context(fmt, input, error.valid_up_to(), "invalid utf-8")
}

macro_rules! located_error {
    ($feature:literal, $error:ident, $kind:ident, $position:ident, $definition:item) => {
        #[cfg(feature = $feature)]
        $definition

        #[cfg(feature = $feature)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $position {
            pub line: usize,
            pub column: usize,
        }

        #[cfg(feature = $feature)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $error {
            pub kind: $kind,
            pub offset: usize,
        }

        #[cfg(feature = $feature)]
        impl $error {
            pub(crate) const fn new(kind: $kind, offset: usize) -> Self {
                Self { kind, offset }
            }

            pub fn line_column(&self, input: &[u8]) -> $position {
                let (line, column) = line_column_from_offset(input, self.offset);
                $position { line, column }
            }
        }
    };
}

located_error!(
    "csv",
    CsvError,
    CsvErrorKind,
    CsvErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum CsvErrorKind {
        UnexpectedQuote,
        UnterminatedQuotedField,
        InvalidUtf8,
        TrailingCharactersAfterQuote,
        InconsistentColumnCount,
        MaxRowsExceeded,
        MaxColumnsExceeded,
        MaxFieldLengthExceeded,
        MaxNodeCountExceeded,
        IoError,
    }
);

located_error!(
    "html",
    HtmlError,
    HtmlErrorKind,
    HtmlErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HtmlErrorKind {
        Eof,
        UnexpectedToken,
        InvalidTagName,
        UnterminatedTag,
        UnterminatedComment,
        UnterminatedAttribute,
        UnterminatedDoctype,
        UnterminatedEntity,
        DuplicateAttribute,
        MismatchedClosingTag,
        InvalidUtf8,
        MaxDepthExceeded,
        MaxNodeCountExceeded,
        MaxAttributeCountExceeded,
        MaxAttributeValueLengthExceeded,
        IoError,
    }
);

located_error!(
    "ini",
    IniError,
    IniErrorKind,
    IniErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum IniErrorKind {
        InvalidUtf8,
        UnterminatedSection,
        EmptySectionName,
        InvalidKey,
        DuplicateSection,
        DuplicateKey,
        MaxSectionsExceeded,
        MaxKeysExceeded,
        MaxKeyLengthExceeded,
        MaxValueLengthExceeded,
        IoError,
    }
);

located_error!(
    "json",
    JsonError,
    JsonErrorKind,
    JsonErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum JsonErrorKind {
        Eof,
        TrailingCharacters,
        UnexpectedToken,
        InvalidLiteral,
        InvalidNumber,
        InvalidEscape,
        InvalidUnicodeEscape,
        InvalidUnicodeSurrogate,
        ControlCharacterInString,
        InvalidUtf8,
        MaxDepthExceeded,
        MaxStringLengthExceeded,
        MaxArrayLengthExceeded,
        MaxObjectLengthExceeded,
        MaxNodeCountExceeded,
        DuplicateObjectKey,
        IoError,
    }
);

located_error!(
    "markdown",
    MdError,
    MdErrorKind,
    MdErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MdErrorKind {
        Eof,
        InvalidHeading,
        InvalidList,
        InvalidTable,
        UnterminatedCodeBlock,
        UnterminatedCodeSpan,
        MaxDepthExceeded,
        MaxLineLengthExceeded,
        MaxNodeCountExceeded,
        MaxListLengthExceeded,
        InvalidUtf8,
        IoError,
    }
);

located_error!(
    "pdf",
    PdfError,
    PdfErrorKind,
    PdfErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PdfErrorKind {
        InvalidHeader,
        InvalidObject,
        UnterminatedString,
        UnterminatedArray,
        UnterminatedDictionary,
        InvalidHexString,
        MissingStartxref,
        MaxObjectsExceeded,
        IoError,
    }
);

located_error!(
    "pdml",
    PdmlError,
    PdmlErrorKind,
    PdmlErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PdmlErrorKind {
        InvalidUtf8,
        Eof,
        UnexpectedToken,
        InvalidTagName,
        UnsupportedRoot,
        UnterminatedTag,
        UnterminatedComment,
        UnterminatedCdata,
        UnterminatedProcessingInstruction,
        UnterminatedAttributeValue,
        MismatchedClosingTag,
        DuplicateAttribute,
        InvalidEntity,
        InvalidDeclaration,
        MaxDepthExceeded,
        MaxNodeCountExceeded,
        MaxAttributeCountExceeded,
        MaxAttributeValueLengthExceeded,
        IoError,
    }
);

located_error!(
    "toml",
    TomlError,
    TomlErrorKind,
    TomlErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum TomlErrorKind {
        InvalidUtf8,
        Eof,
        UnexpectedToken,
        InvalidKey,
        InvalidString,
        InvalidEscape,
        InvalidNumber,
        InvalidDate,
        UnterminatedString,
        UnterminatedArray,
        UnterminatedInlineTable,
        DuplicateKey,
        DuplicateTable,
        MaxDepthExceeded,
        MaxKeyLengthExceeded,
        MaxStringLengthExceeded,
        MaxArrayLengthExceeded,
        MaxTableLengthExceeded,
        MaxNodeCountExceeded,
        IoError,
    }
);

located_error!(
    "xml",
    XmlError,
    XmlErrorKind,
    XmlErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum XmlErrorKind {
        InvalidUtf8,
        Eof,
        UnexpectedToken,
        InvalidTagName,
        UnterminatedTag,
        UnterminatedComment,
        UnterminatedCdata,
        UnterminatedProcessingInstruction,
        UnterminatedAttributeValue,
        MismatchedClosingTag,
        DuplicateAttribute,
        InvalidEntity,
        InvalidDeclaration,
        MaxDepthExceeded,
        MaxNodeCountExceeded,
        MaxAttributeCountExceeded,
        MaxAttributeValueLengthExceeded,
        IoError,
    }
);

located_error!(
    "yaml",
    YamlError,
    YamlErrorKind,
    YamlErrorPosition,
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum YamlErrorKind {
        Eof,
        InvalidIndentation,
        UnexpectedToken,
        InvalidMappingKey,
        InvalidScalar,
        UnsupportedFeature,
        MaxDepthExceeded,
        MaxScalarLengthExceeded,
        MaxSequenceLengthExceeded,
        MaxMappingLengthExceeded,
        MaxNodeCountExceeded,
        IoError,
    }
);

#[cfg(feature = "zip")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZipError {
    Invalid(&'static str),
    UnexpectedEof,
    Unsupported(&'static str),
    Utf8,
}

#[cfg(feature = "zip")]
impl std::fmt::Display for ZipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) | Self::Unsupported(reason) => write!(f, "ZIP: {reason}"),
            Self::UnexpectedEof => f.write_str("ZIP: truncated archive"),
            Self::Utf8 => f.write_str("ZIP: member name is not UTF-8"),
        }
    }
}

#[cfg(feature = "zip")]
impl std::error::Error for ZipError {}

#[cfg(feature = "zip")]
impl From<ZipError> for ConvertError {
    fn from(error: ZipError) -> Self {
        Self::parse(error.to_string())
    }
}

#[cfg(feature = "project")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaoError {
    Empty,
    Invalid(&'static str),
    Io(String),
}
#[cfg(feature = "project")]
impl std::fmt::Display for MaoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("empty MAO document"),
            Self::Invalid(s) => f.write_str(s),
            Self::Io(s) => f.write_str(s),
        }
    }
}
#[cfg(feature = "project")]
impl std::error::Error for MaoError {}

#[cfg(any(test, feature = "mp4"))]
pub(crate) fn invalid_mp4(message: &str) -> ConvertError {
    ConvertError::structure(format!("MP4: {message}"))
}
