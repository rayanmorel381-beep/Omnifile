use super::{
    Compression, ZipEntry, ZipError,
    parser::{compression, section, u16, u32},
};
use std::str;

pub(super) fn parse<'a>(
    input: &'a [u8],
    directory: &'a [u8],
    offset: usize,
    central_start: usize,
) -> Result<(ZipEntry<'a>, usize), ZipError> {
    let central = section(directory, offset, 46)?;
    if central[..4] != *b"PK\x01\x02" {
        return Err(ZipError::Invalid("invalid central directory record"));
    }
    let flags = u16(central, 8)?;
    if flags & !0x080e != 0 || u16(central, 34)? != 0 {
        return Err(ZipError::Unsupported("encrypted or unsupported ZIP entry"));
    }
    let method = u16(central, 10)?;
    let checksum = u32(central, 16)?;
    let packed = u32(central, 20)?;
    let unpacked = u32(central, 24)?;
    let name_len = u16(central, 28)? as usize;
    let extra_len = u16(central, 30)? as usize;
    let comment_len = u16(central, 32)? as usize;
    let pos = offset + 46;
    let variable = section(directory, pos, name_len + extra_len + comment_len)?;
    let name = str::from_utf8(&variable[..name_len]).map_err(|_| ZipError::Utf8)?;
    if name.is_empty() || name.contains('\0') {
        return Err(ZipError::Invalid("invalid member name"));
    }
    let local_offset = u32(central, 42)? as usize;
    if [local_offset as u32, packed, unpacked].contains(&u32::MAX) {
        return Err(ZipError::Unsupported("ZIP64 entry"));
    }
    let local = section(&input[..central_start], local_offset, 30)?;
    if local[..4] != *b"PK\x03\x04" || u16(local, 6)? != flags || u16(local, 8)? != method {
        return Err(ZipError::Invalid(
            "local header disagrees with central directory",
        ));
    }
    let local_name_len = u16(local, 26)? as usize;
    let local_extra_len = u16(local, 28)? as usize;
    let header_end = local_offset + 30;
    let local_name = section(&input[..central_start], header_end, local_name_len)?;
    if local_name != name.as_bytes() {
        return Err(ZipError::Invalid("local member name differs"));
    }
    if flags & 8 == 0
        && (u32(local, 14)? != checksum || u32(local, 18)? != packed || u32(local, 22)? != unpacked)
    {
        return Err(ZipError::Invalid("local entry size or CRC differs"));
    }
    let data = section(
        &input[..central_start],
        header_end + local_name_len + local_extra_len,
        packed as usize,
    )?;
    if method == 0 && packed != unpacked {
        return Err(ZipError::Invalid("invalid stored member length"));
    }
    Ok((
        ZipEntry {
            name,
            compression: compression(method),
            compressed_size: packed,
            uncompressed_size: unpacked,
            crc32: checksum,
            data,
        },
        pos + variable.len(),
    ))
}

impl ZipEntry<'_> {
    /// Inspects the DEFLATE block structure and counts output bytes without inflating them.
    /// This does not verify the CRC of the decoded contents.
    pub fn deflate_info(&self, max_bytes: usize) -> Result<super::DeflateInfo, ZipError> {
        if self.compression != Compression::Deflated {
            return Err(ZipError::Unsupported("member is not DEFLATE-compressed"));
        }
        let expected = self.uncompressed_size as usize;
        if expected > max_bytes {
            return Err(ZipError::Unsupported("member exceeds inspection limit"));
        }
        crate::core::omni::compression::reader::deflate::inspect(self.data, expected)
            .filter(|info| {
                info.compressed_bytes == self.data.len() && info.uncompressed_bytes == expected
            })
            .ok_or(ZipError::Invalid("invalid or oversized DEFLATE member"))
    }

    pub(super) fn read(&self, max_bytes: usize) -> Result<Vec<u8>, ZipError> {
        let expected = self.uncompressed_size as usize;
        if expected > max_bytes {
            return Err(ZipError::Unsupported("member exceeds decompression limit"));
        }
        let bytes = match self.compression {
            Compression::Stored => self.data.to_vec(),
            Compression::Deflated => {
                crate::core::omni::compression::decompress::deflate::inflate(self.data, expected)
                    .ok_or(ZipError::Invalid("invalid or oversized DEFLATE member"))?
            }
            Compression::Other(_) => return Err(ZipError::Unsupported("ZIP compression method")),
        };
        if bytes.len() != expected || super::value::crc32(&bytes) != self.crc32 {
            return Err(ZipError::Invalid("ZIP member size or CRC mismatch"));
        }
        Ok(bytes)
    }
}
