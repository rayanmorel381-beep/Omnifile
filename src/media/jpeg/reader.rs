use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::raster::Raster;

use super::entropy::{BitReader, Huffman};
use super::parser::header;
use super::types::{Quant, ZIGZAG, raster_len};
use crate::core::omni::compression::decompress::dct::{basis, inverse, sample};

pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster> {
    let source = header(input)?;
    let (width, height) = (source.frame.width, source.frame.height);
    let mut rgba = vec![255; raster_len(width, height)?];
    let components = &source.frame.components;
    let (mut h, mut v) = (1, 1);
    for component in components {
        h = h.max(component.horizontal);
        v = v.max(component.vertical);
    }
    let basis = basis();
    let mut stream = BitReader::new(source.data);
    let mut prediction = [0; 3];
    let (mut units, mut restart) = (0, 0);
    for top in (0..height).step_by(v * 8) {
        for left in (0..width).step_by(h * 8) {
            if source.restart != 0 && units != 0 && units % source.restart == 0 {
                if stream.marker()? != 0xd0 + restart {
                    return Err(ExchangeError::Invalid("wrong JPEG restart marker"));
                }
                restart = (restart + 1) & 7;
                prediction = [0; 3];
            }
            units += 1;
            let mut plane = [[[0; 64]; 16]; 3];
            for channel in &source.scan {
                let comp = components[channel.index];
                let dc = source.dc[channel.dc]
                    .as_ref()
                    .ok_or(ExchangeError::Invalid("missing JPEG DC table"))?;
                let ac = source.ac[channel.ac]
                    .as_ref()
                    .ok_or(ExchangeError::Invalid("missing JPEG AC table"))?;
                let quant = source.quant[comp.quant]
                    .as_ref()
                    .ok_or(ExchangeError::Invalid("missing JPEG quantization"))?;
                for output in &mut plane[channel.index][..comp.horizontal * comp.vertical] {
                    let coefficients =
                        block(&mut stream, dc, ac, quant, &mut prediction[channel.index])?;
                    *output = inverse(&coefficients, &basis);
                }
            }
            for y in 0..(height - top).min(v * 8) {
                for x in 0..(width - left).min(h * 8) {
                    let mut channels = [0; 3];
                    for (i, comp) in components.iter().enumerate() {
                        let (sx, sy) = (x * comp.horizontal / h, y * comp.vertical / v);
                        let index = (sy / 8) * comp.horizontal + sx / 8;
                        channels[i] = plane[i][index][(sy % 8) * 8 + sx % 8];
                    }
                    let color = match components.len() {
                        1 => [channels[0]; 3],
                        _ if source.rgb => channels,
                        _ => ycbcr_to_rgb(channels),
                    };
                    let pos = ((top + y) * width + left + x) * 4;
                    rgba[pos..pos + 3].copy_from_slice(&color);
                }
            }
        }
    }
    match stream.marker()? {
        0xd9 => Ok(Raster {
            width: width as u32,
            height: height as u32,
            rgba,
        }),
        0xda => Err(ExchangeError::Unsupported(
            "multi-scan JPEG is not supported",
        )),
        _ => Err(ExchangeError::Invalid("missing JPEG end marker")),
    }
}

fn block(
    stream: &mut BitReader<'_>,
    dc: &Huffman,
    ac: &Huffman,
    quant: &Quant,
    pred: &mut i32,
) -> ExchangeResult<[i32; 64]> {
    let mut coeff = [0; 64];
    let category = dc.read(stream)?;
    *pred += stream.signed(category)?;
    if !(-2048..=2047).contains(pred) {
        return Err(ExchangeError::Invalid(
            "JPEG DC coefficient exceeds baseline range",
        ));
    }
    coeff[0] = *pred * i32::from(quant[0]);
    let mut step = 1;
    while step < 64 {
        let symbol = ac.read(stream)?;
        if symbol == 0 {
            break;
        }
        let (run, category) = (usize::from(symbol >> 4), symbol & 15);
        if category == 0 {
            step += 16;
            if step > 64 {
                return Err(ExchangeError::Invalid("JPEG zero run exceeds block size"));
            }
            continue;
        }
        step += run;
        let &frequency = ZIGZAG
            .get(step)
            .ok_or(ExchangeError::Invalid("JPEG AC run exceeds block size"))?;
        coeff[frequency] = i32::from(quant[frequency]) * stream.signed(category)?;
        step += 1;
    }
    Ok(coeff)
}

fn ycbcr_to_rgb(channels: [u8; 3]) -> [u8; 3] {
    let [y, cb, cr] = channels.map(f64::from);
    let (cb, cr) = (cb - 128.0, cr - 128.0);
    [
        sample(y + 1.402 * cr),
        sample(y - 0.344136 * cb - 0.714136 * cr),
        sample(y + 1.772 * cb),
    ]
}
