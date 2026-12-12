/// Opaque bytes of a FBX container, not a decoded mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FbxDocument {
    pub(super) bytes: Vec<u8>,
}

impl FbxDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
