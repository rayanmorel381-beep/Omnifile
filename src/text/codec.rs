use crate::core::omni::{errors::ConvertError, value::OmniValue};
#[cfg(feature = "txt")]
use crate::core::omni::{parser::utf8_error, writter::compact_string};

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

#[cfg(feature = "txt")]
pub(crate) fn write(value: &OmniValue) -> Result<String, ConvertError> {
    match value {
        OmniValue::Table { .. } => crate::desktop::csv::writer::write_csv_omni(value),
        _ => Ok(compact_string(value)),
    }
}

#[cfg(not(feature = "txt"))]
pub(crate) fn write(_value: &OmniValue) -> Result<String, ConvertError> {
    Err(disabled())
}

#[cfg(not(feature = "txt"))]
fn disabled() -> ConvertError {
    ConvertError::parse("TXT support is disabled in this build (the \"txt\" feature is off)")
}
