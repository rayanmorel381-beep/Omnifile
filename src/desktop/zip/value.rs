use crate::core::omni::errors::ZipError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    Stored,
    Deflated,
    Other(u16),
}

#[derive(Debug, Clone, Copy)]
pub struct ZipEntry<'a> {
    pub name: &'a str,
    pub compression: Compression,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub crc32: u32,
    pub(crate) data: &'a [u8],
}

impl<'a> ZipEntry<'a> {
    pub fn is_dir(&self) -> bool {
        self.name.ends_with('/')
    }
    pub fn compressed_data(&self) -> &'a [u8] {
        self.data
    }
    pub fn read_stored(&self) -> Result<&'a [u8], ZipError> {
        match self.compression {
            Compression::Stored => Ok(self.data),
            Compression::Deflated => Err(ZipError::Unsupported(
                "read_stored only accepts uncompressed members",
            )),
            Compression::Other(_) => Err(ZipError::Unsupported("ZIP compression method")),
        }
    }
}

pub(super) use crate::core::omni::checksum::crc32;
