/// Opaque bytes of a BREP container, not a decoded mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrepDocument {
    pub(super) bytes: Vec<u8>,
}

impl BrepDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
