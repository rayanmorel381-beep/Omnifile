use crate::core::omni::compression::decompress::predictor::predict_byte;

pub(super) fn predict(filter: u8, row: &[u8], up: &[u8], index: usize, bpp: usize) -> u8 {
    let left = index.checked_sub(bpp).map_or(0, |i| row[i]);
    let above = up[index];
    let corner = index.checked_sub(bpp).map_or(0, |i| up[i]);
    predict_byte(filter, left, above, corner).unwrap_or(0)
}
