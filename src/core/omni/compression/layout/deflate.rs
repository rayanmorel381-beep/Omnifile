//! Encoding algorithms. File headers and container structures stay in their format modules.

/// Fixed-Huffman DEFLATE and optional zlib framing (ZIP, PNG).
#[cfg(any(feature = "zip", feature = "png"))]
pub(crate) mod deflate {
    use super::super::super::reader::deflate::{DIST_BASE, DIST_EXTRA, LENGTH_BASE, LENGTH_EXTRA};

    const WINDOW: usize = 32_768;
    const MAX_MATCH: usize = 258;

    /// Encodes a fixed-Huffman DEFLATE stream if it is smaller than the original.
    pub(crate) fn deflate_if_smaller(input: &[u8]) -> Option<Vec<u8>> {
        if input.len() < 3 {
            return None;
        }
        let mut heads = vec![usize::MAX; WINDOW];
        let mut out = BitWriter::default();
        out.put(0b011, 3); // final block, fixed Huffman
        let mut at = 0;
        while at < input.len() {
            let (length, distance) = match_at(input, at, &mut heads);
            if length >= 3 {
                write_match(&mut out, length, distance);
                for offset in 1..length {
                    if at + offset + 2 < input.len() {
                        heads[hash(input, at + offset)] = at + offset;
                    }
                }
                at += length;
            } else {
                fixed(&mut out, u16::from(input[at]));
                at += 1;
            }
            if out.bytes.len() >= input.len() {
                return None;
            }
        }
        fixed(&mut out, 256);
        (out.bytes.len() < input.len()).then_some(out.bytes)
    }

    fn hash(input: &[u8], at: usize) -> usize {
        let key = (u32::from(input[at]) << 16)
            | (u32::from(input[at + 1]) << 8)
            | u32::from(input[at + 2]);
        (key.wrapping_mul(0x9e37_79b1) >> 17) as usize
    }

    fn match_at(input: &[u8], at: usize, heads: &mut [usize]) -> (usize, usize) {
        if input.len() - at < 3 {
            return (0, 0);
        }
        let prev = std::mem::replace(&mut heads[hash(input, at)], at);
        if prev >= at || at - prev > WINDOW {
            return (0, 0);
        }
        let mut length = 0;
        let limit = MAX_MATCH.min(input.len() - at);
        while length < limit && input[prev + length] == input[at + length] {
            length += 1;
        }
        (length, at - prev)
    }

    fn write_match(out: &mut BitWriter, length: usize, distance: usize) {
        let i = LENGTH_BASE.partition_point(|&base| base <= length) - 1;
        fixed(out, 257 + i as u16);
        out.put((length - LENGTH_BASE[i]) as u16, LENGTH_EXTRA[i]);
        let i = DIST_BASE.partition_point(|&base| base <= distance) - 1;
        out.put(reverse(i as u16, 5), 5);
        out.put((distance - DIST_BASE[i]) as u16, DIST_EXTRA[i]);
    }

    fn reverse(code: u16, width: u8) -> u16 {
        code.reverse_bits() >> (16 - width)
    }

    fn fixed(out: &mut BitWriter, value: u16) {
        let (code, size) = match value {
            0..=143 => (0x30 + value, 8),
            144..=255 => (0x190 + value - 144, 9),
            256..=279 => (value - 256, 7),
            _ => (0xc0 + value - 280, 8),
        };
        out.put(reverse(code, size), size);
    }

    #[derive(Default)]
    struct BitWriter {
        bytes: Vec<u8>,
        bit: u8,
    }

    impl BitWriter {
        fn put(&mut self, value: u16, width: u8) {
            for shift in 0..width {
                if self.bit == 0 {
                    self.bytes.push(0);
                }
                let byte = self.bytes.last_mut().expect("byte started");
                *byte |= (((value >> shift) & 1) as u8) << self.bit;
                self.bit = (self.bit + 1) % 8;
            }
        }
    }

    /// Writes a zlib envelope with DEFLATE payload, falling back to stored blocks.
    #[cfg(feature = "png")]
    pub(crate) fn deflate_zlib(input: &[u8]) -> Vec<u8> {
        let mut out = vec![0x78, 0x01];
        if let Some(compacted) = deflate_if_smaller(input) {
            out.extend_from_slice(&compacted);
        } else if input.is_empty() {
            out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
        } else {
            const MAX_BLOCK: usize = u16::MAX as usize;
            let blocks = input.chunks(MAX_BLOCK);
            let count = blocks.len();
            for (i, block) in blocks.enumerate() {
                out.push(u8::from(i + 1 == count));
                let size = block.len() as u16;
                out.extend_from_slice(&size.to_le_bytes());
                out.extend_from_slice(&(!size).to_le_bytes());
                out.extend_from_slice(block);
            }
        }
        out.extend_from_slice(&crate::core::omni::checksum::adler32(input).to_be_bytes());
        out
    }
}

/// Forward block transform and quantization (baseline JPEG).
#[cfg(feature = "jpeg")]
pub(crate) mod dct {
    use super::super::decompress::dct::Matrix;

    pub(crate) fn forward(samples: &[f64; 64], basis: &Matrix, quant: &[u8; 64]) -> [i32; 64] {
        let mut mid = [[0.0; 8]; 8];
        for y in 0..8 {
            for u in 0..8 {
                mid[y][u] = (0..8).map(|x| samples[y * 8 + x] * basis[x][u]).sum();
            }
        }
        let mut output = [0; 64];
        for v in 0..8 {
            for u in 0..8 {
                let frequency: f64 = (0..8).map(|y| mid[y][u] * basis[y][v]).sum();
                output[v * 8 + u] = (frequency / f64::from(quant[v * 8 + u])).round() as i32;
            }
        }
        output
    }
}

/// Repeated-sample matches for the lossless WebP encoder.
#[cfg(feature = "webp")]
pub(crate) mod lz77 {
    pub(crate) fn visit_repeated(
        count: usize,
        max_run: usize,
        same: impl Fn(usize, usize) -> bool,
        mut visit: impl FnMut(usize, usize),
    ) {
        let mut cursor = 0;
        while cursor < count {
            if cursor != 0 && same(cursor, cursor - 1) {
                let end = cursor + max_run.min(count - cursor);
                let mut run = 1;
                while cursor + run < end && same(cursor, cursor + run) {
                    run += 1;
                }
                if run >= 3 {
                    visit(cursor, run);
                    cursor += run;
                    continue;
                }
            }
            visit(cursor, 0);
            cursor += 1;
        }
    }
}

/// Constant runs for lossless audio subframes (FLAC).
#[cfg(feature = "flac")]
pub(crate) mod rle {
    /// Returns the value of a nonempty run if it is entirely constant.
    pub(crate) fn constant<T: Copy + Eq>(mut samples: impl Iterator<Item = T>) -> Option<T> {
        let first = samples.next()?;
        samples.all(|sample| sample == first).then_some(first)
    }
}
