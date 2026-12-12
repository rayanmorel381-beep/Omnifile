use std::fmt::Write as _;

use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryDocument, MeshTopology},
};

pub fn write(document: &GeometryDocument) -> ExchangeResult<Vec<u8>> {
    let mut out = String::new();
    let mut offset = 1_u64;
    let mut wrote = false;
    for part in &document.parts {
        let Some(mesh) = &part.mesh else { continue };
        if mesh.vertices.is_empty() {
            continue;
        }
        if mesh.topology == MeshTopology::Lines {
            return Err(ExchangeError::Unsupported(
                "OBJ line export is not implemented",
            ));
        }
        let name = part.name.replace(['\n', '\r', '#'], "_");
        writeln!(out, "o {}", if name.is_empty() { "mesh" } else { &name }).unwrap();
        for v in &mesh.vertices {
            if !v
                .position
                .iter()
                .chain(&v.uv)
                .chain(&v.normal)
                .all(|n| n.is_finite())
            {
                return Err(ExchangeError::Invalid("non-finite OBJ vertex"));
            }
            let [x, y, z] = v.position;
            let [u, v_coord] = v.uv;
            let [nx, ny, nz] = v.normal;
            writeln!(out, "v {x} {y} {z}\nvt {u} {v_coord}\nvn {nx} {ny} {nz}").unwrap();
        }
        if mesh.topology == MeshTopology::Triangles {
            if mesh.indices.len() % 3 != 0
                || mesh
                    .indices
                    .iter()
                    .any(|&i| i as usize >= mesh.vertices.len())
            {
                return Err(ExchangeError::Invalid("invalid OBJ triangle indices"));
            }
            for tri in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| offset + u64::from(i));
                writeln!(out, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}").unwrap();
            }
        }
        offset += mesh.vertices.len() as u64;
        wrote = true;
    }
    if !wrote {
        return Err(ExchangeError::Invalid("document has no mesh"));
    }
    Ok(out.into_bytes())
}
