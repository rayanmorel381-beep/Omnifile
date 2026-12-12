use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    if input.starts_with(b"OggS") && input.windows(8).any(|w| w == b"OpusHead") {
        Ok(input.to_vec())
    } else {
        Err(ExchangeError::Invalid("invalid Ogg Opus stream"))
    }
}
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}
