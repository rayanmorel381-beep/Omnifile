use super::{Compression, ZipEntry, ZipError};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct ZipArchive<'a> {
    input: &'a [u8],
    entries: Vec<ZipEntry<'a>>,
}

impl<'a> ZipArchive<'a> {
    pub fn open(input: &'a [u8]) -> Result<Self, ZipError> {
        const MAX_ARCHIVE: usize = 256 * 1024 * 1024;
        if input.len() > MAX_ARCHIVE {
            return Err(ZipError::Unsupported("archive exceeds 256 MiB"));
        }
        let eocd = find_eocd(input)?;
        let end = section(input, eocd, 22)?;
        let count = u16(end, 10)? as usize;
        if u16(end, 4)? != 0
            || u16(end, 6)? != 0
            || u16(end, 8)? as usize != count
            || count > 16_384
        {
            return Err(ZipError::Unsupported(
                "split archive, ZIP64 or too many entries",
            ));
        }
        let central_start = u32(end, 16)? as usize;
        let size = u32(end, 12)? as usize;
        let central_end = central_start
            .checked_add(size)
            .ok_or(ZipError::UnexpectedEof)?;
        if central_end != eocd {
            return Err(ZipError::Invalid("invalid central directory bounds"));
        }
        let directory = section(input, central_start, size)?;
        let mut entries = Vec::with_capacity(count);
        let mut names = BTreeSet::new();
        let mut p = 0;
        for _ in 0..count {
            let (entry, next) = super::entry::parse(input, directory, p, central_start)?;
            if !names.insert(entry.name) {
                return Err(ZipError::Invalid("duplicate ZIP member name"));
            }
            entries.push(entry);
            p = next;
        }
        if p != directory.len() {
            return Err(ZipError::Invalid("central directory count mismatch"));
        }
        Ok(Self { input, entries })
    }

    pub fn entries(&self) -> &[ZipEntry<'a>] {
        &self.entries
    }
    pub fn bytes(&self) -> &'a [u8] {
        self.input
    }

    /// Reads an in-memory member, with the caller's cap applied before decompression.
    pub fn read(&self, name: &str, max_bytes: usize) -> Result<Vec<u8>, ZipError> {
        self.entries
            .iter()
            .find(|entry| entry.name == name)
            .ok_or(ZipError::Invalid("missing ZIP member"))?
            .read(max_bytes)
    }
}

fn find_eocd(bytes: &[u8]) -> Result<usize, ZipError> {
    if bytes.len() < 22 {
        return Err(ZipError::UnexpectedEof);
    }
    for p in (bytes.len().saturating_sub(65_557)..=bytes.len() - 22).rev() {
        if bytes[p..p + 4] == *b"PK\x05\x06" && p + 22 + u16(bytes, p + 20)? as usize == bytes.len()
        {
            return Ok(p);
        }
    }
    Err(ZipError::Invalid("end of central directory not found"))
}

pub(super) fn section(bytes: &[u8], start: usize, length: usize) -> Result<&[u8], ZipError> {
    let end = start.checked_add(length).ok_or(ZipError::UnexpectedEof)?;
    bytes.get(start..end).ok_or(ZipError::UnexpectedEof)
}

pub(super) fn u16(bytes: &[u8], i: usize) -> Result<u16, ZipError> {
    Ok(u16::from_le_bytes(
        section(bytes, i, 2)?.try_into().unwrap(),
    ))
}
pub(super) fn u32(bytes: &[u8], i: usize) -> Result<u32, ZipError> {
    Ok(u32::from_le_bytes(
        section(bytes, i, 4)?.try_into().unwrap(),
    ))
}

pub(super) fn compression(method: u16) -> Compression {
    match method {
        0 => Compression::Stored,
        8 => Compression::Deflated,
        other => Compression::Other(other),
    }
}
