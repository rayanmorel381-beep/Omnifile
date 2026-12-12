use crate::core::omni::geometry::GeometryDocument;

/// Native bytes of a STEP container and geometry decoded by the supported subset.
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
