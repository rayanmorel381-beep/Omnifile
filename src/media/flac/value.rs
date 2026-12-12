/// Information declared by the STREAMINFO block of a native FLAC stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlacStreamInfo {
    pub sample_rate: u32,
    pub channels: u8,
    pub bits_per_sample: u8,
    /// Number of samples per channel, if declared.
    pub samples_per_channel: Option<u64>,
    pub min_block_size: u16,
    pub max_block_size: u16,
}

/// Signed interleaved PCM, with the original audio configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlacAudio {
    pub sample_rate: u32,
    pub channels: u8,
    pub bits_per_sample: u8,
    pub samples: Vec<i32>,
}
