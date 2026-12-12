use super::value::{MAX_BYTES, Stream};
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) fn write(document: &Stream<'_>) -> ExchangeResult<Vec<u8>> {
    let count = document.id3v2.map_or(0, <[u8]>::len) + document.id3v1.map_or(0, <[u8]>::len);
    let size = document
        .frames
        .iter()
        .try_fold(count, |size, frame| {
            size.checked_add(frame.header.frame_size)
        })
        .filter(|&size| size <= MAX_BYTES)
        .ok_or(ExchangeError::Unsupported(
            "MP3 exceeds the 64 MiB output limit",
        ))?;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(document.id3v2.unwrap_or_default());
    for frame in &document.frames {
        out.extend_from_slice(&frame.header.raw);
        out.extend_from_slice(frame.payload);
    }
    out.extend_from_slice(document.id3v1.unwrap_or_default());
    Ok(out)
}
