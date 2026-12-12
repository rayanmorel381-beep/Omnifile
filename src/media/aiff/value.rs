use crate::api::ConvertError;

/// Borrowed, signed, big-endian integer PCM in interleaved channel order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aiff<'a> {
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub pcm: &'a [u8],
}

impl Aiff<'_> {
    pub(super) fn frames(&self) -> Result<u32, ConvertError> {
        if self.channels == 0
            || self.sample_rate == 0
            || !matches!(self.bits_per_sample, 8 | 16 | 24 | 32)
        {
            return Err(bad(
                "expected 8/16/24/32-bit integer PCM with nonzero rate and channel count",
            ));
        }
        let block = usize::from(self.channels) * usize::from(self.bits_per_sample / 8);
        if self.pcm.len() % block != 0 {
            return Err(bad("incomplete sample frame"));
        }
        u32::try_from(self.pcm.len() / block).map_err(|_| bad("too many sample frames"))
    }
}

pub(super) fn bad(message: &str) -> ConvertError {
    ConvertError::structure(format!("AIFF: {message}"))
}
