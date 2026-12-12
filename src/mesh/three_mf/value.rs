use crate::desktop::zip::{ZipArchive, ZipError};

/// Opaque bytes of a THREE_MF container, not a decoded mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreeMfDocument {
    pub(super) bytes: Vec<u8>,
}

impl ThreeMfDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Reads a package part through the common ZIP/DEFLATE path, without
    /// interpreting its 3D geometry.
    pub fn read_part(&self, name: &str, max_bytes: usize) -> Result<Vec<u8>, ZipError> {
        ZipArchive::open(&self.bytes)?.read(name.trim_start_matches('/'), max_bytes)
    }
}
