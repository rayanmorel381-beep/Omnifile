use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid WebM/EBML header"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
