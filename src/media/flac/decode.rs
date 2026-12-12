use super::{
    FlacAudio,
    bits::{Reader, crc16},
    header::header,
    parser::{bad, metadata},
    subframe::{fits, subframe},
};
use crate::api::ConvertError;

pub(crate) const MAX_SAMPLES: usize = 16 * 1024 * 1024;

/// Decodes a native, fixed-configuration FLAC stream into signed interleaved PCM.
pub fn decode_flac(input: &[u8]) -> Result<FlacAudio, ConvertError> {
    if input.len() > 128 * 1024 * 1024 {
        return Err(bad("input exceeds 128 MiB"));
    }
    let (info, mut bytes) = metadata(input)?;
    if info.sample_rate == 0 || info.sample_rate > 1_048_575 {
        return Err(bad("invalid audio sample rate"));
    }
    let channels = usize::from(info.channels);
    let mut samples = Vec::new();
    let mut frame_index = 0u64;
    let mut strategy = None;
    while !bytes.is_empty() {
        let h = header(bytes, info)?;
        if *strategy.get_or_insert(h.variable) != h.variable {
            return Err(bad("blocking strategy changed"));
        }
        let expected = if h.variable {
            (samples.len() / channels) as u64
        } else {
            frame_index
        };
        if h.number != expected || samples.len() + h.block * channels > MAX_SAMPLES {
            return Err(bad("noncontiguous frame number or PCM limit exceeded"));
        }
        let mut bit = Reader::new(&bytes[h.bytes..]);
        let mut planar = Vec::with_capacity(channels);
        for c in 0..channels {
            let side = matches!((h.assignment, c), (8 | 10, 1) | (9, 0));
            planar.push(subframe(
                &mut bit,
                h.block,
                info.bits_per_sample + u8::from(side),
            )?);
        }
        let end = h.bytes + bit.finish()?;
        let checksum = bytes
            .get(end..end + 2)
            .ok_or_else(|| bad("missing frame CRC-16"))?;
        if crc16(&bytes[..end]) != u16::from_be_bytes(checksum.try_into().unwrap()) {
            return Err(bad("frame CRC-16 mismatch"));
        }
        bytes = &bytes[end + 2..];
        samples
            .try_reserve(h.block * channels)
            .map_err(|_| bad("cannot allocate samples"))?;
        for i in 0..h.block {
            if h.assignment < 8 {
                samples.extend(planar.iter().map(|channel| channel[i] as i32));
            } else {
                let (a, b) = (planar[0][i], planar[1][i]);
                let (left, right) = match h.assignment {
                    8 => (a, a - b),
                    9 => (a + b, b),
                    _ => {
                        let mid = (a << 1) | (b & 1);
                        ((mid + b) >> 1, (mid - b) >> 1)
                    }
                };
                if !fits(left, info.bits_per_sample) || !fits(right, info.bits_per_sample) {
                    return Err(bad("stereo reconstruction exceeds bit depth"));
                }
                samples.extend([left as i32, right as i32]);
            }
        }
        frame_index += 1;
    }
    if info
        .samples_per_channel
        .is_some_and(|n| n != (samples.len() / channels) as u64)
    {
        return Err(bad("decoded length differs from STREAMINFO"));
    }
    Ok(FlacAudio {
        sample_rate: info.sample_rate,
        channels: info.channels,
        bits_per_sample: info.bits_per_sample,
        samples,
    })
}

use crate::core::omni::value::OmniValue;

pub(super) const MAX_JSON_SAMPLES: usize = 96_000;
pub(crate) fn validate_omni(input: &[u8]) -> Result<(), ConvertError> {
    decode_flac(input).map(|_| ())
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let audio = decode_flac(input)?;
    if audio.samples.len() > MAX_JSON_SAMPLES {
        return Err(bad(
            "JSON export limit exceeded; use decode_flac or WAV output",
        ));
    }
    let number = |name: &str, value: i64| (name.to_owned(), OmniValue::Integer(value));
    let samples = audio
        .samples
        .chunks(2048)
        .map(|block| {
            OmniValue::Array(
                block
                    .iter()
                    .map(|&v| OmniValue::Integer(v.into()))
                    .collect(),
            )
        })
        .collect();
    Ok(OmniValue::Map(vec![
        ("audio_format".into(), OmniValue::String("flac-pcm".into())),
        number("sample_rate", audio.sample_rate.into()),
        number("channels", audio.channels.into()),
        number("bits_per_sample", audio.bits_per_sample.into()),
        ("samples".into(), OmniValue::Array(samples)),
    ]))
}

#[cfg(feature = "wav")]
pub(crate) fn to_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let audio = decode_flac(input)?;
    if audio.channels > 2 || !matches!(audio.bits_per_sample, 8 | 16 | 24 | 32) {
        return Err(bad(
            "WAVE conversion requires mono or stereo 8/16/24/32-bit PCM",
        ));
    }
    let width = usize::from(audio.bits_per_sample / 8);
    let mut pcm = Vec::with_capacity(audio.samples.len() * width);
    for sample in audio.samples {
        if width == 1 {
            pcm.push((sample + 128) as u8);
        } else {
            pcm.extend_from_slice(&sample.to_le_bytes()[..width]);
        }
    }
    crate::media::wave::write_wav(&crate::media::wave::Wave {
        channels: audio.channels.into(),
        sample_rate: audio.sample_rate,
        bits_per_sample: audio.bits_per_sample.into(),
        pcm: &pcm,
    })
}
