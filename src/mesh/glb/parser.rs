use super::GlbDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, Vertex};

/// Opens the native container without decoding its geometry.
pub fn read(input: &[u8]) -> ExchangeResult<GlbDocument> {
    if input.len() < 12 || &input[..4] != b"glTF" {
        return Err(ExchangeError::Invalid("invalid GLB header"));
    }
    if u32::from_le_bytes(input[4..8].try_into().unwrap()) != 2 {
        return Err(ExchangeError::Unsupported(
            "only GLB version 2 is supported",
        ));
    }
    if u32::from_le_bytes(input[8..12].try_into().unwrap()) as usize != input.len() {
        return Err(ExchangeError::Invalid("GLB length mismatch"));
    }
    Ok(GlbDocument {
        bytes: input.to_vec(),
    })
}

pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    let doc = read(input)?;
    let json_len = u32::from_le_bytes(input[12..16].try_into().unwrap()) as usize;
    let json_start = 20;
    let json = std::str::from_utf8(&doc.bytes[json_start..json_start + json_len])
        .map_err(|_| ExchangeError::Utf8)?;
    let value = crate::core::omni::parser::parse(crate::core::omni::parser::Format::Json, json)
        .map_err(|_| ExchangeError::Invalid("invalid GLB JSON chunk"))?;
    let meshes = field(&value, "meshes")
        .and_then(|v| v.as_array())
        .ok_or(ExchangeError::Invalid("GLB has no meshes"))?;
    let prim = field(&meshes[0], "primitives")
        .and_then(|v| v.as_array())
        .and_then(|v| v.first())
        .ok_or(ExchangeError::Invalid("GLB has no primitive"))?;
    let attrs = field(prim, "attributes")
        .ok_or(ExchangeError::Invalid("GLB primitive has no attributes"))?;
    let pos = field(attrs, "POSITION")
        .and_then(|v| v.as_integer())
        .ok_or(ExchangeError::Invalid("GLB has no POSITION accessor"))? as usize;
    let accessors = field(&value, "accessors")
        .and_then(|v| v.as_array())
        .ok_or(ExchangeError::Invalid("GLB has no accessors"))?;
    let acc = &accessors[pos];
    let view = field(acc, "bufferView")
        .and_then(|v| v.as_integer())
        .ok_or(ExchangeError::Invalid("GLB accessor has no bufferView"))? as usize;
    let views = field(&value, "bufferViews")
        .and_then(|v| v.as_array())
        .ok_or(ExchangeError::Invalid("GLB has no bufferViews"))?;
    let bv = &views[view];
    let base = field(bv, "byteOffset")
        .and_then(|v| v.as_integer())
        .unwrap_or(0) as usize;
    let count = field(acc, "count")
        .and_then(|v| v.as_integer())
        .ok_or(ExchangeError::Invalid("GLB accessor has no count"))? as usize;
    let bin_start = 20 + json_len + 8;
    let bytes = &input[bin_start + base..];
    let mut mesh = Mesh::default();
    for i in 0..count {
        let p = i * 12;
        if p + 12 > bytes.len() {
            return Err(ExchangeError::UnexpectedEof);
        }
        mesh.vertices.push(Vertex {
            position: [
                f32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as f64,
                f32::from_le_bytes(bytes[p + 4..p + 8].try_into().unwrap()) as f64,
                f32::from_le_bytes(bytes[p + 8..p + 12].try_into().unwrap()) as f64,
            ],
            ..Default::default()
        });
    }
    if let Some(index_value) = field(prim, "indices").and_then(|v| v.as_integer()) {
        let ia = &accessors[index_value as usize];
        let iv =
            field(ia, "bufferView")
                .and_then(|v| v.as_integer())
                .ok_or(ExchangeError::Invalid(
                    "GLB index accessor has no bufferView",
                ))? as usize;
        let ibv = &views[iv];
        let ibase = field(ibv, "byteOffset")
            .and_then(|v| v.as_integer())
            .unwrap_or(0) as usize;
        let icount = field(ia, "count")
            .and_then(|v| v.as_integer())
            .ok_or(ExchangeError::Invalid("GLB index accessor has no count"))?
            as usize;
        let ibytes = &input[bin_start + ibase..];
        let component = field(ia, "componentType")
            .and_then(|v| v.as_integer())
            .unwrap_or(5125);
        for i in 0..icount {
            let index = match component {
                5121 => *ibytes.get(i).ok_or(ExchangeError::UnexpectedEof)? as u32,
                5123 => u16::from_le_bytes(
                    ibytes[i * 2..i * 2 + 2]
                        .try_into()
                        .map_err(|_| ExchangeError::UnexpectedEof)?,
                ) as u32,
                5125 => u32::from_le_bytes(
                    ibytes[i * 4..i * 4 + 4]
                        .try_into()
                        .map_err(|_| ExchangeError::UnexpectedEof)?,
                ),
                _ => return Err(ExchangeError::Unsupported("GLB index component type")),
            };
            mesh.indices.push(index);
        }
    }
    Ok(GeometryDocument {
        parts: vec![GeometryPart {
            id: "glb".into(),
            name: "GLB mesh".into(),
            mesh: Some(mesh),
            ..Default::default()
        }],
        ..Default::default()
    })
}
fn field<'a>(
    v: &'a crate::core::omni::value::OmniValue,
    n: &str,
) -> Option<&'a crate::core::omni::value::OmniValue> {
    v.as_map()?.iter().find(|(k, _)| k == n).map(|(_, v)| v)
}
