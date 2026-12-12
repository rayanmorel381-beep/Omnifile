use super::filter::predict;
use super::lexer::SIGNATURE;
use super::value::dimensions;
use crate::core::omni::checksum::crc32;
use crate::core::omni::compression::compress::deflate::deflate_zlib;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::raster::Raster;

pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>> {
    encode_pixels(image.width, image.height, &image.rgba)
}

pub(super) fn encode_pixels(
    image_width: u32,
    image_height: u32,
    rgba: &[u8],
) -> ExchangeResult<Vec<u8>> {
    let count = dimensions(image_width, image_height)?;
    if rgba.len() != count * 4 {
        return Err(ExchangeError::Invalid(
            "PNG RGBA length does not match dimensions",
        ));
    }
    let mut header = [0; 13];
    header[..4].copy_from_slice(&image_width.to_be_bytes());
    header[4..8].copy_from_slice(&image_height.to_be_bytes());
    header[8..10].copy_from_slice(&[8, 6]);

    let width = image_width as usize * 4;
    let mut scanlines = Vec::with_capacity(rgba.len() + image_height as usize);
    let zero = vec![0; width];
    let mut previous: &[u8] = &zero;
    let mut candidate = vec![0; width];
    let mut best = vec![0; width];
    for row in rgba.chunks_exact(width) {
        let mut best_score = u32::MAX;
        let mut selected = 0;
        for filter in 0..=4 {
            let mut score = 0;
            for i in 0..width {
                let residual = row[i].wrapping_sub(predict(filter, row, previous, i, 4));
                candidate[i] = residual;
                score += u32::from((residual as i8).unsigned_abs());
            }
            if score < best_score {
                best_score = score;
                selected = filter;
                std::mem::swap(&mut best, &mut candidate);
                if score == 0 {
                    break;
                }
            }
        }
        scanlines.push(selected);
        scanlines.extend_from_slice(&best);
        previous = row;
    }
    let compressed = deflate_zlib(&scanlines);
    drop(scanlines);

    let mut png = Vec::with_capacity(compressed.len() + 64);
    png.extend_from_slice(SIGNATURE);
    push_chunk(&mut png, b"IHDR", &header);
    for block in compressed.chunks(64 * 1024) {
        push_chunk(&mut png, b"IDAT", block);
    }
    push_chunk(&mut png, b"IEND", &[]);
    Ok(png)
}

fn push_chunk(output: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    output.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = output.len();
    output.extend_from_slice(tag);
    output.extend_from_slice(data);
    output.extend_from_slice(&crc32(&output[start..]).to_be_bytes());
}
