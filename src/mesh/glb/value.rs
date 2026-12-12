/// Opaque bytes of a GLB container, not a decoded mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlbDocument {
    pub(super) bytes: Vec<u8>,
}

impl GlbDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
