use super::ifd::{BAD, Directory, UNSUPPORTED};
use crate::{api::ExchangeResult, core::omni::raster::Raster};

pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster> {
    if input.len() > 128 * 1024 * 1024 {
        return Err(BAD);
    }
    let dir = Directory::open(input)?;
    let width = dir.single(256, None)?;
    let height = dir.single(257, None)?;
    let bytes = Raster::byte_len(width, height)?;
    let compression = dir.single(259, Some(1))?;
    let photo = dir.single(262, None)?;
    let samples = dir.single(277, Some(1))? as usize;
    let rows = dir.single(278, Some(height))?;
    let predictor = dir.single(317, Some(1))?;
    if !matches!(compression, 1 | 5 | 8 | 32946 | 32773)
        || dir.single(284, Some(1))? != 1
        || dir.single(274, Some(1))? != 1
        || !matches!(predictor, 1 | 2)
        || rows == 0
    {
        return Err(UNSUPPORTED);
    }
    if !matches!((photo, samples), (0 | 1, 1) | (2, 3 | 4)) {
        return Err(UNSUPPORTED);
    }
    if !dir
        .get(258)?
        .is_some_and(|bits| bits.len() == samples && bits.iter().all(|&b| b == 8))
        || dir
            .get(339)?
            .is_some_and(|bits| bits.len() != samples || bits.iter().any(|&b| b != 1))
    {
        return Err(UNSUPPORTED);
    }
    let alpha = dir.get(338)?;
    let associated = match (samples, alpha.as_deref()) {
        (4, Some([1])) => true,
        (4, Some([2])) | (1 | 3, None) => false,
        _ => return Err(UNSUPPORTED),
    };
    let offsets = dir.get(273)?.ok_or(BAD)?;
    let lengths = dir.get(279)?.ok_or(BAD)?;
    let strips = height.div_ceil(rows) as usize;
    if offsets.len() != strips || lengths.len() != strips {
        return Err(BAD);
    }
    let mut rgba = Vec::with_capacity(bytes);
    for (index, (&offset, &length)) in offsets.iter().zip(&lengths).enumerate() {
        let strip_rows = (height - index as u32 * rows).min(rows);
        let count = width as usize * strip_rows as usize * samples;
        let encoded = dir.slice(offset as usize, length as usize)?;
        let decoded = strip(encoded, count, compression)?;
        let decoded = if predictor == 2 {
            let mut decoded = decoded.into_owned();
            for row in decoded.chunks_exact_mut(width as usize * samples) {
                for col in samples..row.len() {
                    row[col] = row[col].wrapping_add(row[col - samples]);
                }
            }
            std::borrow::Cow::Owned(decoded)
        } else {
            decoded
        };
        for px in decoded.chunks_exact(samples) {
            if samples == 1 {
                let v = if photo == 0 { 255 - px[0] } else { px[0] };
                rgba.extend_from_slice(&[v, v, v, 255]);
            } else if associated {
                let a = u32::from(px[3]);
                let straight = |c: u8| {
                    (u32::from(c) * 255 + a / 2)
                        .checked_div(a)
                        .unwrap_or(0)
                        .min(255) as u8
                };
                rgba.extend_from_slice(&[straight(px[0]), straight(px[1]), straight(px[2]), px[3]]);
            } else {
                rgba.extend_from_slice(&px[..3]);
                rgba.push(px.get(3).copied().unwrap_or(255));
            }
        }
    }
    Ok(Raster {
        width,
        height,
        rgba,
    })
}

fn strip(data: &[u8], size: usize, compression: u32) -> ExchangeResult<std::borrow::Cow<'_, [u8]>> {
    use crate::core::omni::compression::decompress::{deflate, lzw, rle};
    use std::borrow::Cow;
    let decoded = match compression {
        1 if data.len() == size => return Ok(Cow::Borrowed(data)),
        5 => lzw::unpack(data, size),
        8 | 32946 => deflate::inflate_zlib(data, size),
        32773 => rle::unpack_packbits(data, size),
        _ => return Err(BAD),
    };
    decoded
        .filter(|bytes| bytes.len() == size)
        .map(Cow::Owned)
        .ok_or(BAD)
}
