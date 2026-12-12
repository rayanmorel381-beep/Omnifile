//! Decoding algorithms, with format-independent limits and predictors.

/// Raw and zlib-wrapped DEFLATE decoding (ZIP, PNG, PDF).
#[cfg(any(feature = "pdf", feature = "png", feature = "zip"))]
pub(crate) mod deflate {
    use super::super::super::reader::deflate::{self, Token};
    use super::lz77::copy_back;

    #[cfg(feature = "zip")]
    pub(crate) fn inflate(bytes: &[u8], max_bytes: usize) -> Option<Vec<u8>> {
        inflate_with_size(bytes, max_bytes).map(|(output, _)| output)
    }

    fn inflate_with_size(bytes: &[u8], max_bytes: usize) -> Option<(Vec<u8>, usize)> {
        let mut output = Vec::new();
        let mut invalid_copy = false;
        let info = deflate::scan(bytes, max_bytes, |token| match token {
            Token::Stored(bytes) => output.extend_from_slice(bytes),
            Token::Literal(byte) => output.push(byte),
            Token::Copy { length, distance } => {
                invalid_copy |=
                    copy_back(&mut output, distance, length, max_bytes, |_| {}).is_none();
            }
        })?;
        (!invalid_copy).then_some((output, info.compressed_bytes))
    }

    /// Decodes a complete zlib-wrapped DEFLATE stream and verifies its Adler-32.
    #[cfg(feature = "pdf")]
    pub(crate) fn inflate_zlib(bytes: &[u8], max_bytes: usize) -> Option<Vec<u8>> {
        read_zlib(bytes, max_bytes).and_then(|(out, used)| (used == bytes.len()).then_some(out))
    }

    /// Reads one complete zlib stream, allowing unused bytes appended by its container.
    #[cfg(feature = "png")]
    pub(crate) fn inflate_zlib_prefix(bytes: &[u8], max_bytes: usize) -> Option<Vec<u8>> {
        read_zlib(bytes, max_bytes).map(|(out, _)| out)
    }

    #[cfg(any(feature = "pdf", feature = "png"))]
    fn read_zlib(bytes: &[u8], max_bytes: usize) -> Option<(Vec<u8>, usize)> {
        let &[cmf, flg] = bytes.get(..2)? else {
            return None;
        };
        if cmf & 15 != 8
            || cmf >> 4 > 7
            || u16::from_be_bytes([cmf, flg]) % 31 != 0
            || flg & 32 != 0
        {
            return None;
        }
        let (output, used) = inflate_with_size(bytes.get(2..)?, max_bytes)?;
        let checksum_start = used.checked_add(2)?;
        let end = checksum_start.checked_add(4)?;
        let expected = u32::from_be_bytes(bytes.get(checksum_start..end)?.try_into().ok()?);
        (crate::core::omni::checksum::adler32(&output) == expected).then_some((output, end))
    }
}

/// Inverse block transform and sample reconstruction (baseline JPEG).
#[cfg(feature = "jpeg")]
pub(crate) mod dct {
    pub(in crate::core::omni::compression) type Matrix = [[f64; 8]; 8];

    pub(crate) fn basis() -> Matrix {
        let mut basis = [[0.0; 8]; 8];
        for (spatial, row) in basis.iter_mut().enumerate() {
            for (frequency, cell) in row.iter_mut().enumerate() {
                let scale = if frequency == 0 {
                    std::f64::consts::FRAC_1_SQRT_2
                } else {
                    1.0
                };
                *cell = 0.5
                    * scale
                    * (((2 * spatial + 1) * frequency) as f64 * std::f64::consts::PI / 16.0).cos();
            }
        }
        basis
    }

    pub(crate) fn inverse(coeffs: &[i32; 64], basis: &Matrix) -> [u8; 64] {
        if coeffs[1..].iter().all(|&value| value == 0) {
            return [sample(128.0 + f64::from(coeffs[0]) / 8.0); 64];
        }
        let mut mid = [[0.0; 8]; 8];
        for v in 0..8 {
            for x in 0..8 {
                mid[v][x] = (0..8)
                    .map(|u| f64::from(coeffs[v * 8 + u]) * basis[x][u])
                    .sum();
            }
        }
        let mut output = [0; 64];
        for y in 0..8 {
            for x in 0..8 {
                let spatial: f64 = (0..8).map(|v| mid[v][x] * basis[y][v]).sum();
                output[y * 8 + x] = sample(128.0 + spatial);
            }
        }
        output
    }

    pub(crate) fn sample(value: f64) -> u8 {
        value.round().clamp(0.0, 255.0) as u8
    }
}

/// Bounded backward copies, shared by DEFLATE and WebP.
#[cfg(any(feature = "pdf", feature = "png", feature = "zip", feature = "webp"))]
pub(crate) mod lz77 {
    /// Expands a backward reference, including those that overlap their own output.
    pub(crate) fn copy_back<T: Copy>(
        output: &mut Vec<T>,
        distance: usize,
        length: usize,
        limit: usize,
        mut on_value: impl FnMut(T),
    ) -> Option<()> {
        if distance == 0 || distance > output.len() || output.len().checked_add(length)? > limit {
            return None;
        }
        for _ in 0..length {
            let value = output[output.len() - distance];
            on_value(value);
            output.push(value);
        }
        Some(())
    }

    #[cfg(test)]
    mod tests {
        use super::copy_back;

        #[test]
        fn overlapping_copy_respects_limit_and_visits_values() {
            let mut decoded = vec![1, 2];
            let mut visits = Vec::new();
            assert_eq!(
                copy_back(&mut decoded, 2, 4, 6, |x| visits.push(x)),
                Some(())
            );
            assert_eq!(decoded, [1, 2, 1, 2, 1, 2]);
            assert_eq!(visits, [1, 2, 1, 2]);
            assert!(copy_back(&mut decoded, 0, 1, 7, |_| {}).is_none());
            assert!(copy_back(&mut decoded, 7, 1, 7, |_| {}).is_none());
            assert!(copy_back(&mut decoded, 1, 1, 6, |_| {}).is_none());
            assert_eq!(decoded.len(), 6);
        }
    }
}

/// Scanline prediction shared by PNG and PDF.
#[cfg(any(feature = "pdf", feature = "png"))]
pub(crate) mod predictor {
    pub(crate) fn predict_byte(filter: u8, left: u8, above: u8, corner: u8) -> Option<u8> {
        Some(match filter {
            1 => left,
            2 => above,
            3 => ((u16::from(left) + u16::from(above)) / 2) as u8,
            4 => {
                let (a, b, c) = (left as i16, above as i16, corner as i16);
                let p = a + b - c;
                let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                if pa <= pb && pa <= pc {
                    left
                } else if pb <= pc {
                    above
                } else {
                    corner
                }
            }
            0 => 0,
            _ => return None,
        })
    }
}

/// Signed Rice residuals for predictive subframes (FLAC).
#[cfg(feature = "flac")]
pub(crate) mod rice {
    /// Reads a unary quotient and binary remainder, then unfolds the signed value.
    pub(crate) fn read_signed<B, E>(
        bits: &mut B,
        parameter: u8,
        unary: impl FnOnce(&mut B, u64) -> Result<u64, E>,
        binary: impl FnOnce(&mut B, u8) -> Result<u64, E>,
    ) -> Result<i64, E> {
        let hi = unary(bits, u64::from(u32::MAX) >> parameter)?;
        let low = binary(bits, parameter)?;
        let folded = (hi << parameter) | low;
        let magnitude = (folded >> 1) as i64;
        Ok(if folded & 1 == 0 {
            magnitude
        } else {
            -magnitude - 1
        })
    }
}

/// PackBits-style literal and repeated runs (PDF RunLengthDecode).
#[cfg(feature = "pdf")]
pub(crate) mod rle {
    pub(crate) fn unpack_runs(bytes: &[u8], max_bytes: usize) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut idx = 0usize;

        while idx < bytes.len() {
            let control = bytes[idx];
            idx += 1;

            match control {
                128 => break,
                0..=127 => {
                    let count = usize::from(control) + 1;
                    if idx + count > bytes.len() {
                        return None;
                    }
                    if out.len() + count > max_bytes {
                        return None;
                    }
                    out.extend_from_slice(&bytes[idx..idx + count]);
                    idx += count;
                }
                129..=255 => {
                    if idx >= bytes.len() {
                        return None;
                    }
                    let value = bytes[idx];
                    idx += 1;
                    let repeat = 257usize.saturating_sub(usize::from(control));
                    if out.len() + repeat > max_bytes {
                        return None;
                    }
                    out.extend(std::iter::repeat_n(value, repeat));
                }
            }
        }

        Some(out)
    }
}
