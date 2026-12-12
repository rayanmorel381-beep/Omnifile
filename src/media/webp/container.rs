use crate::core::omni::errors::{ExchangeError, ExchangeResult};

const MAX_PIXELS: usize = 16 * 1024 * 1024;

pub(super) fn pixel_count(width: usize, height: usize) -> ExchangeResult<usize> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(ExchangeError::Invalid("invalid WebP dimensions"));
    }
    let count = width * height;
    if count > MAX_PIXELS {
        return Err(ExchangeError::Unsupported(
            "WebP image exceeds the 16 Mi-pixel limit",
        ));
    }
    Ok(count)
}

pub(super) fn payload(input: &[u8]) -> ExchangeResult<&[u8]> {
    if input.len() < 12 || &input[..4] != b"RIFF" || &input[8..12] != b"WEBP" {
        return Err(ExchangeError::Invalid("invalid WebP RIFF header"));
    }
    let riff_size = u32::from_le_bytes(input[4..8].try_into().unwrap()) as usize;
    let end = riff_size
        .checked_add(8)
        .filter(|&n| n <= input.len() && n >= 12)
        .ok_or(ExchangeError::UnexpectedEof)?;
    let mut offset = 12;
    let mut lossless = None;
    while offset < end {
        let header = input
            .get(offset..end)
            .and_then(|b| b.get(..8))
            .ok_or(ExchangeError::UnexpectedEof)?;
        let size = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        let start = offset + 8;
        let stop = start
            .checked_add(size)
            .filter(|&n| n <= end)
            .ok_or(ExchangeError::UnexpectedEof)?;
        offset = stop
            .checked_add(size & 1)
            .filter(|&n| n <= end)
            .ok_or(ExchangeError::UnexpectedEof)?;
        match &header[..4] {
            b"VP8 " | b"ANIM" | b"ANMF" => {
                return Err(ExchangeError::Unsupported(
                    "only static lossless VP8L WebP is supported",
                ));
            }
            b"VP8L" if lossless.is_some() => {
                return Err(ExchangeError::Invalid("multiple WebP VP8L image chunks"));
            }
            b"VP8L" => lossless = Some(&input[start..stop]),
            _ => {}
        }
    }
    lossless.ok_or(ExchangeError::Invalid("missing WebP VP8L chunk"))
}

pub(super) fn wrap(lossless: &[u8]) -> Vec<u8> {
    let len = lossless.len();
    let padding = len & 1;
    let mut output = Vec::with_capacity(20 + len + padding);
    output.extend_from_slice(b"RIFF");
    output.extend_from_slice(&((12 + len + padding) as u32).to_le_bytes());
    output.extend_from_slice(b"WEBPVP8L");
    output.extend_from_slice(&(len as u32).to_le_bytes());
    output.extend_from_slice(lossless);
    if padding != 0 {
        output.push(0);
    }
    output
}
