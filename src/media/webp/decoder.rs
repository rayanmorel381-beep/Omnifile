use super::{bits::Reader, container, distance, prefix::Prefix, transform::Transform};
use crate::core::omni::{
    compression::decompress::lz77::copy_back,
    errors::{ExchangeError, ExchangeResult},
    raster::Raster,
};

const INVALID: ExchangeError = ExchangeError::Invalid("invalid WebP lossless payload");

pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster> {
    let mut reader = Reader::new(container::payload(input)?);
    if reader.read(8)? != 0x2f {
        return Err(INVALID);
    }
    let width = reader.read(14)? + 1;
    let height = reader.read(14)? + 1;
    let _alpha_hint = reader.read(1)?;
    if reader.read(3)? != 0 {
        return Err(INVALID);
    }
    container::pixel_count(width, height)?;
    let (transforms, coded_width) = Transform::read_all(&mut reader, width, height)?;
    let mut pixels = image(&mut reader, coded_width, height, true)?;
    for transform in transforms.into_iter().rev() {
        pixels = transform.apply(pixels, height)?;
    }
    let mut rgba = Vec::with_capacity(pixels.len() * 4);
    for pixel in pixels {
        let [a, r, g, b] = pixel.to_be_bytes();
        rgba.extend_from_slice(&[r, g, b, a]);
    }
    Ok(Raster {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

pub(super) fn image(
    reader: &mut Reader<'_>,
    width: usize,
    height: usize,
    spatial: bool,
) -> ExchangeResult<Vec<u32>> {
    let count = container::pixel_count(width, height)?;
    let mut cache = Cache::read(reader)?;
    let groups = Groups::read(reader, width, height, spatial, cache.colors.len())?;
    let mut pixels = Vec::with_capacity(count);
    while pixels.len() < count {
        let [green, red, blue, alpha, distance] = groups.at(pixels.len(), width);
        match green.symbol(reader)? {
            g @ 0..=255 => {
                let r = red.symbol(reader)? as u8;
                let b = blue.symbol(reader)? as u8;
                let a = alpha.symbol(reader)? as u8;
                cache.push(&mut pixels, u32::from_be_bytes([a, r, g as u8, b]));
            }
            code @ 256..=279 => {
                let length = distance::expand(reader, code - 256)?;
                let distance_code = distance.symbol(reader)?;
                let offset =
                    distance::scan_distance(width, distance::expand(reader, distance_code)?);
                copy_back(&mut pixels, offset, length, count, |color| {
                    cache.insert(color)
                })
                .ok_or(ExchangeError::Invalid("invalid WebP LZ77 back-reference"))?;
            }
            code => {
                let color = *cache.colors.get(code - 280).ok_or(INVALID)?;
                cache.push(&mut pixels, color);
            }
        }
    }
    Ok(pixels)
}

struct Cache {
    bits: u8,
    colors: Vec<u32>,
}

impl Cache {
    fn read(reader: &mut Reader<'_>) -> ExchangeResult<Self> {
        if reader.read(1)? == 0 {
            return Ok(Self {
                bits: 0,
                colors: Vec::new(),
            });
        }
        let bits = reader.read(4)? as u8;
        if !(1..=11).contains(&bits) {
            return Err(INVALID);
        }
        Ok(Self {
            bits,
            colors: vec![0; 1 << bits],
        })
    }

    fn push(&mut self, pixels: &mut Vec<u32>, color: u32) {
        self.insert(color);
        pixels.push(color);
    }

    fn insert(&mut self, color: u32) {
        if self.bits != 0 {
            let hash = color.wrapping_mul(0x1e35a7bd) >> (32 - self.bits);
            self.colors[hash as usize] = color;
        }
    }
}

struct Groups {
    colors: Vec<[Prefix; 5]>,
    grid: Vec<u32>,
    width: usize,
    shift: u8,
}

impl Groups {
    fn read(
        reader: &mut Reader<'_>,
        width: usize,
        height: usize,
        spatial: bool,
        cache: usize,
    ) -> ExchangeResult<Self> {
        let mut result = Self {
            colors: Vec::new(),
            grid: Vec::new(),
            width: 0,
            shift: 0,
        };
        let mut count = 1;
        if spatial && reader.read(1)? != 0 {
            result.shift = 2 + reader.read(3)? as u8;
            result.width = width.div_ceil(1 << result.shift);
            result.grid = image(
                reader,
                result.width,
                height.div_ceil(1 << result.shift),
                false,
            )?;
            count = result
                .grid
                .iter()
                .map(|&pixel| group_id(pixel) + 1)
                .max()
                .ok_or(INVALID)?;
        }
        if count > 4096 {
            return Err(ExchangeError::Unsupported(
                "WebP image exceeds the 4096 prefix-group limit",
            ));
        }
        result.colors.reserve(count);
        for _ in 0..count {
            result.colors.push([
                Prefix::read(reader, 280 + cache)?,
                Prefix::read(reader, 256)?,
                Prefix::read(reader, 256)?,
                Prefix::read(reader, 256)?,
                Prefix::read(reader, 40)?,
            ]);
        }
        Ok(result)
    }

    fn at(&self, cursor: usize, width: usize) -> &[Prefix; 5] {
        let group = if self.grid.is_empty() {
            0
        } else {
            let x = (cursor % width) >> self.shift;
            let y = (cursor / width) >> self.shift;
            group_id(self.grid[y * self.width + x])
        };
        &self.colors[group]
    }
}

fn group_id(color: u32) -> usize {
    ((color >> 8) & 0xffff) as usize
}
