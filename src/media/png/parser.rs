use super::filter::predict;
use super::lexer::Cursor;
use super::value::{Header, MAX_BYTES, dimensions};
use crate::core::omni::compression::decompress::deflate::inflate_zlib_prefix;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::raster::Raster;

const ADAM7: [(usize, usize, usize, usize); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster> {
    if input.is_empty() {
        return Err(ExchangeError::Unsupported("empty PNG input"));
    }
    if input.len() > MAX_BYTES {
        return Err(ExchangeError::Unsupported(
            "PNG input exceeds resource limits",
        ));
    }
    let mut cursor = Cursor::new(input)?;
    let first = cursor.next()?;
    if &first.tag != b"IHDR" {
        return Err(ExchangeError::Invalid("PNG must start with IHDR"));
    }
    let header = Header::parse(first.data)?;
    let (mut palette, mut transparency) = (None, None);
    let mut compressed = Vec::new();
    let (mut started, mut ended) = (false, false);
    loop {
        let chunk = cursor.next()?;
        match &chunk.tag {
            b"PLTE" if !started && palette.is_none() && transparency.is_none() => {
                let length = chunk.data.len();
                if matches!(header.color, 0 | 4)
                    || length == 0
                    || length % 3 != 0
                    || length > 768
                    || (header.color == 3 && length / 3 > 1usize << header.depth)
                {
                    return Err(ExchangeError::Invalid("invalid PNG palette"));
                }
                palette = Some(chunk.data);
            }
            b"tRNS" if !started && transparency.is_none() => {
                let len = chunk.data.len();
                let valid = match header.color {
                    0 => len == 2,
                    2 => len == 6,
                    3 => palette.is_some_and(|p| len <= p.len() / 3),
                    _ => false,
                };
                if !valid {
                    return Err(ExchangeError::Invalid("invalid PNG transparency chunk"));
                }
                transparency = Some(chunk.data);
            }
            b"IDAT" if !ended => {
                if header.color == 3 && palette.is_none() {
                    return Err(ExchangeError::Invalid("indexed PNG requires a palette"));
                }
                started = true;
                compressed.extend_from_slice(chunk.data);
            }
            b"IEND" if started && chunk.data.is_empty() && cursor.is_empty() => break,
            b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND" => {
                return Err(ExchangeError::Invalid(
                    "invalid PNG chunk order or termination",
                ));
            }
            _ if chunk.tag[0].is_ascii_uppercase() => {
                return Err(ExchangeError::Unsupported("unknown critical PNG chunk"));
            }
            _ => ended = started,
        }
    }
    let passes: &[(usize, usize, usize, usize)] = if header.interlaced {
        &ADAM7
    } else {
        &[(0, 0, 1, 1)]
    };
    let width = header.width as usize;
    let height = header.height as usize;
    let filtered_size = passes
        .iter()
        .map(|&(x, y, dx, dy)| {
            let cols = width.saturating_sub(x).div_ceil(dx);
            let rows = height.saturating_sub(y).div_ceil(dy);
            if cols == 0 {
                0
            } else {
                (1 + header.row_bytes(cols)) * rows
            }
        })
        .sum::<usize>();
    let filtered = inflate_zlib_prefix(&compressed, filtered_size)
        .filter(|data| data.len() == filtered_size)
        .ok_or(ExchangeError::Invalid(
            "invalid PNG image data or scanline size",
        ))?;
    drop(compressed);

    let mut rgba = vec![0; dimensions(header.width, header.height)? * 4];
    let mut offset = 0;
    let bpp = header.bits_per_pixel().div_ceil(8);
    for &(x, y, dx, dy) in passes {
        let cols = width.saturating_sub(x).div_ceil(dx);
        let rows = height.saturating_sub(y).div_ceil(dy);
        if cols == 0 || rows == 0 {
            continue;
        }
        let mut row = vec![0; header.row_bytes(cols)];
        let mut previous = vec![0; row.len()];
        for pass_y in 0..rows {
            let filter = filtered[offset];
            offset += 1;
            let len = row.len();
            row.copy_from_slice(&filtered[offset..offset + len]);
            offset += len;
            if filter > 4 {
                return Err(ExchangeError::Invalid("invalid PNG scanline filter"));
            }
            for i in 0..len {
                row[i] = row[i].wrapping_add(predict(filter, &row, &previous, i, bpp));
            }
            for pass_x in 0..cols {
                let output = ((y + pass_y * dy) * width + x + pass_x * dx) * 4;
                let pixel = header.rgba(
                    &row,
                    pass_x,
                    palette.unwrap_or(&[]),
                    transparency.unwrap_or(&[]),
                )?;
                rgba[output..output + 4].copy_from_slice(&pixel);
            }
            std::mem::swap(&mut previous, &mut row);
        }
    }

    Ok(Raster {
        width: header.width,
        height: header.height,
        rgba,
    })
}
