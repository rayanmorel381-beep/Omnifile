use super::{decode, writer::encode_pixels};
use crate::core::omni::errors::ExchangeResult;

pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    decode(input)?;
    Ok(input.to_vec())
}

pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}

pub fn decode_rgba(input: &[u8]) -> ExchangeResult<(u32, u32, Vec<u8>)> {
    let image = decode(input)?;
    Ok((image.width, image.height, image.rgba))
}

pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> ExchangeResult<Vec<u8>> {
    encode_pixels(width, height, rgba)
}
