use crate::api::ConvertError;
use crate::core::omni::errors::invalid_mp4 as invalid;

pub(super) fn be32(data: &[u8], at: usize) -> Result<u32, ConvertError> {
    Ok(u32::from_be_bytes(four(data, at)?))
}

pub(super) fn four(data: &[u8], at: usize) -> Result<[u8; 4], ConvertError> {
    data.get(at..at.saturating_add(4))
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| invalid("truncated 32-bit field"))
}

pub(super) fn be64(data: &[u8], at: usize) -> Result<u64, ConvertError> {
    let bytes = data
        .get(at..at.saturating_add(8))
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| invalid("truncated 64-bit field"))?;
    Ok(u64::from_be_bytes(bytes))
}

pub(super) fn count(data: &[u8], at: usize, width: usize) -> Result<usize, ConvertError> {
    let n = be32(data, at)? as usize;
    if n > super::value::MAX_ENTRIES
        || at.checked_add(4).and_then(|x| x.checked_add(n * width)) != Some(data.len())
    {
        return Err(invalid("invalid table length"));
    }
    Ok(n)
}

pub(super) struct BoxView<'a> {
    pub kind: [u8; 4],
    pub start: usize,
    pub data: &'a [u8],
}

pub(super) struct Boxes<'a> {
    pub offset: usize,
    bytes: &'a [u8],
}

impl<'a> Boxes<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { offset: 0, bytes }
    }

    pub fn next(&mut self) -> Result<Option<BoxView<'a>>, ConvertError> {
        let start = self.offset;
        let rem = &self.bytes[start..];
        if rem.is_empty() {
            return Ok(None);
        }
        let kind = four(rem, 4)?;
        let (size, head) = match be32(rem, 0)? {
            0 => (rem.len(), 8),
            1 => (
                usize::try_from(be64(rem, 8)?).map_err(|_| invalid("box too large"))?,
                16,
            ),
            n => (n as usize, 8),
        };
        if size < head || size > rem.len() {
            return Err(invalid("invalid box length"));
        }
        self.offset += size;
        Ok(Some(BoxView {
            kind,
            start: start + head,
            data: &rem[head..size],
        }))
    }
}
