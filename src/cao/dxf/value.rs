use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, Unit, Vertex};
pub(crate) fn document(mesh: Mesh) -> GeometryDocument {
    GeometryDocument {
        unit: Unit::Unspecified,
        parts: vec![GeometryPart {
            id: "dxf".into(),
            name: "DXF entities".into(),
            mesh: Some(mesh),
            ..Default::default()
        }],
        ..Default::default()
    }
}
pub(crate) fn vertex(p: [f64; 3]) -> Vertex {
    Vertex {
        position: p,
        ..Default::default()
    }
}
