use super::{ZipError, value::crc32};
use std::collections::BTreeSet;

fn short(out: &mut Vec<u8>, n: u16) {
    out.extend_from_slice(&n.to_le_bytes());
}
fn long(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_le_bytes());
}
fn offset(out: &[u8]) -> Result<u32, ZipError> {
    u32::try_from(out.len()).map_err(|_| ZipError::Unsupported("ZIP64 output"))
}

struct MemberHeader {
    crc: u32,
    compressed: u32,
    size: u32,
    name_len: u16,
    ascii: bool,
    method: u16,
}

fn common(out: &mut Vec<u8>, header: &MemberHeader) {
    short(out, 20); // ZIP version needed
    short(out, if header.ascii { 0 } else { 0x0800 });
    short(out, header.method);
    short(out, 0); // DOS time
    short(out, 33); // 1980-01-01
    long(out, header.crc);
    long(out, header.compressed);
    long(out, header.size);
    short(out, header.name_len);
    short(out, 0); // extra length
}

/// Writes named, uncompressed ZIP members in caller order, without filesystem access.
pub fn write_stored_zip(files: &[(&str, &[u8])]) -> Result<Vec<u8>, ZipError> {
    write_zip(files, false)
}

/// Writes ZIP members using DEFLATE where it reduces their size.
pub fn write_deflated_zip(files: &[(&str, &[u8])]) -> Result<Vec<u8>, ZipError> {
    write_zip(files, true)
}

fn write_zip(files: &[(&str, &[u8])], compress: bool) -> Result<Vec<u8>, ZipError> {
    if files.len() > 16_384 {
        return Err(ZipError::Unsupported("too many entries"));
    }
    let mut names = BTreeSet::new();
    let mut archive = Vec::new();
    let mut central = Vec::new();
    for &(name, data) in files {
        if name.is_empty() || name.contains(['\0', '\\']) || !names.insert(name) {
            return Err(ZipError::Invalid("invalid or duplicate member name"));
        }
        let len = u16::try_from(name.len()).map_err(|_| ZipError::Invalid("long member name"))?;
        let size = u32::try_from(data.len()).map_err(|_| ZipError::Unsupported("ZIP64 output"))?;
        const MAX_ARCHIVE: usize = 256 * 1024 * 1024;
        if data.len() > MAX_ARCHIVE {
            return Err(ZipError::Unsupported("member exceeds 256 MiB"));
        }
        let compressed = if compress {
            crate::core::omni::compression::compress::deflate::deflate_if_smaller(data)
        } else {
            None
        };
        let payload = compressed.as_deref().unwrap_or(data);
        if archive.len() + central.len() + 76 + 2 * name.len() + payload.len() > MAX_ARCHIVE - 22 {
            return Err(ZipError::Unsupported("archive exceeds 256 MiB"));
        }
        let pos = offset(&archive)?;
        let header = MemberHeader {
            crc: crc32(data),
            compressed: u32::try_from(payload.len())
                .map_err(|_| ZipError::Unsupported("ZIP64 output"))?,
            size,
            name_len: len,
            ascii: name.is_ascii(),
            method: if compressed.is_some() { 8 } else { 0 },
        };
        archive.extend_from_slice(b"PK\x03\x04");
        common(&mut archive, &header);
        archive.extend_from_slice(name.as_bytes());
        archive.extend_from_slice(payload);

        central.extend_from_slice(b"PK\x01\x02");
        short(&mut central, 20);
        common(&mut central, &header);
        short(&mut central, 0); // comment length
        short(&mut central, 0); // disk
        short(&mut central, 0); // internal attributes
        long(&mut central, 0); // external attributes
        long(&mut central, pos);
        central.extend_from_slice(name.as_bytes());
    }
    let start = offset(&archive)?;
    let size = offset(&central)?;
    archive.extend_from_slice(&central);
    archive.extend_from_slice(b"PK\x05\x06");
    short(&mut archive, 0);
    short(&mut archive, 0);
    short(&mut archive, files.len() as u16);
    short(&mut archive, files.len() as u16);
    long(&mut archive, size);
    long(&mut archive, start);
    short(&mut archive, 0);
    Ok(archive)
}
