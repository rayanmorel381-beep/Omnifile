use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
    cache: u64,
    available: u8,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            offset: 0,
            cache: 0,
            available: 0,
        }
    }

    pub(super) fn read(&mut self, size: u8) -> ExchangeResult<usize> {
        while self.available < size {
            let byte = *self
                .bytes
                .get(self.offset)
                .ok_or(ExchangeError::UnexpectedEof)?;
            self.cache |= u64::from(byte) << self.available;
            self.offset += 1;
            self.available += 8;
        }
        let value = self.cache & ((1u64 << size) - 1);
        self.cache >>= size;
        self.available -= size;
        Ok(value as usize)
    }
}

#[derive(Default)]
pub(super) struct Writer {
    bytes: Vec<u8>,
    cache: u64,
    available: u8,
}

impl Writer {
    pub(super) fn write(&mut self, value: usize, size: u8) {
        self.cache |= (value as u64) << self.available;
        self.available += size;
        while self.available >= 8 {
            self.bytes.push(self.cache as u8);
            self.cache >>= 8;
            self.available -= 8;
        }
    }

    pub(super) fn prefix(&mut self, code: u16, size: u8) {
        if size != 0 {
            self.write((code.reverse_bits() >> (16 - size)) as usize, size);
        }
    }

    pub(super) fn finish(mut self) -> Vec<u8> {
        if self.available != 0 {
            self.bytes.push(self.cache as u8);
        }
        self.bytes
    }
}
