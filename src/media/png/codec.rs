use super::{decode, writer::encode_pixels};
use crate::core::omni::errors::ExchangeResult;

/// Validates a complete PNG stream and returns its original bytes.
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    decode(input)?;
    Ok(input.to_vec())
}

/// Validates and writes existing PNG bytes without losing metadata or bit depth.
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}

/// Decodes PNG pixels into width, height and row-major RGBA8 bytes.
pub fn decode_rgba(input: &[u8]) -> ExchangeResult<(u32, u32, Vec<u8>)> {
    let image = decode(input)?;
    Ok((image.width, image.height, image.rgba))
}

/// Encodes row-major RGBA8 pixels as a PNG datastream.
pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> ExchangeResult<Vec<u8>> {
    encode_pixels(width, height, rgba)
}
