use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.starts_with(b"OggS") {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid Ogg container"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
