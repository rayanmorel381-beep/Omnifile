use crate::core::omni::geometry::GeometryDocument;

/// Native bytes of a IGES container and geometry decoded by the supported subset.
#[derive(Clone, Debug, PartialEq)]
pub struct IgesDocument {
    pub(super) bytes: Vec<u8>,
    pub(super) geometry: GeometryDocument,
}

impl IgesDocument {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn geometry(&self) -> &GeometryDocument {
        &self.geometry
    }
}
