use crate::api::{ExchangeError, ExchangeResult};
use std::collections::BTreeMap;

pub(super) const BAD: ExchangeError = ExchangeError::Invalid("invalid or truncated classic TIFF");
pub(super) const UNSUPPORTED: ExchangeError =
    ExchangeError::Invalid("unsupported TIFF layout or sample encoding");

type Tags<'a> = BTreeMap<u16, Entry<'a>>;

pub(super) struct Directory<'a> {
    data: &'a [u8],
    little: bool,
    tags: Tags<'a>,
}

struct Entry<'a> {
    kind: u16,
    count: usize,
    slot: &'a [u8],
}

impl<'a> Directory<'a> {
    pub(super) fn open(data: &'a [u8]) -> ExchangeResult<Self> {
        let little = match data.get(..4) {
            Some(b"II*\0") => true,
            Some(b"MM\0*") => false,
            _ => return Err(BAD),
        };
        let mut dir = Self {
            data,
            little,
            tags: BTreeMap::new(),
        };
        let offset = dir.u32(data.get(4..8).ok_or(BAD)?) as usize;
        if offset < 8 {
            return Err(BAD);
        }
        let count = dir.u16(dir.slice(offset, 2)?) as usize;
        if count == 0 || count > 4096 {
            return Err(BAD);
        }
        let items = dir.slice(offset.checked_add(2).ok_or(BAD)?, count * 12 + 4)?;
        if dir.u32(&items[count * 12..]) != 0 {
            return Err(UNSUPPORTED);
        }
        for item in items[..count * 12].chunks_exact(12) {
            let tag = dir.u16(item);
            let kind = dir.u16(&item[2..]);
            let entry = Entry {
                kind,
                count: dir.u32(&item[4..]) as usize,
                slot: &item[8..12],
            };
            if dir.tags.insert(tag, entry).is_some() {
                return Err(BAD);
            }
        }
        Ok(dir)
    }

    pub(super) fn slice(&self, start: usize, len: usize) -> ExchangeResult<&'a [u8]> {
        self.data
            .get(start..start.checked_add(len).ok_or(BAD)?)
            .ok_or(BAD)
    }

    pub(super) fn get(&self, tag: u16) -> ExchangeResult<Option<Vec<u32>>> {
        let Some(entry) = self.tags.get(&tag) else {
            return Ok(None);
        };
        let width = match entry.kind {
            3 => 2,
            4 => 4,
            _ => return Err(UNSUPPORTED),
        };
        if entry.count == 0 || entry.count > 16_777_216 {
            return Err(BAD);
        }
        let len = entry.count.checked_mul(width).ok_or(BAD)?;
        let bytes = if len <= 4 {
            &entry.slot[..len]
        } else {
            self.slice(self.u32(entry.slot) as usize, len)?
        };
        Ok(Some(
            bytes
                .chunks_exact(width)
                .map(|part| {
                    if width == 2 {
                        u32::from(self.u16(part))
                    } else {
                        self.u32(part)
                    }
                })
                .collect(),
        ))
    }

    pub(super) fn single(&self, tag: u16, default: Option<u32>) -> ExchangeResult<u32> {
        let Some(entry) = self.tags.get(&tag) else {
            return default.ok_or(BAD);
        };
        if entry.count != 1 {
            return Err(BAD);
        }
        match entry.kind {
            3 => Ok(u32::from(self.u16(entry.slot))),
            4 => Ok(self.u32(entry.slot)),
            _ => Err(UNSUPPORTED),
        }
    }

    fn u16(&self, bytes: &[u8]) -> u16 {
        let word = [bytes[0], bytes[1]];
        if self.little {
            u16::from_le_bytes(word)
        } else {
            u16::from_be_bytes(word)
        }
    }

    fn u32(&self, bytes: &[u8]) -> u32 {
        let word = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if self.little {
            u32::from_le_bytes(word)
        } else {
            u32::from_be_bytes(word)
        }
    }
}
