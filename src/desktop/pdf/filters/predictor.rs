use super::Value;

pub(super) fn undo(bytes: Vec<u8>, params: Option<&Value>) -> Option<Vec<u8>> {
    let Some(params) = params else {
        return Some(bytes);
    };
    let pred = params.number_or(b"Predictor", 1)?;
    if pred == 1 {
        return Some(bytes);
    }
    let columns = params.number_or(b"Columns", 1)?;
    let colors = params.number_or(b"Colors", 1)?;
    let bits = params.number_or(b"BitsPerComponent", 8)?;
    if columns == 0 || colors == 0 || !matches!(bits, 1 | 2 | 4 | 8 | 16) {
        return None;
    }
    let pixel_bits = colors.checked_mul(bits)?;
    let width = columns.checked_mul(pixel_bits)?.div_ceil(8);
    let pixel = pixel_bits.div_ceil(8);
    if pred == 2 && bits == 8 && bytes.len().is_multiple_of(width) {
        let mut bytes = bytes;
        for row in bytes.chunks_exact_mut(width) {
            for i in pixel..width {
                row[i] = row[i].wrapping_add(row[i - pixel]);
            }
        }
        return Some(bytes);
    }
    let stride = width.checked_add(1)?;
    if !(10..=15).contains(&pred) || !bytes.len().is_multiple_of(stride) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len());
    for row in bytes.chunks_exact(stride) {
        let start = out.len();
        for (i, &encoded) in row[1..].iter().enumerate() {
            let left = if i < pixel { 0 } else { out[start + i - pixel] };
            let above = if start == 0 {
                0
            } else {
                out[start - width + i]
            };
            let diagonal = if start == 0 || i < pixel {
                0
            } else {
                out[start - width + i - pixel]
            };
            let correction = crate::core::omni::compression::decompress::predictor::predict_byte(
                row[0], left, above, diagonal,
            )?;
            out.push(encoded.wrapping_add(correction));
        }
    }
    Some(out)
}
