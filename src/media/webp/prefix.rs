use super::bits::Reader;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) const ORDER: [usize; 19] = [
    17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
];
const INVALID: ExchangeError = ExchangeError::Invalid("invalid WebP prefix tree");

use crate::core::omni::compression::reader::huffman::Ranges;

pub(super) struct Prefix {
    symbols: Vec<u16>,
    ranges: Ranges,
}

impl Prefix {
    fn new(lengths: &[u8]) -> ExchangeResult<Self> {
        let mut counts = [0u16; 17];
        for &length in lengths {
            if length != 0 {
                counts[length as usize] += 1;
            }
        }
        let len = counts.iter().sum::<u16>() as usize;
        if len == 0 || (len == 1 && counts[1] != 1) {
            return Err(INVALID);
        }
        let ranges = Ranges::new(counts).ok_or(INVALID)?;
        if len != 1 && ranges.first[15] + u32::from(counts[15]) != 1 << 15 {
            return Err(INVALID);
        }
        let mut next = ranges.offset;
        let mut symbols = vec![0; len];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                let slot = &mut next[length as usize];
                symbols[*slot] = symbol as u16;
                *slot += 1;
            }
        }
        Ok(Self { symbols, ranges })
    }

    pub(super) fn symbol(&self, reader: &mut Reader<'_>) -> ExchangeResult<usize> {
        if self.symbols.len() == 1 {
            return Ok(self.symbols[0] as usize);
        }
        self.ranges
            .symbol_index(15, INVALID, || Ok(reader.read(1)? as u32))
            .map(|index| self.symbols[index] as usize)
    }

    pub(super) fn read(reader: &mut Reader<'_>, alphabet: usize) -> ExchangeResult<Self> {
        let mut lengths = vec![0; alphabet];
        if reader.read(1)? != 0 {
            let count = reader.read(1)? + 1;
            let size = 1 + 7 * reader.read(1)? as u8;
            let first = reader.read(size)?;
            *lengths.get_mut(first).ok_or(INVALID)? = 1;
            if count == 2 {
                let second = reader.read(8)?;
                *lengths.get_mut(second).ok_or(INVALID)? = 1;
            }
        } else {
            Self::read_lengths(reader, &mut lengths)?;
        }
        Self::new(&lengths)
    }

    fn read_lengths(reader: &mut Reader<'_>, lengths: &mut [u8]) -> ExchangeResult<()> {
        let mut alphabet = [0; 19];
        let count = 4 + reader.read(4)?;
        for &symbol in &ORDER[..count] {
            alphabet[symbol] = reader.read(3)? as u8;
        }
        let tree = Self::new(&alphabet)?;
        let max_codes = if reader.read(1)? == 0 {
            lengths.len()
        } else {
            let size = 2 + 2 * reader.read(3)? as u8;
            2 + reader.read(size)?
        };
        if max_codes > lengths.len() {
            return Err(INVALID);
        }
        let mut offset = 0;
        let mut last = 8;
        for _ in 0..max_codes {
            if offset == lengths.len() {
                break;
            }
            let (value, repeat) = match tree.symbol(reader)? {
                symbol @ 0..=15 => {
                    if symbol != 0 {
                        last = symbol as u8;
                    }
                    (symbol as u8, 1)
                }
                16 => (last, 3 + reader.read(2)?),
                17 => (0, 3 + reader.read(3)?),
                18 => (0, 11 + reader.read(7)?),
                _ => return Err(INVALID),
            };
            lengths
                .get_mut(offset..offset + repeat)
                .ok_or(INVALID)?
                .fill(value);
            offset += repeat;
        }
        Ok(())
    }
}
