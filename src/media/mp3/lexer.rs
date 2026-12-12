use crate::core::omni::errors::{ExchangeError, ExchangeResult};

const MPEG1_BITRATES: [usize; 16] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];
const MPEG2_BITRATES: [usize; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Header {
    pub(super) raw: [u8; 4],
    pub(super) version: &'static str,
    pub(super) bitrate_kbps: usize,
    pub(super) sample_rate_hz: usize,
    pub(super) samples_per_frame: usize,
    pub(super) channels: usize,
    pub(super) mode: &'static str,
    pub(super) frame_size: usize,
    pub(super) crc_size: usize,
    pub(super) side_info_size: usize,
}

impl Header {
    // Layer III has half as many samples per frame at lower sample rates.
    // Header arithmetic cross-checked against FFmpeg's mpegaudiodecheader.c.
    pub(super) fn read(input: &[u8]) -> ExchangeResult<Self> {
        let raw: [u8; 4] = input
            .get(..4)
            .ok_or(ExchangeError::UnexpectedEof)?
            .try_into()
            .map_err(|_| ExchangeError::UnexpectedEof)?;
        let bits = u32::from_be_bytes(raw);
        if bits >> 21 != 0x7ff {
            return Err(ExchangeError::Invalid("invalid MPEG audio frame sync"));
        }
        let (version, rate_divisor) = match (bits >> 19) & 3 {
            0 => ("2.5", 4),
            2 => ("2", 2),
            3 => ("1", 1),
            _ => return Err(ExchangeError::Invalid("reserved MPEG audio version")),
        };
        match (bits >> 17) & 3 {
            0 => return Err(ExchangeError::Invalid("reserved MPEG audio layer")),
            1 => {}
            _ => {
                return Err(ExchangeError::Unsupported(
                    "MP3 requires MPEG Audio Layer III",
                ));
            }
        }
        let index = ((bits >> 12) & 15) as usize;
        if index == 0 {
            return Err(ExchangeError::Unsupported("free-format MPEG audio bitrate"));
        }
        if index == 15 || bits & 3 == 2 {
            return Err(ExchangeError::Invalid(
                "reserved MPEG audio bitrate or emphasis",
            ));
        }
        let rate_index = ((bits >> 10) & 3) as usize;
        let sample_rate_hz = [44_100, 48_000, 32_000]
            .get(rate_index)
            .ok_or(ExchangeError::Invalid("reserved MPEG audio sample rate"))?
            / rate_divisor;

        let mpeg1 = rate_divisor == 1;
        let (table, samples_per_frame) = if mpeg1 {
            (MPEG1_BITRATES, 1152)
        } else {
            (MPEG2_BITRATES, 576)
        };
        let bitrate_kbps = table[index];
        let frame_size = (samples_per_frame / 8) * (bitrate_kbps * 1000) / sample_rate_hz
            + ((bits >> 9) & 1) as usize;
        let crc_size = if ((bits >> 16) & 1) == 0 { 2 } else { 0 };
        let mode_index = ((bits >> 6) & 3) as usize;
        let mode = ["stereo", "joint_stereo", "dual_channel", "mono"][mode_index];
        let channels = if mode_index == 3 { 1 } else { 2 };
        let side_info_size = match (mpeg1, channels) {
            (true, 1) => 17,
            (true, _) => 32,
            (false, 1) => 9,
            (false, _) => 17,
        };
        if frame_size < 4 + crc_size + side_info_size {
            return Err(ExchangeError::Invalid(
                "frame too short for Layer III side information",
            ));
        }

        Ok(Self {
            raw,
            version,
            bitrate_kbps,
            sample_rate_hz,
            samples_per_frame,
            channels,
            mode,
            frame_size,
            crc_size,
            side_info_size,
        })
    }

    pub(super) fn reservoir_offset(self, payload: &[u8]) -> usize {
        let first = usize::from(payload[self.crc_size]);
        if self.version == "1" {
            (first << 1) | usize::from(payload[self.crc_size + 1] >> 7)
        } else {
            first
        }
    }
}
