use super::PlyDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::{GeometryDocument, MeshTopology};
use std::fmt::Write as _;

pub fn write(document: &PlyDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}

pub fn write_geometry(document: &GeometryDocument) -> ExchangeResult<Vec<u8>> {
    let mesh = document
        .parts
        .iter()
        .find_map(|part| part.mesh.as_ref())
        .ok_or(ExchangeError::Invalid("document has no mesh"))?;
    if mesh.topology != MeshTopology::Triangles || mesh.indices.len() % 3 != 0 {
        return Err(ExchangeError::Unsupported(
            "PLY export requires triangle topology",
        ));
    }
    if mesh
        .indices
        .iter()
        .any(|&i| i as usize >= mesh.vertices.len())
    {
        return Err(ExchangeError::Invalid("invalid PLY face index"));
    }
    let mut out = String::new();
    writeln!(out, "ply\nformat ascii 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nelement face {}\nproperty list uchar int vertex_indices\nend_header", mesh.vertices.len(), mesh.indices.len() / 3).unwrap();
    for vertex in &mesh.vertices {
        if !vertex.position.iter().all(|value| value.is_finite()) {
            return Err(ExchangeError::Invalid("non-finite PLY vertex"));
        }
        writeln!(
            out,
            "{} {} {}",
            vertex.position[0], vertex.position[1], vertex.position[2]
        )
        .unwrap();
    }
    for face in mesh.indices.chunks_exact(3) {
        writeln!(out, "3 {} {} {}", face[0], face[1], face[2]).unwrap();
    }
    Ok(out.into_bytes())
}
