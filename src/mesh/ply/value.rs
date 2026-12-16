#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlyDocument {
    pub(super) bytes: Vec<u8>,
}

impl PlyDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
