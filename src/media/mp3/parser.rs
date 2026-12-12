use super::{
    lexer::Header,
    value::{Frame, MAX_BYTES, MAX_FRAMES, Stream},
};
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) fn read(input: &[u8]) -> ExchangeResult<Stream<'_>> {
    if input.len() > MAX_BYTES {
        return Err(ExchangeError::Unsupported(
            "MP3 exceeds the 64 MiB input limit",
        ));
    }
    let id3v2_size = id3v2_length(input)?;
    let (prefix, mut audio) = input.split_at(id3v2_size);
    let id3v2 = (!prefix.is_empty()).then_some(prefix);
    let mut frames = Vec::new();
    while !audio.is_empty() && !is_id3v1(audio) {
        if frames.len() == MAX_FRAMES {
            return Err(ExchangeError::Unsupported(
                "MP3 exceeds the frame count limit",
            ));
        }
        let header = Header::read(audio)?;
        let frame = audio
            .get(..header.frame_size)
            .ok_or(ExchangeError::UnexpectedEof)?;
        frames.push(Frame {
            header,
            payload: &frame[4..],
        });
        audio = &audio[header.frame_size..];
    }
    if frames.is_empty() {
        return Err(ExchangeError::Invalid(
            "MP3 contains no MPEG Layer III frames",
        ));
    }
    Ok(Stream {
        id3v2,
        frames,
        id3v1: (!audio.is_empty()).then_some(audio),
    })
}

pub(super) fn id3v2_length(input: &[u8]) -> ExchangeResult<usize> {
    if !input.starts_with(b"ID3") {
        return Ok(0);
    }
    let header = input.get(..10).ok_or(ExchangeError::UnexpectedEof)?;
    let allowed_flags = match header[3] {
        2 => 0xc0,
        3 => 0xe0,
        4 => 0xf0,
        _ => return Err(ExchangeError::Unsupported("unknown ID3v2 version")),
    };
    if header[4] == 0xff || header[5] & !allowed_flags != 0 {
        return Err(ExchangeError::Invalid("invalid ID3v2 version or flags"));
    }
    let mut size = 0usize;
    for &byte in &header[6..10] {
        if byte & 0x80 != 0 {
            return Err(ExchangeError::Invalid("invalid synchsafe ID3v2 size"));
        }
        size = (size << 7) | usize::from(byte);
    }
    let body_end = 10 + size;
    // The v2.4 size excludes the ten-byte header and the optional footer.
    let with_footer = header[3] == 4 && header[5] & 0x10 != 0;
    let length = body_end + if with_footer { 10 } else { 0 };
    if length > input.len() {
        return Err(ExchangeError::UnexpectedEof);
    }
    if with_footer {
        let footer = &input[body_end..length];
        if &footer[..3] != b"3DI" || footer[3..] != header[3..] {
            return Err(ExchangeError::Invalid("mismatched ID3v2.4 footer"));
        }
    }
    Ok(length)
}

pub(super) fn is_id3v1(input: &[u8]) -> bool {
    input.len() == 128 && input.starts_with(b"TAG")
}
