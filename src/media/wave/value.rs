use crate::api::ConvertError;

/// Borrowed, interleaved integer PCM samples from a little-endian RIFF/WAVE file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wave<'a> {
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub pcm: &'a [u8],
}

impl Wave<'_> {
    pub(super) fn layout(&self) -> Result<(u16, u32), ConvertError> {
        if self.channels == 0 || self.sample_rate == 0 {
            return Err(ConvertError::structure(
                "WAV: channel count and sample rate must be nonzero",
            ));
        }
        if !matches!(self.bits_per_sample, 8 | 16 | 24 | 32) {
            return Err(ConvertError::structure(
                "WAV: expected 8, 16, 24 or 32-bit integer PCM",
            ));
        }
        let align = self
            .channels
            .checked_mul(self.bits_per_sample / 8)
            .ok_or_else(|| ConvertError::structure("WAV: block alignment overflows"))?;
        let rate = self
            .sample_rate
            .checked_mul(u32::from(align))
            .ok_or_else(|| ConvertError::structure("WAV: byte rate overflows"))?;
        if self.pcm.len() % usize::from(align) != 0 {
            return Err(ConvertError::structure("WAV: incomplete PCM frame"));
        }
        Ok((align, rate))
    }
}
