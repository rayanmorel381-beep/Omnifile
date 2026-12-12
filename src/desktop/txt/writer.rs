#[cfg(not(feature = "txt"))]
use super::parser::disabled;
#[cfg(feature = "txt")]
use crate::core::omni::renderer::compact_string;
use crate::core::omni::{errors::ConvertError, value::OmniValue};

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
