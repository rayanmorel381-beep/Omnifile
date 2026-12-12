use super::parser::bad;
use crate::api::ConvertError;

pub(super) struct Reader<'a> {
    input: &'a [u8],
    byte: usize,
    bit: u8,
}

impl<'a> Reader<'a> {
    pub(super) fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            byte: 0,
            bit: 0,
        }
    }

    pub(super) fn read(&mut self, n: u8) -> Result<u64, ConvertError> {
        let mut out = 0;
        for _ in 0..n {
            let b = *self
                .input
                .get(self.byte)
                .ok_or_else(|| bad("truncated bitstream"))?;
            out = (out << 1) | u64::from((b >> (7 - self.bit)) & 1);
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.byte += 1;
            }
        }
        Ok(out)
    }

    pub(super) fn signed(&mut self, n: u8) -> Result<i64, ConvertError> {
        if n == 0 {
            return Ok(0);
        }
        let raw = self.read(n)?;
        Ok(((raw << (64 - n)) as i64) >> (64 - n))
    }

    pub(super) fn unary(&mut self, limit: u64) -> Result<u64, ConvertError> {
        let mut count = 0;
        loop {
            if self.bit == 0 && self.input.get(self.byte) == Some(&0) {
                count += 8;
                self.byte += 1;
            } else if self.read(1)? != 0 {
                return Ok(count);
            } else {
                count += 1;
            }
            if count > limit {
                return Err(bad("unary code exceeds limit"));
            }
        }
    }

    pub(super) fn finish(mut self) -> Result<usize, ConvertError> {
        if self.bit != 0 && self.read(8 - self.bit)? != 0 {
            return Err(bad("nonzero frame padding"));
        }
        Ok(self.byte)
    }
}

pub(super) struct Writer<'a> {
    out: &'a mut Vec<u8>,
    bit: u8,
}

impl<'a> Writer<'a> {
    pub(super) fn new(out: &'a mut Vec<u8>) -> Self {
        Self { out, bit: 0 }
    }

    pub(super) fn write(&mut self, value: u64, n: u8) {
        for shift in (0..n).rev() {
            if self.bit == 0 {
                self.out.push(0);
            }
            let last = self.out.last_mut().unwrap();
            *last |= (((value >> shift) & 1) as u8) << (7 - self.bit);
            self.bit = (self.bit + 1) % 8;
        }
    }
}

pub(super) fn crc8(bytes: &[u8]) -> u8 {
    let mut value = 0u8;
    for &byte in bytes {
        value ^= byte;
        for _ in 0..8 {
            value = (value << 1) ^ if value & 0x80 == 0 { 0 } else { 7 };
        }
    }
    value
}

pub(super) fn crc16(bytes: &[u8]) -> u16 {
    let mut value = 0u16;
    for &byte in bytes {
        value ^= u16::from(byte) << 8;
        for _ in 0..8 {
            value = (value << 1) ^ if value & 0x8000 == 0 { 0 } else { 0x8005 };
        }
    }
    value
}
