use super::{parser, writer};
use crate::core::omni::errors::ExchangeResult;

/// Validates MPEG Layer III frame structure and reconstructs the compressed stream.
/// This validates the frame layout, not the compressed audio or CRC.
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    writer::write(&parser::read(input)?)
}

/// Reconstructs structurally valid MPEG Layer III frames and supported boundary tags.
/// This does not encode PCM audio.
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    writer::write(&parser::read(input)?)
}
