#[cfg(feature = "txt")]
use crate::core::omni::errors::utf8_error;
#[cfg(feature = "txt")]
use crate::core::omni::{errors::ConvertError, value::OmniValue};

#[cfg(feature = "txt")]
fn decode(input: &[u8]) -> Result<&str, ConvertError> {
    std::str::from_utf8(input).map_err(|error| utf8_error(crate::api::Format::Txt, input, error))
}

#[cfg(feature = "txt")]
pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError> {
    decode(input).map(|text| OmniValue::String(text.to_owned()))
}

#[cfg(feature = "txt")]
pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    decode(input).map(|_| ())
}

#[cfg(feature = "txt")]
pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    validate(input).map(|_| vec!["text".to_owned()])
}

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
    Code {
        content: String,
    },
    ThematicBreak,
    Quote {
        children: Vec<Block>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

#[cfg(any(feature = "html", feature = "pdf"))]
pub(crate) enum Span {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
    Image { alt: String, url: String },
}
