#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GltfDocument {
    pub(super) bytes: Vec<u8>,
}

impl GltfDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
