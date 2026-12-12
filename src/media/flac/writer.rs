use super::{
    FlacAudio,
    bits::{Writer, crc8, crc16},
    decode::MAX_SAMPLES,
    parser::bad,
    subframe::fits,
};
use crate::api::ConvertError;
use crate::core::omni::compression::compress::rle::constant;

const BLOCK: usize = 4096;

/// Writes a native FLAC stream using lossless constant or verbatim subframes.
/// It does not choose predictive compression or write an optional PCM MD5.
pub fn write_flac(audio: &FlacAudio) -> Result<Vec<u8>, ConvertError> {
    let channels = usize::from(audio.channels);
    let depth = audio.bits_per_sample;
    if !(1..=8).contains(&channels)
        || !(4..=32).contains(&depth)
        || !(1..=1_048_575).contains(&audio.sample_rate)
        || audio.samples.len() > MAX_SAMPLES
        || audio.samples.is_empty()
        || audio.samples.len() % channels != 0
        || audio.samples.iter().any(|&x| !fits(i64::from(x), depth))
    {
        return Err(bad("invalid PCM layout or sample range"));
    }
    let frames = audio.samples.len() / channels;
    let mut out = b"fLaC\x80\0\0\x22".to_vec();
    out.extend_from_slice(&(BLOCK as u16).to_be_bytes());
    out.extend_from_slice(&(BLOCK as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    let fields = (u64::from(audio.sample_rate) << 44)
        | (u64::from(audio.channels - 1) << 41)
        | (u64::from(depth - 1) << 36)
        | frames as u64;
    out.extend_from_slice(&fields.to_be_bytes());
    out.extend_from_slice(&[0; 16]);
    for (number, samples) in audio.samples.chunks(BLOCK * channels).enumerate() {
        let start = out.len();
        let count = samples.len() / channels;
        out.extend_from_slice(&[0xff, 0xf8, 0x70, (audio.channels - 1) << 4]);
        coded(number as u32, &mut out);
        out.extend_from_slice(&((count - 1) as u16).to_be_bytes());
        out.push(crc8(&out[start..]));
        {
            let mut writer = Writer::new(&mut out);
            for channel in 0..channels {
                let lane = samples[channel..].iter().step_by(channels).copied();
                if let Some(first) = constant(lane.clone()) {
                    writer.write(0, 8);
                    writer.write(first as u64, depth);
                } else {
                    writer.write(2, 8);
                    for sample in lane {
                        writer.write(sample as u64, depth);
                    }
                }
            }
        }
        let crc = crc16(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    Ok(out)
}

fn coded(value: u32, out: &mut Vec<u8>) {
    if value < 128 {
        out.push(value as u8);
        return;
    }
    let len = [2u32, 3, 4, 5, 6]
        .into_iter()
        .find(|len| value < (1u32 << (5 * len + 1)))
        .unwrap();
    let prefix = 0xffu8 << (8 - len);
    out.push(prefix | (value >> (6 * (len - 1))) as u8);
    for group in (0..len - 1).rev() {
        out.push(0x80 | ((value >> (6 * group)) & 0x3f) as u8);
    }
}

use super::decode::{MAX_JSON_SAMPLES, decode_flac};
use crate::core::omni::value::OmniValue;
pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let map = value.as_map().ok_or_else(|| bad("expected PCM object"))?;
    let field = |key| {
        map.iter()
            .find(|(name, _)| name == key)
            .map(|(_, v)| v)
            .ok_or_else(|| bad(key))
    };
    let number = |key| field(key)?.as_integer().ok_or_else(|| bad(key));
    if field("audio_format")?.as_str() != Some("flac-pcm") {
        return Err(bad("expected audio_format: flac-pcm"));
    }
    let mut samples = Vec::new();
    for block in field("samples")?
        .as_array()
        .ok_or_else(|| bad("expected sample blocks"))?
    {
        let block = block
            .as_array()
            .ok_or_else(|| bad("expected sample block"))?;
        if block.is_empty() || block.len() > 2048 || samples.len() + block.len() > MAX_JSON_SAMPLES
        {
            return Err(bad("invalid sample block size"));
        }
        for item in block {
            let sample = item
                .as_integer()
                .and_then(|v| i32::try_from(v).ok())
                .ok_or_else(|| bad("expected signed PCM sample"))?;
            samples.push(sample);
        }
    }
    write_flac(&FlacAudio {
        sample_rate: u32::try_from(number("sample_rate")?).map_err(|_| bad("sample_rate"))?,
        channels: u8::try_from(number("channels")?).map_err(|_| bad("channels"))?,
        bits_per_sample: u8::try_from(number("bits_per_sample")?)
            .map_err(|_| bad("bits_per_sample"))?,
        samples,
    })
}

pub(crate) fn text_error() -> ConvertError {
    bad("binary output requires format_bytes, write_file, or convert")
}

pub(crate) fn normalize(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    write_flac(&decode_flac(input)?)
}

#[cfg(feature = "wav")]
pub(crate) fn from_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let wave = crate::media::wave::parse_wav(input)?;
    let width = usize::from(wave.bits_per_sample / 8);
    if wave.channels > 2 || wave.pcm.len() / width > super::decode::MAX_SAMPLES {
        return Err(bad("WAVE conversion supports bounded mono or stereo PCM"));
    }
    let samples = wave
        .pcm
        .chunks_exact(width)
        .map(|chunk| {
            if width == 1 {
                return i32::from(chunk[0]) - 128;
            }
            let mut bytes = if chunk[width - 1] & 128 != 0 {
                [255; 4]
            } else {
                [0; 4]
            };
            bytes[..width].copy_from_slice(chunk);
            i32::from_le_bytes(bytes)
        })
        .collect();
    write_flac(&FlacAudio {
        sample_rate: wave.sample_rate,
        channels: wave.channels as u8,
        bits_per_sample: wave.bits_per_sample as u8,
        samples,
    })
}
