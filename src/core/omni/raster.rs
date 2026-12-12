//! Shared two-dimensional image pixels, independent of the file codec.

use super::errors::{ExchangeError, ExchangeResult};

/// An 8-bit RGBA image with tightly packed, row-major pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Raster {
    pub fn byte_len(width: u32, height: u32) -> ExchangeResult<usize> {
        let count = width
            .checked_mul(height)
            .filter(|&n| (1..=16_777_216).contains(&n))
            .ok_or(ExchangeError::Invalid(
                "invalid or oversized raster dimensions",
            ))?;
        Ok(count as usize * 4)
    }

    pub fn validate(&self) -> ExchangeResult<()> {
        if Self::byte_len(self.width, self.height)? != self.rgba.len() {
            return Err(ExchangeError::Invalid(
                "RGBA payload does not match image dimensions",
            ));
        }
        Ok(())
    }
}

use super::{
    errors::ConvertError,
    parser::Format,
    value::{OmniValue, field},
};

const JSON_PIXEL_BYTES: usize = 2 * 1024 * 1024;
const CHUNK: usize = 2048;

pub(super) fn handles(format: Format) -> bool {
    match format {
        Format::Png => cfg!(feature = "png"),
        Format::Jpeg => cfg!(feature = "jpeg"),
        Format::Webp => cfg!(feature = "webp"),
        _ => false,
    }
}

/// Decodes a supported raster file to straight RGBA pixels.
pub fn decode_image(format: Format, input: &[u8]) -> Result<Raster, ConvertError> {
    let image = match format {
        #[cfg(feature = "png")]
        Format::Png => crate::media::png::decode(input),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => crate::media::jpeg::decode(input),
        #[cfg(feature = "webp")]
        Format::Webp => crate::media::webp::decode(input),
        _ => return Err(super::format::unavailable(format, "image read")),
    }
    .map_err(|error| ConvertError::parse(error.to_string()))?;
    image
        .validate()
        .map_err(|error| ConvertError::structure(error.to_string()))?;
    Ok(image)
}

/// Encodes straight RGBA pixels using the selected native codec.
pub fn encode_image(format: Format, image: &Raster) -> Result<Vec<u8>, ConvertError> {
    image
        .validate()
        .map_err(|error| ConvertError::structure(error.to_string()))?;
    match format {
        #[cfg(feature = "png")]
        Format::Png => crate::media::png::encode(image),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => crate::media::jpeg::encode(image),
        #[cfg(feature = "webp")]
        Format::Webp => crate::media::webp::encode(image),
        _ => return Err(super::format::unavailable(format, "image write")),
    }
    .map_err(|error| ConvertError::structure(error.to_string()))
}

pub(super) fn to_value(image: Raster) -> Result<OmniValue, ConvertError> {
    if image.rgba.len() > JSON_PIXEL_BYTES {
        return Err(ConvertError::structure(
            "image JSON exceeds the 2 MiB pixel limit; use the raster API",
        ));
    }
    const HEX: &[u8] = b"0123456789abcdef";
    let parts = image
        .rgba
        .chunks(CHUNK)
        .map(|slice| {
            let mut string = String::with_capacity(slice.len() * 2);
            for &b in slice {
                string.push(HEX[usize::from(b >> 4)] as char);
                string.push(HEX[usize::from(b & 15)] as char);
            }
            OmniValue::String(string)
        })
        .collect();
    Ok(OmniValue::Map(vec![
        ("width".into(), OmniValue::Integer(i64::from(image.width))),
        ("height".into(), OmniValue::Integer(i64::from(image.height))),
        ("rgba_hex".into(), OmniValue::Array(parts)),
    ]))
}

pub(super) fn from_value(value: &OmniValue) -> Result<Raster, ConvertError> {
    let dimension = |key| {
        field(value, key)
            .and_then(OmniValue::as_integer)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| ConvertError::structure("invalid image dimension"))
    };
    let (width, height) = (dimension("width")?, dimension("height")?);
    let expected = Raster::byte_len(width, height)
        .map_err(|error| ConvertError::structure(error.to_string()))?;
    if expected > JSON_PIXEL_BYTES {
        return Err(ConvertError::structure(
            "image JSON exceeds the 2 MiB pixel limit",
        ));
    }
    let parts = field(value, "rgba_hex")
        .and_then(OmniValue::as_array)
        .ok_or_else(|| ConvertError::structure("expected rgba_hex array"))?;
    let mut rgba = Vec::new();
    for block in parts {
        let text = block
            .as_str()
            .ok_or_else(|| ConvertError::structure("RGBA block must be hex text"))?;
        if text.is_empty()
            || text.len() > CHUNK * 2
            || text.len() % 2 != 0
            || rgba.len() + text.len() / 2 > expected
        {
            return Err(ConvertError::structure("invalid RGBA hex block size"));
        }
        for bytes in text.as_bytes().chunks_exact(2) {
            let code = |i: usize| {
                char::from(bytes[i])
                    .to_digit(16)
                    .map(|v| v as u8)
                    .ok_or_else(|| ConvertError::structure("invalid RGBA hex character"))
            };
            rgba.push((code(0)? << 4) | code(1)?);
        }
    }
    let image = Raster {
        width,
        height,
        rgba,
    };
    image
        .validate()
        .map_err(|error| ConvertError::structure(error.to_string()))?;
    Ok(image)
}
