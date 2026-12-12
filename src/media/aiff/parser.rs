use super::{Aiff, rate, value::bad};
use crate::api::ConvertError;
use crate::core::omni::value::OmniValue;

fn long(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes[..4].try_into().unwrap())
}
fn short(bytes: &[u8]) -> u16 {
    u16::from_be_bytes(bytes[..2].try_into().unwrap())
}

/// Reads a standard FORM/AIFF integer PCM file, honoring SSND offset and IFF padding.
pub fn parse_aiff(input: &[u8]) -> Result<Aiff<'_>, ConvertError> {
    if input.len() < 12 || &input[..4] != b"FORM" || &input[8..12] != b"AIFF" {
        return Err(bad("expected FORM/AIFF; AIFF-C is not supported"));
    }
    if usize::try_from(long(&input[4..8])).ok() != Some(input.len() - 8) {
        return Err(bad("FORM size does not match the input"));
    }
    let (mut common, mut sound) = (None, None);
    let mut tail = &input[12..];
    while !tail.is_empty() {
        let header = tail.get(..8).ok_or_else(|| bad("truncated chunk header"))?;
        let n = usize::try_from(long(&header[4..])).map_err(|_| bad("chunk too large"))?;
        let data = &tail[8..];
        let body = data.get(..n).ok_or_else(|| bad("truncated chunk"))?;
        let padded = n
            .checked_add(n & 1)
            .ok_or_else(|| bad("chunk size overflows"))?;
        tail = data
            .get(padded..)
            .ok_or_else(|| bad("missing chunk padding"))?;
        match &header[..4] {
            b"COMM" if common.is_none() => common = Some(body),
            b"SSND" if sound.is_none() => sound = Some(body),
            b"COMM" | b"SSND" => return Err(bad("duplicate audio chunk")),
            _ => {}
        }
    }
    let common = common
        .filter(|p| p.len() == 18)
        .ok_or_else(|| bad("invalid or missing COMM"))?;
    let frames = long(&common[2..6]);
    let samples = if let Some(ssnd) = sound {
        let fields = ssnd.get(..8).ok_or_else(|| bad("truncated SSND header"))?;
        let start = usize::try_from(long(fields))
            .ok()
            .and_then(|offset| offset.checked_add(8))
            .ok_or_else(|| bad("SSND offset exceeds address space"))?;
        ssnd.get(start..)
            .ok_or_else(|| bad("SSND offset exceeds chunk"))?
    } else if frames == 0 {
        &[][..]
    } else {
        return Err(bad("missing SSND"));
    };
    let decoded = Aiff {
        channels: short(common),
        sample_rate: rate::decode(&common[8..18])?,
        bits_per_sample: short(&common[6..8]),
        pcm: samples,
    };
    if decoded.frames()? != frames {
        return Err(bad("COMM frame count does not match SSND"));
    }
    Ok(decoded)
}

use super::write_aiff;

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    parse_aiff(input).map(|_| ())
}

pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let aiff = parse_aiff(input)?;
    Ok(vec![
        format!("sample_rate={}", aiff.sample_rate),
        format!("channels={}", aiff.channels),
        format!("bits_per_sample={}", aiff.bits_per_sample),
    ])
}

pub(crate) fn normalize(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    write_aiff(&parse_aiff(input)?)
}

pub(crate) fn text_error() -> ConvertError {
    bad("binary output requires convert")
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let audio = parse_aiff(input)?;
    let width = usize::from(audio.bits_per_sample / 8);
    let samples = audio
        .pcm
        .chunks_exact(width)
        .map(|bytes| {
            let value = match width {
                1 => i64::from(i8::from_be_bytes([bytes[0]])),
                2 => i64::from(i16::from_be_bytes([bytes[0], bytes[1]])),
                3 => i64::from(i32::from_be_bytes([
                    if bytes[0] & 0x80 != 0 { 0xff } else { 0 },
                    bytes[0],
                    bytes[1],
                    bytes[2],
                ])),
                _ => i64::from(i32::from_be_bytes(bytes.try_into().unwrap())),
            };
            OmniValue::Integer(value)
        })
        .collect();
    Ok(OmniValue::Map(vec![
        ("audio_format".into(), OmniValue::String("aiff-pcm".into())),
        (
            "sample_rate".into(),
            OmniValue::Integer(audio.sample_rate.into()),
        ),
        ("channels".into(), OmniValue::Integer(audio.channels.into())),
        (
            "bits_per_sample".into(),
            OmniValue::Integer(audio.bits_per_sample.into()),
        ),
        ("samples".into(), OmniValue::Array(samples)),
    ]))
}

#[cfg(feature = "wav")]
pub(crate) fn from_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let wave = crate::media::wave::parse_wav(input)?;
    if wave.channels > 2 {
        return Err(bad("WAVE conversion supports mono or stereo"));
    }
    let mut pcm = wave.pcm.to_vec();
    swap_pcm(&mut pcm, wave.bits_per_sample);
    write_aiff(&crate::media::aiff::Aiff {
        channels: wave.channels,
        sample_rate: wave.sample_rate,
        bits_per_sample: wave.bits_per_sample,
        pcm: &pcm,
    })
}

#[cfg(feature = "wav")]
pub(crate) fn to_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let aiff = parse_aiff(input)?;
    if aiff.channels > 2 {
        return Err(bad("WAVE conversion supports mono or stereo"));
    }
    let mut pcm = aiff.pcm.to_vec();
    swap_pcm(&mut pcm, aiff.bits_per_sample);
    crate::media::wave::write_wav(&crate::media::wave::Wave {
        channels: aiff.channels,
        sample_rate: aiff.sample_rate,
        bits_per_sample: aiff.bits_per_sample,
        pcm: &pcm,
    })
}

#[cfg(feature = "wav")]
fn swap_pcm(pcm: &mut [u8], depth: u16) {
    if depth == 8 {
        for byte in pcm {
            *byte ^= 0x80;
        }
    } else {
        for sample in pcm.chunks_exact_mut(usize::from(depth / 8)) {
            sample.reverse();
        }
    }
}
