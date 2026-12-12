//! Decompression facade used by format readers.

pub(crate) use super::layout::decompress::{dct, deflate, lz77, predictor, rice, rle};
