use crate::api::{ConvertError, OmniValue};

pub(super) const MIME: &str = "application/vnd.oasis.opendocument.spreadsheet";
pub(super) const XML_LIMIT: usize = 16 * 1024 * 1024;
pub(super) const MAX_SHEETS: usize = 256;
pub(super) const MAX_ROWS: usize = 1_048_576;
pub(super) const MAX_COLUMNS: usize = 16_384;
pub(super) const MAX_CELLS: usize = 250_000;
pub(super) const MAX_CELL_TEXT: usize = 128 * 1024;
pub(super) const MAX_EXPANDED_TEXT: usize = 16 * 1024 * 1024;

pub(super) fn bad(message: impl std::fmt::Display) -> ConvertError {
    ConvertError::structure(format!("ODS: {message}"))
}

pub(super) fn field<'a>(value: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
    value
        .as_map()?
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
}

pub(super) fn field_pair(name: &str, value: OmniValue) -> (String, OmniValue) {
    (name.to_owned(), value)
}

pub(super) fn text(value: impl Into<String>) -> OmniValue {
    OmniValue::String(value.into())
}

pub(super) fn text_size(value: &OmniValue) -> usize {
    match value {
        OmniValue::String(s) => s.len(),
        OmniValue::Map(fields) => fields.iter().map(|(_, v)| text_size(v)).sum(),
        _ => 0,
    }
}

pub(super) fn worksheet_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 255 && !s.chars().any(char::is_control)
}
