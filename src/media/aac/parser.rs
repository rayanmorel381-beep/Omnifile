use super::value::*;
use crate::{
    api::{ConvertError, OmniValue as V},
    media::packet_data::{hex, object},
};

pub(super) fn header(input: &[u8]) -> Result<([u8; 7], u32, u8, usize), ConvertError> {
    let h: [u8; 7] = input
        .get(..7)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| bad("truncated ADTS header"))?;
    if h[0] != 0xff || h[1] & 0xf6 != 0xf0 {
        return Err(bad("invalid ADTS sync word or layer"));
    }
    if h[1] & 1 == 0 || h[6] & 3 != 0 {
        return Err(bad(
            "CRC and multiple raw data blocks are outside this ADTS profile",
        ));
    }
    let frequency = usize::from((h[2] >> 2) & 15);
    let sample_rate = *RATES
        .get(frequency)
        .ok_or_else(|| bad("invalid sampling-frequency index"))?;
    let channels = (h[2] & 1) << 2 | h[3] >> 6;
    if channels == 0 {
        return Err(bad("in-band program configuration is not supported"));
    }
    let size = (usize::from(h[3] & 3) << 11) | (usize::from(h[4]) << 3) | usize::from(h[5] >> 5);
    if size <= 7 {
        return Err(bad("empty ADTS frame"));
    }
    Ok((h, sample_rate, channels, size))
}

fn scan(mut input: &[u8], mut visit: impl FnMut(Frame<'_>)) -> Result<(), ConvertError> {
    if input.is_empty() || input.len() > MAX_STREAM {
        return Err(bad("empty or oversized ADTS stream"));
    }
    let mut count = 0;
    while !input.is_empty() {
        count += 1;
        if count > MAX_FRAMES {
            return Err(bad("too many ADTS frames"));
        }
        let (header, sample_rate, channel_config, size) = header(input)?;
        let payload = input
            .get(7..size)
            .ok_or_else(|| bad("truncated ADTS payload"))?;
        visit(Frame {
            header,
            sample_rate,
            channel_config,
            payload,
        });
        input = &input[size..];
    }
    Ok(())
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    scan(input, |_| ())
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError> {
    let mut frames = Vec::new();
    scan(input, |f| {
        frames.push(object([
            ("header_hex", V::String(hex(&f.header))),
            ("payload_hex", V::String(hex(f.payload))),
            ("sample_rate_hz", V::Integer(i64::from(f.sample_rate))),
            (
                "channel_configuration",
                V::Integer(i64::from(f.channel_config)),
            ),
            (
                "audio_object_type",
                V::Integer(i64::from((f.header[2] >> 6) + 1)),
            ),
        ]))
    })?;
    Ok(object([
        ("representation", V::String(REPRESENTATION.into())),
        ("frames", V::Array(frames)),
    ]))
}
