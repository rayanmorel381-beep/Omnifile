#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlacStreamInfo {
    pub sample_rate: u32,
    pub channels: u8,
    pub bits_per_sample: u8,
    pub samples_per_channel: Option<u64>,
    pub min_block_size: u16,
    pub max_block_size: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlacAudio {
    pub sample_rate: u32,
    pub channels: u8,
    pub bits_per_sample: u8,
    pub samples: Vec<i32>,
}
