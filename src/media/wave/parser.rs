use super::Wave;
use crate::api::ConvertError;

fn bad(reason: &str) -> ConvertError {
    ConvertError::parse(format!("WAV: {reason}"))
}

fn word(input: &[u8]) -> u16 {
    u16::from_le_bytes([input[0], input[1]])
}

fn dword(input: &[u8]) -> u32 {
    u32::from_le_bytes([input[0], input[1], input[2], input[3]])
}

/// Reads ordinary RIFF/WAVE integer PCM, ignoring ancillary chunks.
pub fn parse_wav(input: &[u8]) -> Result<Wave<'_>, ConvertError> {
    if input.len() < 12 || &input[..4] != b"RIFF" || &input[8..12] != b"WAVE" {
        return Err(bad("expected little-endian RIFF/WAVE"));
    }
    let declared = usize::try_from(dword(&input[4..8])).map_err(|_| bad("RIFF size overflows"))?;
    if declared != input.len() - 8 {
        return Err(bad("RIFF size does not match the input"));
    }
    let mut remaining = &input[12..];
    let (mut fmt, mut data) = (None, None);
    while !remaining.is_empty() {
        let header = remaining
            .get(..8)
            .ok_or_else(|| bad("truncated chunk header"))?;
        let len = usize::try_from(dword(&header[4..])).map_err(|_| bad("chunk size overflows"))?;
        let payload = &remaining[8..];
        let contents = payload.get(..len).ok_or_else(|| bad("truncated chunk"))?;
        let padded = len
            .checked_add(len % 2)
            .ok_or_else(|| bad("chunk padding overflows"))?;
        remaining = payload
            .get(padded..)
            .ok_or_else(|| bad("missing chunk padding"))?;
        match &header[..4] {
            b"fmt " if fmt.is_none() => fmt = Some(contents),
            b"data" if data.is_none() => data = Some(contents),
            b"fmt " | b"data" => return Err(bad("duplicate audio chunk")),
            _ => {}
        }
    }
    let fmt = fmt
        .filter(|x| x.len() >= 16)
        .ok_or_else(|| bad("missing or short fmt chunk"))?;
    if word(fmt) != 1 {
        return Err(bad("only integer PCM (format tag 1) is implemented"));
    }
    let pcm = data.ok_or_else(|| bad("missing data chunk"))?;
    let wave = Wave {
        channels: word(&fmt[2..]),
        sample_rate: dword(&fmt[4..]),
        bits_per_sample: word(&fmt[14..]),
        pcm,
    };
    let (align, rate) = wave.layout()?;
    if align != word(&fmt[12..]) || rate != dword(&fmt[8..]) {
        return Err(bad("invalid PCM block alignment or byte rate"));
    }
    Ok(wave)
}
