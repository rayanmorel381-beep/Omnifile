#[cfg(feature = "txt")]
use crate::core::omni::parser::utf8_error;
use crate::core::omni::{errors::ConvertError, value::OmniValue};

/// Validates UTF-8 without changing whitespace, line endings or a BOM.
#[cfg(feature = "txt")]
fn decode(input: &[u8]) -> Result<&str, ConvertError> {
    std::str::from_utf8(input).map_err(|error| utf8_error(crate::api::Format::Txt, input, error))
}

#[cfg(not(feature = "txt"))]
fn decode(_input: &[u8]) -> Result<&str, ConvertError> {
    Err(disabled())
}

pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError> {
    decode(input).map(|text| OmniValue::String(text.to_owned()))
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    decode(input).map(|_| ())
}

pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    validate(input).map(|_| vec!["text".to_owned()])
}

#[cfg(not(feature = "txt"))]
pub(super) fn disabled() -> ConvertError {
    ConvertError::parse("TXT support is disabled in this build (the \"txt\" feature is off)")
}

/// A block in the styled document exchanged between Markdown, HTML and PDF.
#[cfg(any(feature = "html", feature = "pdf"))]
pub(crate) enum Block {
    Document {
        children: Vec<Block>,
    },
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        spans: Vec<Span>,
    },
    List {
        ordered: bool,
        items: Vec<Block>,
    },
    ListItem {
        children: Vec<Span>,
    },
    CodeBlock {
        content: String,
    },
    ThematicBreak,
    BlockQuote {
        children: Vec<Block>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

/// Inline content within a styled block.
#[cfg(any(feature = "html", feature = "pdf"))]
pub(crate) enum Span {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
    Image { alt: String, url: String },
}
