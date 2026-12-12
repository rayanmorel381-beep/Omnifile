use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::raster::Raster;

use super::bit_writer::BitWriter;
use super::types::{Quant, ZIGZAG, raster_len};
use crate::core::omni::compression::{compress::dct::forward, decompress::dct::basis};

const QUANT: Quant = [
    8, 6, 5, 8, 12, 20, 26, 31, 6, 6, 7, 10, 13, 29, 30, 28, 7, 7, 8, 12, 20, 29, 35, 28, 7, 9, 11,
    15, 26, 44, 40, 31, 9, 11, 19, 28, 34, 55, 52, 39, 12, 18, 28, 32, 41, 52, 57, 46, 25, 32, 39,
    44, 52, 61, 60, 51, 36, 46, 48, 49, 56, 50, 52, 50,
];

pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>> {
    let (width, height) = (image.width as usize, image.height as usize);
    if image.rgba.len() != raster_len(width, height)? {
        return Err(ExchangeError::Invalid(
            "JPEG raster has the wrong byte count",
        ));
    }
    let grayscale = image
        .rgba
        .chunks_exact(4)
        .all(|p| p[0] == p[1] && p[1] == p[2]);
    let components = if grayscale { 1 } else { 3 };
    let mut out = vec![0xff, 0xd8];
    segment(&mut out, 0xe0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    let mut table = vec![0];
    table.extend(ZIGZAG.map(|index| QUANT[index]));
    segment(&mut out, 0xdb, &table);
    write_frame(&mut out, width as u16, height as u16, components);
    write_huffman(&mut out);
    write_scan(&mut out, components);

    let basis = basis();
    let mut stream = BitWriter::new(out);
    let mut prediction = [0; 3];
    for top in (0..height).step_by(8) {
        for left in (0..width).step_by(8) {
            let mut samples = [[0.0; 64]; 3];
            for y in 0..8 {
                for x in 0..8 {
                    let src = ((top + y).min(height - 1) * width + (left + x).min(width - 1)) * 4;
                    let rgb = &image.rgba[src..src + 3];
                    let [r, g, b] = [rgb[0], rgb[1], rgb[2]].map(f64::from);
                    let i = y * 8 + x;
                    samples[0][i] = 0.299 * r + 0.587 * g + 0.114 * b - 128.0;
                    samples[1][i] = -0.168736 * r - 0.331264 * g + 0.5 * b;
                    samples[2][i] = 0.5 * r - 0.418688 * g - 0.081312 * b;
                }
            }
            for i in 0..usize::from(components) {
                let coeff = forward(&samples[i], &basis, &QUANT);
                write_block(&mut stream, &coeff, &mut prediction[i]);
            }
        }
    }
    let mut out = stream.finish();
    out.extend([0xff, 0xd9]);
    Ok(out)
}

fn write_block(w: &mut BitWriter, coeff: &[i32; 64], pred: &mut i32) {
    let difference = coeff[0] - *pred;
    *pred = coeff[0];
    let size = category(difference);
    w.bits(u16::from(size), 4);
    w.amplitude(difference, size);
    let mut run = 0;
    for &index in &ZIGZAG[1..] {
        let value = coeff[index];
        if value == 0 {
            run += 1;
            continue;
        }
        while run >= 16 {
            w.bits(1, 8); // ZRL
            run -= 16;
        }
        let size = category(value);
        let code = 2 + 10 * run + u16::from(size - 1);
        w.bits(code, 8);
        w.amplitude(value, size);
        run = 0;
    }
    if run != 0 {
        w.bits(0, 8); // EOB
    }
}

fn category(value: i32) -> u8 {
    (u32::BITS - value.unsigned_abs().leading_zeros()) as u8
}

fn segment(out: &mut Vec<u8>, marker: u8, data: &[u8]) {
    out.extend([0xff, marker]);
    out.extend((data.len() as u16 + 2).to_be_bytes());
    out.extend(data);
}

fn write_frame(out: &mut Vec<u8>, width: u16, height: u16, components: u8) {
    let mut frame = vec![8];
    frame.extend(height.to_be_bytes());
    frame.extend(width.to_be_bytes());
    frame.push(components);
    for id in 1..=components {
        frame.extend([id, 0x11, 0]);
    }
    segment(out, 0xc0, &frame);
}

fn write_huffman(out: &mut Vec<u8>) {
    // All DC codes are 4 bits. AC reserves two 8-bit codes for EOB/ZRL.
    let mut dc = [0; 16];
    dc[3] = 12;
    let mut table = vec![0];
    table.extend(dc);
    table.extend(0..12);
    let mut ac = [0; 16];
    ac[7] = 162;
    table.push(0x10);
    table.extend(ac);
    table.extend([0, 0xf0]);
    for run in 0..16 {
        for category in 1..=10 {
            table.push(run << 4 | category);
        }
    }
    segment(out, 0xc4, &table);
}

fn write_scan(out: &mut Vec<u8>, components: u8) {
    let mut scan = vec![components];
    for id in 1..=components {
        scan.extend([id, 0]);
    }
    scan.extend([0, 63, 0]);
    segment(out, 0xda, &scan);
}
