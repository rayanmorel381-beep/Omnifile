use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::GeometryDocument;
pub fn write(document: &GeometryDocument) -> ExchangeResult<Vec<u8>> {
    let mut count = 0usize;
    let mut out = String::from("0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    for mesh in document.parts.iter().filter_map(|part| part.mesh.as_ref()) {
        if mesh.topology != crate::api::MeshTopology::Lines || mesh.indices.len() % 2 != 0 {
            return Err(ExchangeError::Invalid(
                "DXF export requires pairs of line indices",
            ));
        }
        count += mesh.indices.len();
        if count > 250_000 {
            return Err(ExchangeError::Invalid("DXF vertex limit exceeded"));
        }
        for tri in mesh.indices.chunks_exact(2) {
            let a = mesh
                .vertices
                .get(tri[0] as usize)
                .ok_or(ExchangeError::Invalid("DXF index out of range"))?;
            let b = mesh
                .vertices
                .get(tri[1] as usize)
                .ok_or(ExchangeError::Invalid("DXF index out of range"))?;
            if a.position.iter().chain(&b.position).any(|n| !n.is_finite()) {
                return Err(ExchangeError::Invalid("invalid DXF coordinate"));
            }
            out.push_str(&format!(
                "0\nLINE\n8\n0\n10\n{}\n20\n{}\n30\n{}\n11\n{}\n21\n{}\n31\n{}\n",
                a.position[0],
                a.position[1],
                a.position[2],
                b.position[0],
                b.position[1],
                b.position[2]
            ))
        }
    }
    if count == 0 {
        return Err(ExchangeError::Invalid("document has no lines"));
    }
    out.push_str("0\nENDSEC\n0\nEOF\n");
    Ok(out.into_bytes())
}
