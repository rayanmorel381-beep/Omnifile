use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) const MAX_BYTES: usize = 160 * 1024 * 1024;
const MAX_PIXELS: u64 = 16 * 1024 * 1024;
const MAX_SIDE: u32 = 32768;

#[derive(Clone, Copy)]
pub(super) struct Header {
    pub width: u32,
    pub height: u32,
    pub depth: u8,
    pub color: u8,
    pub interlaced: bool,
}

impl Header {
    pub(super) fn parse(data: &[u8]) -> ExchangeResult<Self> {
        if data.len() != 13 {
            return Err(ExchangeError::Invalid("invalid PNG header length"));
        }
        let header = Self {
            width: u32::from_be_bytes(data[..4].try_into().unwrap()),
            height: u32::from_be_bytes(data[4..8].try_into().unwrap()),
            depth: data[8],
            color: data[9],
            interlaced: data[12] != 0,
        };
        dimensions(header.width, header.height)?;
        let valid_depth = match header.color {
            0 => matches!(header.depth, 1 | 2 | 4 | 8 | 16),
            3 => matches!(header.depth, 1 | 2 | 4 | 8),
            2 | 4 | 6 => matches!(header.depth, 8 | 16),
            _ => false,
        };
        if !valid_depth || data[10] != 0 || data[11] != 0 || data[12] > 1 {
            return Err(ExchangeError::Invalid("invalid PNG header fields"));
        }
        Ok(header)
    }

    pub(super) fn channels(self) -> usize {
        match self.color {
            0 | 3 => 1,
            2 => 3,
            4 => 2,
            _ => 4,
        }
    }

    pub(super) fn bits_per_pixel(self) -> usize {
        self.channels() * self.depth as usize
    }

    pub(super) fn row_bytes(self, pixels: usize) -> usize {
        (pixels * self.bits_per_pixel()).div_ceil(8)
    }

    fn sample(self, row: &[u8], index: usize) -> u16 {
        match self.depth {
            16 => u16::from_be_bytes([row[index * 2], row[index * 2 + 1]]),
            8 => row[index] as u16,
            depth => {
                let d = depth as usize;
                ((row[index * d / 8] >> (8 - d - index * d % 8)) & ((1 << depth) - 1)) as u16
            }
        }
    }

    fn scale(self, sample: u16) -> u8 {
        match self.depth {
            16 => (sample >> 8) as u8,
            8 => sample as u8,
            depth => (sample * 255 / ((1 << depth) - 1)) as u8,
        }
    }

    pub(super) fn rgba(
        self,
        row: &[u8],
        x: usize,
        palette: &[u8],
        transparency: &[u8],
    ) -> ExchangeResult<[u8; 4]> {
        let sample = |channel| self.sample(row, x * self.channels() + channel);
        let value = |channel| self.scale(sample(channel));
        let transparent = |channel| {
            let from = channel * 2;
            let stored = u16::from_be_bytes([transparency[from], transparency[from + 1]]);
            let mask = u16::MAX >> (16 - self.depth);
            sample(channel) == stored & mask
        };
        Ok(match self.color {
            0 => {
                let gray = value(0);
                let alpha = if !transparency.is_empty() && transparent(0) {
                    0
                } else {
                    255
                };
                [gray, gray, gray, alpha]
            }
            2 => {
                let alpha = if !transparency.is_empty() && (0..3).all(transparent) {
                    0
                } else {
                    255
                };
                [value(0), value(1), value(2), alpha]
            }
            3 => {
                let i = sample(0) as usize;
                let rgb = palette
                    .get(i * 3..i * 3 + 3)
                    .ok_or(ExchangeError::Invalid("PNG palette index out of bounds"))?;
                [
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    transparency.get(i).copied().unwrap_or(255),
                ]
            }
            4 => [value(0), value(0), value(0), value(1)],
            _ => [value(0), value(1), value(2), value(3)],
        })
    }
}

pub(super) fn dimensions(width: u32, height: u32) -> ExchangeResult<usize> {
    if width == 0 || height == 0 {
        return Err(ExchangeError::Invalid("zero PNG dimension"));
    }
    let pixels = u64::from(width) * u64::from(height);
    if width > MAX_SIDE || height > MAX_SIDE || pixels > MAX_PIXELS {
        return Err(ExchangeError::Unsupported(
            "PNG dimensions exceed resource limits",
        ));
    }
    Ok(pixels as usize)
}
