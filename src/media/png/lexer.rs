use crate::core::omni::checksum::crc32;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

pub(super) struct Cursor<'a>(&'a [u8]);

pub(super) struct Chunk<'a> {
    pub tag: [u8; 4],
    pub data: &'a [u8],
}

impl<'a> Cursor<'a> {
    pub(super) fn new(input: &'a [u8]) -> ExchangeResult<Self> {
        input
            .strip_prefix(SIGNATURE)
            .map(Self)
            .ok_or(ExchangeError::Invalid("invalid PNG signature"))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn next(&mut self) -> ExchangeResult<Chunk<'a>> {
        let header = self
            .0
            .get(..8)
            .ok_or(ExchangeError::Invalid("truncated PNG chunk"))?;
        let size = u32::from_be_bytes(header[..4].try_into().unwrap());
        if size > i32::MAX as u32 {
            return Err(ExchangeError::Invalid("invalid PNG chunk length"));
        }
        let tag: [u8; 4] = header[4..].try_into().unwrap();
        if !tag.iter().all(u8::is_ascii_alphabetic) {
            return Err(ExchangeError::Invalid("invalid PNG chunk name"));
        }
        let end = 8 + size as usize;
        let chunk = self
            .0
            .get(..end + 4)
            .ok_or(ExchangeError::Invalid("truncated PNG chunk data"))?;
        let wanted = u32::from_be_bytes(chunk[end..].try_into().unwrap());
        let data = &chunk[8..end];
        if crc32(&chunk[4..end]) != wanted {
            return Err(ExchangeError::Invalid("incorrect PNG chunk CRC"));
        }
        self.0 = &self.0[end + 4..];
        Ok(Chunk { tag, data })
    }
}
