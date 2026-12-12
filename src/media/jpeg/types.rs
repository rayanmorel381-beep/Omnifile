use crate::core::omni::errors::{ExchangeError, ExchangeResult};

use super::entropy::Huffman;

pub(super) const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

pub(super) type Quant = [u8; 64];

#[derive(Clone, Copy)]
pub(super) struct Component {
    pub id: u8,
    pub horizontal: usize,
    pub vertical: usize,
    pub quant: usize,
}

pub(super) struct Frame {
    pub width: usize,
    pub height: usize,
    pub components: Vec<Component>,
}

#[derive(Clone, Copy)]
pub(super) struct ScanComponent {
    pub index: usize,
    pub dc: usize,
    pub ac: usize,
}

pub(super) struct Header<'a> {
    pub frame: Frame,
    pub scan: Vec<ScanComponent>,
    pub quant: [Option<Quant>; 4],
    pub dc: [Option<Huffman>; 2],
    pub ac: [Option<Huffman>; 2],
    pub restart: usize,
    pub rgb: bool,
    pub data: &'a [u8],
}

pub(super) fn raster_len(width: usize, height: usize) -> ExchangeResult<usize> {
    if width == 0 || height == 0 {
        return Err(ExchangeError::Invalid("empty JPEG image"));
    }
    let pixels = width
        .checked_mul(height)
        .ok_or(ExchangeError::Invalid("JPEG size overflow"))?;
    if pixels > 4_194_304 || width > 65_535 || height > 65_535 {
        return Err(ExchangeError::Unsupported(
            "JPEG dimensions exceed the decode/encode budget",
        ));
    }
    Ok(pixels * 4)
}
