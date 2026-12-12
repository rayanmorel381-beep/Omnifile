use crate::core::omni::errors::{ExchangeError, ExchangeResult};

use super::entropy::{Huffman, take_byte};
use super::types::{Quant, ZIGZAG};

pub(super) fn quantization(
    mut segment: &[u8],
    tables: &mut [Option<Quant>; 4],
) -> ExchangeResult<()> {
    while !segment.is_empty() {
        let spec = take_byte(&mut segment)?;
        if spec >> 4 != 0 {
            return Err(ExchangeError::Unsupported(
                "16-bit JPEG quantization tables are not supported",
            ));
        }
        let dst = tables
            .get_mut(usize::from(spec))
            .ok_or(ExchangeError::Invalid(
                "invalid JPEG quantization table selector",
            ))?;
        let mut table = [0; 64];
        for index in ZIGZAG {
            let item = take_byte(&mut segment)?;
            if item == 0 {
                return Err(ExchangeError::Invalid("zero in JPEG quantization table"));
            }
            table[index] = item;
        }
        *dst = Some(table);
    }
    Ok(())
}

pub(super) fn huffman(
    mut segment: &[u8],
    dc: &mut [Option<Huffman>; 2],
    ac: &mut [Option<Huffman>; 2],
) -> ExchangeResult<()> {
    while !segment.is_empty() {
        let spec = take_byte(&mut segment)?;
        let tables = match spec >> 4 {
            0 => &mut *dc,
            1 => &mut *ac,
            _ => return Err(ExchangeError::Invalid("invalid JPEG Huffman table class")),
        };
        let dst = tables
            .get_mut(usize::from(spec & 15))
            .ok_or(ExchangeError::Invalid(
                "invalid JPEG Huffman table selector",
            ))?;
        let (counts, remaining) = segment
            .split_at_checked(16)
            .ok_or(ExchangeError::UnexpectedEof)?;
        let mut fixed = [0; 16];
        fixed.copy_from_slice(counts);
        let n = counts.iter().map(|&item| usize::from(item)).sum();
        let (symbols, rest) = remaining
            .split_at_checked(n)
            .ok_or(ExchangeError::UnexpectedEof)?;
        if symbols.iter().any(|&item| {
            if spec >> 4 == 0 {
                item > 11
            } else {
                item != 0 && item != 0xf0 && !matches!(item & 15, 1..=10)
            }
        }) {
            return Err(ExchangeError::Invalid(
                "JPEG Huffman symbol is outside baseline limits",
            ));
        }
        *dst = Some(Huffman::new(fixed, symbols)?);
        segment = rest;
    }
    Ok(())
}
