use crate::core::omni::errors::{ExchangeError, ExchangeResult};

use crate::core::omni::compression::reader::huffman::Ranges;

pub(super) struct Huffman {
    ranges: Ranges,
    symbols: Vec<u8>,
}

impl Huffman {
    pub fn new(count: [u8; 16], symbols: &[u8]) -> ExchangeResult<Self> {
        let mut counts = [0; 17];
        for (out, input) in counts[1..].iter_mut().zip(count) {
            *out = u16::from(input);
        }
        const INVALID: ExchangeError = ExchangeError::Invalid("invalid JPEG Huffman prefix table");
        let ranges = Ranges::new(counts).ok_or(INVALID)?;
        // JPEG reserves the all-one code for byte-alignment padding.
        if (1..=16).any(|d| ranges.first[d] + u32::from(counts[d]) == 1 << d) {
            return Err(INVALID);
        }
        let used = ranges.offset[16] + usize::from(counts[16]);
        if used == 0 || used > 256 || used != symbols.len() {
            return Err(ExchangeError::Invalid("invalid JPEG Huffman symbol count"));
        }
        Ok(Self {
            ranges,
            symbols: symbols.to_vec(),
        })
    }

    pub fn read(&self, stream: &mut BitReader<'_>) -> ExchangeResult<u8> {
        self.ranges
            .symbol_index(
                16,
                ExchangeError::Invalid("unknown JPEG Huffman code"),
                || stream.bits(1),
            )
            .map(|index| self.symbols[index])
    }
}

pub(super) struct BitReader<'a> {
    data: &'a [u8],
    current: u8,
    remaining: u8,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            current: 0,
            remaining: 0,
        }
    }

    pub fn bits(&mut self, length: u8) -> ExchangeResult<u32> {
        let mut result = 0;
        for _ in 0..length {
            if self.remaining == 0 {
                self.current = take_byte(&mut self.data)?;
                if self.current == 0xff && take_byte(&mut self.data)? != 0 {
                    return Err(ExchangeError::Invalid(
                        "unexpected marker inside JPEG entropy",
                    ));
                }
                self.remaining = 8;
            }
            self.remaining -= 1;
            result = (result << 1) | u32::from((self.current >> self.remaining) & 1);
        }
        Ok(result)
    }

    pub fn signed(&mut self, length: u8) -> ExchangeResult<i32> {
        if length == 0 {
            return Ok(0);
        }
        let bits = self.bits(length)? as i32;
        Ok(if bits < 1 << (length - 1) {
            bits + 1 - (1 << length)
        } else {
            bits
        })
    }

    pub fn marker(&mut self) -> ExchangeResult<u8> {
        self.remaining = 0;
        marker(&mut self.data)
    }
}

pub(super) fn take_byte(data: &mut &[u8]) -> ExchangeResult<u8> {
    let (&byte, rest) = data.split_first().ok_or(ExchangeError::UnexpectedEof)?;
    *data = rest;
    Ok(byte)
}

pub(super) fn marker(data: &mut &[u8]) -> ExchangeResult<u8> {
    if take_byte(data)? != 0xff {
        return Err(ExchangeError::Invalid("expected a JPEG marker"));
    }
    loop {
        let byte = take_byte(data)?;
        if byte != 0xff {
            return Ok(byte);
        }
    }
}
