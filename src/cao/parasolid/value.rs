/// Opaque bytes of a PARASOLID container, not a decoded mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParasolidDocument {
    pub(super) bytes: Vec<u8>,
}

impl ParasolidDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
