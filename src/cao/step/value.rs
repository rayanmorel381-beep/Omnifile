use crate::core::omni::geometry::GeometryDocument;

#[derive(Clone, Debug, PartialEq)]
pub struct StepDocument {
    pub(super) bytes: Vec<u8>,
    pub(super) geometry: GeometryDocument,
}

impl StepDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn geometry(&self) -> &GeometryDocument {
        &self.geometry
    }
}
