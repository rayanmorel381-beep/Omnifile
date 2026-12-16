use super::GlbDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, Vertex};

pub fn read(input: &[u8]) -> ExchangeResult<GlbDocument> {
    read_chunks(input)?;
    Ok(GlbDocument {
        bytes: input.to_vec(),
    })
}

pub fn read_chunks(input: &[u8]) -> ExchangeResult<(&[u8], &[u8])> {
    if input.len() < 12 || &input[..4] != b"glTF" {
        return Err(ExchangeError::Invalid("invalid GLB header"));
    }
    if u32::from_le_bytes(input[4..8].try_into().unwrap()) != 2 {
        return Err(ExchangeError::Unsupported(
            "only GLB version 2 is supported",
        ));
    }
    let length = u32::from_le_bytes(input[8..12].try_into().unwrap()) as usize;
    if length != input.len() {
        return Err(ExchangeError::Invalid("GLB length mismatch"));
    }
    let mut offset = 12usize;
    let mut json = None;
    let mut binary = None;
    while offset < length {
        if length - offset < 8 {
            return Err(ExchangeError::UnexpectedEof);
        }
        let chunk_len = u32::from_le_bytes(input[offset..offset + 4].try_into().unwrap()) as usize;
        let end = offset
            .checked_add(8)
            .and_then(|v| v.checked_add(chunk_len))
            .ok_or(ExchangeError::Invalid("GLB chunk overflow"))?;
        if end > length {
            return Err(ExchangeError::UnexpectedEof);
        }
        match &input[offset + 4..offset + 8] {
            b"JSON" if json.is_none() => json = Some(&input[offset + 8..end]),
            b"BIN\0" if binary.is_none() => binary = Some(&input[offset + 8..end]),
            b"JSON" | b"BIN\0" => return Err(ExchangeError::Invalid("duplicate GLB chunk")),
            _ => {}
        }
        offset = end;
    }
    Ok((
        json.ok_or(ExchangeError::Invalid("GLB has no JSON chunk"))?,
        binary.ok_or(ExchangeError::Invalid("GLB has no BIN chunk"))?,
    ))
}

pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    let doc = read(input)?;
    if input.len() < 20 {
        return Err(ExchangeError::UnexpectedEof);
    }
    let json_len = u32::from_le_bytes(input[12..16].try_into().unwrap()) as usize;
    if &input[16..20] != b"JSON"
        || 20usize
            .checked_add(json_len)
            .is_none_or(|end| end > input.len())
    {
        return Err(ExchangeError::Invalid("invalid GLB JSON chunk"));
    }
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
    let bin_header = 20 + json_len;
    if bin_header + 8 > input.len() || &input[bin_header + 4..bin_header + 8] != b"BIN\0" {
        return Err(ExchangeError::Invalid("missing GLB BIN chunk"));
    }
    let bin_len =
        u32::from_le_bytes(input[bin_header..bin_header + 4].try_into().unwrap()) as usize;
    let bin_start = bin_header + 8;
    if bin_start + bin_len > input.len() || base > bin_len {
        return Err(ExchangeError::UnexpectedEof);
    }
    let bytes = &input[bin_start + base..bin_start + bin_len];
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
        if ibase > bin_len {
            return Err(ExchangeError::UnexpectedEof);
        }
        let ibytes = &input[bin_start + ibase..bin_start + bin_len];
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
