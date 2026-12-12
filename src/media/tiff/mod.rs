use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.len() >= 4 && ((&input[..4] == b"II*\0") || (&input[..4] == b"MM\0*")) {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid TIFF signature"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
