use super::parse_wav;
use crate::core::omni::errors::ConvertError;

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    parse_wav(input).map(|_| ())
}

use crate::core::omni::value::OmniValue;

use super::{Wave, write_wav};

const MAX_PCM: usize = 8 * 1024 * 1024;
const CHUNK: usize = 4096;

pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError> {
    {
        let wave = parse_wav(input)?;
        if wave.pcm.len() > MAX_PCM {
            return Err(bad("JSON representation is limited to 8 MiB of PCM"));
        }
        let integer = |key: &str, value: i64| (key.to_owned(), OmniValue::Integer(value));
        Ok(OmniValue::Map(vec![
            (
                "audio_format".into(),
                OmniValue::String("riff-wave-pcm".into()),
            ),
            integer("channels", wave.channels.into()),
            integer("sample_rate", wave.sample_rate.into()),
            integer("bits_per_sample", wave.bits_per_sample.into()),
            (
                "pcm_hex".into(),
                OmniValue::Array(
                    wave.pcm
                        .chunks(CHUNK)
                        .map(|bytes| OmniValue::String(encode_hex(bytes)))
                        .collect(),
                ),
            ),
        ]))
    }
}

pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    {
        let fields = value.as_map().ok_or_else(|| bad("expected PCM object"))?;
        let get = |key: &str| {
            fields
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
                .ok_or_else(|| bad(key))
        };
        let number = |key: &str| get(key)?.as_integer().ok_or_else(|| bad(key));
        if get("audio_format")?.as_str() != Some("riff-wave-pcm") {
            return Err(bad("expected audio_format: riff-wave-pcm"));
        }
        let channels = u16::try_from(number("channels")?).map_err(|_| bad("channels"))?;
        let sample_rate = u32::try_from(number("sample_rate")?).map_err(|_| bad("sample_rate"))?;
        let bits_per_sample =
            u16::try_from(number("bits_per_sample")?).map_err(|_| bad("bits_per_sample"))?;
        let blocks = get("pcm_hex")?.as_array().ok_or_else(|| bad("pcm_hex"))?;
        let mut pcm = Vec::new();
        for block in blocks {
            let raw = block
                .as_str()
                .ok_or_else(|| bad("pcm_hex block must be a string"))?;
            if raw.is_empty()
                || raw.len() > 2 * CHUNK
                || raw.len() % 2 != 0
                || pcm.len() + raw.len() / 2 > MAX_PCM
            {
                return Err(bad("invalid PCM block size"));
            }
            for b in raw.as_bytes().chunks_exact(2) {
                let hi = hex(b[0]).ok_or_else(|| bad("invalid hexadecimal PCM"))?;
                let lo = hex(b[1]).ok_or_else(|| bad("invalid hexadecimal PCM"))?;
                pcm.push(hi << 4 | lo);
            }
        }
        write_wav(&Wave {
            channels,
            sample_rate,
            bits_per_sample,
            pcm: &pcm,
        })
    }
}

fn bad(message: &str) -> ConvertError {
    ConvertError::structure(format!("WAV: {message}"))
}

pub(crate) fn text_error() -> ConvertError {
    bad("binary output requires format_bytes, write_file, or convert")
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(char::from(HEX[usize::from(byte >> 4)]));
        out.push(char::from(HEX[usize::from(byte & 15)]));
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
