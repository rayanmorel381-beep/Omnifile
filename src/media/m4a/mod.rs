use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.len() >= 12 && &input[4..8] == b"ftyp" {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid M4A container"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
