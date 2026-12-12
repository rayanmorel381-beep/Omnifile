use super::Wave;
use crate::api::ConvertError;

/// Writes canonical RIFF/WAVE while preserving every PCM byte.
pub fn write_wav(wave: &Wave<'_>) -> Result<Vec<u8>, ConvertError> {
    let (align, rate) = wave.layout()?;
    let len = u32::try_from(wave.pcm.len())
        .map_err(|_| ConvertError::structure("WAV: audio exceeds RIFF size limit"))?;
    let pad = len % 2;
    let size = len
        .checked_add(36 + pad)
        .ok_or_else(|| ConvertError::structure("WAV: audio exceeds RIFF size limit"))?;
    let capacity = usize::try_from(size)
        .ok()
        .and_then(|n| n.checked_add(8))
        .ok_or_else(|| ConvertError::structure("WAV: output size exceeds address space"))?;
    let mut out = Vec::new();
    out.try_reserve_exact(capacity)
        .map_err(|_| ConvertError::structure("WAV: cannot allocate output"))?;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&wave.channels.to_le_bytes());
    out.extend_from_slice(&wave.sample_rate.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&align.to_le_bytes());
    out.extend_from_slice(&wave.bits_per_sample.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(wave.pcm);
    if pad != 0 {
        out.push(0);
    }
    Ok(out)
}
