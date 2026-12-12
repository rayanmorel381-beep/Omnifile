use super::PlyDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::GeometryDocument;

/// Opens the native container without decoding its geometry.
pub fn read(input: &[u8]) -> ExchangeResult<PlyDocument> {
    if !input.starts_with(b"ply") {
        return Err(ExchangeError::Invalid("missing PLY magic"));
    }
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if !text.contains("format ascii 1.0") || !text.contains("end_header") {
        return Err(ExchangeError::Unsupported(
            "only PLY ASCII 1.0 is supported",
        ));
    }
    Ok(PlyDocument {
        bytes: input.to_vec(),
    })
}

pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    let mut lines = text.lines();
    if lines.next() != Some("ply") {
        return Err(ExchangeError::Invalid("missing PLY magic"));
    }
    let mut vertices = 0usize;
    let mut faces = 0usize;
    let mut header = true;
    for line in &mut lines {
        let p: Vec<_> = line.split_whitespace().collect();
        if p.first() == Some(&"element") && p.get(1) == Some(&"vertex") {
            vertices = p.get(2).and_then(|x| x.parse().ok()).unwrap_or(0)
        }
        if p.first() == Some(&"element") && p.get(1) == Some(&"face") {
            faces = p.get(2).and_then(|x| x.parse().ok()).unwrap_or(0)
        }
        if line.trim() == "end_header" {
            header = false;
            break;
        }
    }
    if header {
        return Err(ExchangeError::Invalid("missing PLY end_header"));
    }
    let mut mesh = crate::core::omni::geometry::Mesh {
        topology: crate::core::omni::geometry::MeshTopology::Triangles,
        ..Default::default()
    };
    for _ in 0..vertices {
        let p: Vec<f64> = lines
            .next()
            .ok_or(ExchangeError::UnexpectedEof)?
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if p.len() < 3 {
            return Err(ExchangeError::Invalid("invalid PLY vertex"));
        }
        mesh.vertices.push(crate::core::omni::geometry::Vertex {
            position: [p[0], p[1], p[2]],
            ..Default::default()
        });
    }
    for _ in 0..faces {
        let p: Vec<usize> = lines
            .next()
            .ok_or(ExchangeError::UnexpectedEof)?
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if p.len() < 4 {
            continue;
        }
        let n = p[0];
        for i in 1..n.saturating_sub(1) {
            for &idx in &[p[1], p[i + 1], p[i + 2]] {
                if idx >= mesh.vertices.len() {
                    return Err(ExchangeError::Invalid("PLY face index out of range"));
                }
                mesh.indices.push(idx as u32)
            }
        }
    }
    Ok(GeometryDocument {
        parts: vec![crate::core::omni::geometry::GeometryPart {
            id: "ply".into(),
            name: "PLY mesh".into(),
            mesh: Some(mesh),
            ..Default::default()
        }],
        ..Default::default()
    })
}
