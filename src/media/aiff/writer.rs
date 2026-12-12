use super::{Aiff, rate, value::bad};
use crate::api::ConvertError;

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
