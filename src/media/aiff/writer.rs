use super::{Aiff, rate, value::bad};
use crate::api::ConvertError;
use crate::core::omni::{errors::ConvertError as OmniError, value::OmniValue};

pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, OmniError> {
    let field = |name: &str| {
        value.as_map().and_then(|entries| {
            entries
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value)
        })
    };
    let channels = u16::try_from(
        field("channels")
            .and_then(OmniValue::as_integer)
            .ok_or_else(|| OmniError::structure("AIFF requires channels"))?,
    )
    .map_err(|_| OmniError::structure("invalid AIFF channels"))?;
    let sample_rate = u32::try_from(
        field("sample_rate")
            .and_then(OmniValue::as_integer)
            .ok_or_else(|| OmniError::structure("AIFF requires sample_rate"))?,
    )
    .map_err(|_| OmniError::structure("invalid AIFF sample rate"))?;
    let bits = u16::try_from(
        field("bits_per_sample")
            .and_then(OmniValue::as_integer)
            .ok_or_else(|| OmniError::structure("AIFF requires bit depth"))?,
    )
    .map_err(|_| OmniError::structure("invalid AIFF bit depth"))?;
    let width = usize::from(bits / 8);
    if !matches!(bits, 8 | 16 | 24 | 32) {
        return Err(OmniError::structure("AIFF supports 8/16/24/32-bit PCM"));
    }
    let samples = field("samples")
        .and_then(OmniValue::as_array)
        .ok_or_else(|| OmniError::structure("AIFF requires samples"))?;
    let mut pcm = Vec::with_capacity(samples.len() * width);
    for sample in samples {
        let bytes = sample
            .as_integer()
            .ok_or_else(|| OmniError::structure("AIFF samples must be integers"))?
            .to_be_bytes();
        pcm.extend_from_slice(&bytes[8 - width..]);
    }
    write_aiff(&Aiff {
        channels,
        sample_rate,
        bits_per_sample: bits,
        pcm: &pcm,
    })
    .map_err(|e| OmniError::parse(e.to_string()))
}

/// Writes canonical FORM/AIFF, preserving all sample bytes but no ancillary metadata.
pub fn write_aiff(audio: &Aiff<'_>) -> Result<Vec<u8>, ConvertError> {
    let frames = audio.frames()?;
    let pcm =
        u32::try_from(audio.pcm.len()).map_err(|_| bad("PCM already exceeds IFF size limit"))?;
    let pad = pcm & 1;
    let size = pcm
        .checked_add(46 + pad)
        .ok_or_else(|| bad("FORM size overflows"))?;
    let capacity = usize::try_from(size)
        .ok()
        .and_then(|n| n.checked_add(8))
        .ok_or_else(|| bad("output exceeds address space"))?;
    let mut out = Vec::new();
    out.try_reserve_exact(capacity)
        .map_err(|_| bad("cannot allocate output"))?;
    out.extend_from_slice(b"FORM");
    out.extend_from_slice(&size.to_be_bytes());
    out.extend_from_slice(b"AIFFCOMM");
    out.extend_from_slice(&18u32.to_be_bytes());
    out.extend_from_slice(&audio.channels.to_be_bytes());
    out.extend_from_slice(&frames.to_be_bytes());
    out.extend_from_slice(&audio.bits_per_sample.to_be_bytes());
    out.extend_from_slice(&rate::encode(audio.sample_rate));
    out.extend_from_slice(b"SSND");
    out.extend_from_slice(&(pcm + 8).to_be_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(audio.pcm);
    if pad != 0 {
        out.push(0);
    }
    Ok(out)
}
