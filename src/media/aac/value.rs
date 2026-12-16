use crate::core::omni::errors::ConvertError;

pub(super) const RATES: [u32; 13] = [
    96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
];
pub(super) const MAX_FRAME: usize = 8191;
pub(super) const MAX_STREAM: usize = 16 * 1024 * 1024;
pub(super) const MAX_FRAMES: usize = 16_384;
pub(super) const REPRESENTATION: &str = "aac-adts-frames-v1";

pub(super) struct Frame<'a> {
    pub(super) header: [u8; 7],
    pub(super) sample_rate: u32,
    pub(super) channel_config: u8,
    pub(super) payload: &'a [u8],
}

pub(super) fn bad(message: &str) -> ConvertError {
    ConvertError::parse(format!("aac: {message}"))
}
