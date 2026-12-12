use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::GeometryDocument;
pub fn write(document: &GeometryDocument) -> ExchangeResult<Vec<u8>> {
    let mesh = document
        .parts
        .iter()
        .find_map(|p| p.mesh.as_ref())
        .ok_or(ExchangeError::Invalid("document has no mesh"))?;
    let mut out = String::from("0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    for tri in mesh.indices.chunks(2) {
        if tri.len() != 2 {
            continue;
        }
        let a = mesh
            .vertices
            .get(tri[0] as usize)
            .ok_or(ExchangeError::Invalid("DXF index out of range"))?;
        let b = mesh
            .vertices
            .get(tri[1] as usize)
            .ok_or(ExchangeError::Invalid("DXF index out of range"))?;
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
    out.push_str("0\nENDSEC\n0\nEOF\n");
    Ok(out.into_bytes())
}
