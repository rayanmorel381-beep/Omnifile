use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    let s = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if s.contains("<svg") {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("missing SVG root"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
