use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.len() >= 2 && input[0] == 0xff && (input[1] & 0xf6) == 0xf0 {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid ADTS AAC stream"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
