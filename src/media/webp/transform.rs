use super::{bits::Reader, decoder, predictor};
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) enum Transform {
    Predictor {
        width: usize,
        shift: u8,
        modes: Vec<u32>,
    },
    Color {
        width: usize,
        shift: u8,
        elements: Vec<u32>,
    },
    SubtractGreen,
    Palette {
        width: usize,
        shift: u8,
        colors: Vec<u32>,
    },
}

impl Transform {
    pub(super) fn read_all(
        reader: &mut Reader<'_>,
        mut width: usize,
        height: usize,
    ) -> ExchangeResult<(Vec<Self>, usize)> {
        let mut transforms = Vec::new();
        let mut seen = 0u8;
        while reader.read(1)? != 0 {
            let kind = reader.read(2)?;
            if seen & (1 << kind) != 0 {
                return Err(ExchangeError::Invalid("repeated WebP image transform"));
            }
            seen |= 1 << kind;
            let transform = match kind {
                0 | 1 => {
                    let shift = 2 + reader.read(3)? as u8;
                    let block_size = 1 << shift;
                    let pixels = decoder::image(
                        reader,
                        width.div_ceil(block_size),
                        height.div_ceil(block_size),
                        false,
                    )?;
                    if kind == 0 {
                        Self::Predictor {
                            width,
                            shift,
                            modes: pixels,
                        }
                    } else {
                        Self::Color {
                            width,
                            shift,
                            elements: pixels,
                        }
                    }
                }
                2 => Self::SubtractGreen,
                _ => {
                    let count = reader.read(8)? + 1;
                    let mut colors = decoder::image(reader, count, 1, false)?;
                    for i in 1..colors.len() {
                        colors[i] = predictor::add(colors[i], colors[i - 1]);
                    }
                    let shift = match count {
                        1..=2 => 3,
                        3..=4 => 2,
                        5..=16 => 1,
                        _ => 0,
                    };
                    let palette = Self::Palette {
                        width,
                        shift,
                        colors,
                    };
                    width = width.div_ceil(1 << shift);
                    palette
                }
            };
            transforms.push(transform);
        }
        Ok((transforms, width))
    }

    pub(super) fn apply(self, mut pixels: Vec<u32>, height: usize) -> ExchangeResult<Vec<u32>> {
        match self {
            Self::Predictor {
                width,
                shift,
                modes,
            } => {
                predictor::restore(&mut pixels, width, height, shift, &modes)?;
            }
            Self::Color {
                width,
                shift,
                elements,
            } => apply_color(&mut pixels, width, shift, &elements),
            Self::SubtractGreen => {
                for pixel in &mut pixels {
                    let [a, r, g, b] = pixel.to_be_bytes();
                    *pixel = u32::from_be_bytes([a, r.wrapping_add(g), g, b.wrapping_add(g)]);
                }
            }
            Self::Palette {
                width,
                shift,
                colors,
            } => {
                return Ok(apply_palette(&pixels, width, height, shift, &colors));
            }
        }
        Ok(pixels)
    }
}

fn apply_color(pixels: &mut [u32], width: usize, shift: u8, elements: &[u32]) {
    let stride = width.div_ceil(1 << shift);
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = i % width;
        let y = i / width;
        let [_, r_to_b, g_to_b, g_to_r] =
            elements[(y >> shift) * stride + (x >> shift)].to_be_bytes();
        let [a, mut r, g, mut b] = pixel.to_be_bytes();
        r = r.wrapping_add(delta(g_to_r, g));
        b = b
            .wrapping_add(delta(g_to_b, g))
            .wrapping_add(delta(r_to_b, r));
        *pixel = u32::from_be_bytes([a, r, g, b]);
    }
}

fn delta(coefficient: u8, channel: u8) -> u8 {
    ((i16::from(coefficient as i8) * i16::from(channel as i8)) >> 5) as u8
}

fn apply_palette(
    pixels: &[u32],
    width: usize,
    height: usize,
    shift: u8,
    colors: &[u32],
) -> Vec<u32> {
    let bundle = 1usize << shift;
    let stride = width.div_ceil(bundle);
    let bits = 8 >> shift;
    let mask = (1 << bits) - 1;
    let mut output = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let packed = (pixels[y * stride + x / bundle] >> 8) as u8;
            let index = (usize::from(packed) >> ((x % bundle) * bits)) & mask;
            output.push(colors.get(index).copied().unwrap_or(0));
        }
    }
    output
}
