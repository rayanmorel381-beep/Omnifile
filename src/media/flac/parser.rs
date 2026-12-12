use super::FlacStreamInfo;
use crate::api::ConvertError;

pub(super) fn bad(reason: &str) -> ConvertError {
    ConvertError::parse(format!("FLAC: {reason}"))
}

/// Inspects the metadata of a native FLAC stream. It does not decode or validate frames.
pub fn inspect_flac(input: &[u8]) -> Result<FlacStreamInfo, ConvertError> {
    metadata(input).map(|(info, _)| info)
}

pub(super) fn metadata(input: &[u8]) -> Result<(FlacStreamInfo, &[u8]), ConvertError> {
    let mut bytes = input
        .strip_prefix(b"fLaC")
        .ok_or_else(|| bad("missing native signature"))?;
    let mut stream = None;
    loop {
        let hdr = bytes
            .get(..4)
            .ok_or_else(|| bad("truncated metadata header"))?;
        let ty = hdr[0] & 127;
        let size = (usize::from(hdr[1]) << 16) | (usize::from(hdr[2]) << 8) | usize::from(hdr[3]);
        let block = bytes
            .get(4..4 + size)
            .ok_or_else(|| bad("truncated metadata block"))?;
        match (stream.is_none(), ty) {
            (true, 0) => stream = Some(stream_info(block)?),
            (true, _) => return Err(bad("STREAMINFO must be the first block")),
            (false, 0) => return Err(bad("duplicate STREAMINFO")),
            (_, 127) => return Err(bad("forbidden metadata block type")),
            _ => {}
        }
        bytes = &bytes[4 + size..];
        if hdr[0] & 128 != 0 {
            return stream
                .map(|info| (info, bytes))
                .ok_or_else(|| bad("missing STREAMINFO"));
        }
    }
}

fn stream_info(bytes: &[u8]) -> Result<FlacStreamInfo, ConvertError> {
    if bytes.len() != 34 {
        return Err(bad("STREAMINFO must be 34 bytes"));
    }
    let min_block_size = u16::from_be_bytes([bytes[0], bytes[1]]);
    let max_block_size = u16::from_be_bytes([bytes[2], bytes[3]]);
    if min_block_size < 16 || max_block_size < min_block_size {
        return Err(bad("invalid STREAMINFO block sizes"));
    }
    let packed = u64::from_be_bytes(bytes[10..18].try_into().unwrap());
    let sample_rate = (packed >> 44) as u32;
    let channels = ((packed >> 41) & 7) as u8 + 1;
    let bits_per_sample = ((packed >> 36) & 31) as u8 + 1;
    if bits_per_sample < 4 {
        return Err(bad("invalid bits per sample"));
    }
    let count = packed & ((1 << 36) - 1);
    Ok(FlacStreamInfo {
        sample_rate,
        channels,
        bits_per_sample,
        samples_per_channel: (count != 0).then_some(count),
        min_block_size,
        max_block_size,
    })
}
