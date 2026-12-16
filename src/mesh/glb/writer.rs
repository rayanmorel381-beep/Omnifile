use super::GlbDocument;
use crate::core::omni::errors::ExchangeResult;
use crate::core::omni::{
    errors::ExchangeError,
    geometry::{GeometryDocument, MeshTopology},
    value::OmniValue,
};

pub fn write(document: &GlbDocument) -> ExchangeResult<Vec<u8>> {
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
            "GLB export requires triangle topology",
        ));
    }
    if mesh
        .indices
        .iter()
        .any(|&i| i as usize >= mesh.vertices.len())
    {
        return Err(ExchangeError::Invalid("invalid GLB index"));
    }
    let mut bin = Vec::with_capacity(mesh.vertices.len() * 12 + mesh.indices.len() * 4);
    for vertex in &mesh.vertices {
        for value in vertex.position {
            let value = value as f32;
            if !value.is_finite() {
                return Err(ExchangeError::Invalid("non-finite GLB vertex"));
            }
            bin.extend_from_slice(&value.to_le_bytes());
        }
    }
    let index_offset = bin.len();
    for index in &mesh.indices {
        bin.extend_from_slice(&index.to_le_bytes());
    }
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    let object = |entries: Vec<(&str, OmniValue)>| {
        OmniValue::Map(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    };
    let integer = |value: usize| OmniValue::Integer(value as i64);
    let json_value = object(vec![
        (
            "asset",
            object(vec![("version", OmniValue::String("2.0".into()))]),
        ),
        ("scene", integer(0)),
        (
            "scenes",
            OmniValue::Array(vec![object(vec![(
                "nodes",
                OmniValue::Array(vec![integer(0)]),
            )])]),
        ),
        (
            "nodes",
            OmniValue::Array(vec![object(vec![("mesh", integer(0))])]),
        ),
        (
            "meshes",
            OmniValue::Array(vec![object(vec![(
                "primitives",
                OmniValue::Array(vec![object(vec![
                    ("attributes", object(vec![("POSITION", integer(0))])),
                    ("indices", integer(1)),
                ])]),
            )])]),
        ),
        (
            "buffers",
            OmniValue::Array(vec![object(vec![("byteLength", integer(bin.len()))])]),
        ),
        (
            "bufferViews",
            OmniValue::Array(vec![
                object(vec![
                    ("buffer", integer(0)),
                    ("byteOffset", integer(0)),
                    ("byteLength", integer(index_offset)),
                ]),
                object(vec![
                    ("buffer", integer(0)),
                    ("byteOffset", integer(index_offset)),
                    ("byteLength", integer(bin.len() - index_offset)),
                ]),
            ]),
        ),
        (
            "accessors",
            OmniValue::Array(vec![
                object(vec![
                    ("bufferView", integer(0)),
                    ("componentType", integer(5126)),
                    ("count", integer(mesh.vertices.len())),
                    ("type", OmniValue::String("VEC3".into())),
                ]),
                object(vec![
                    ("bufferView", integer(1)),
                    ("componentType", integer(5125)),
                    ("count", integer(mesh.indices.len())),
                    ("type", OmniValue::String("SCALAR".into())),
                ]),
            ]),
        ),
    ]);
    let mut json_bytes = crate::desktop::json::writer::write_json_omni(&json_value)
        .map_err(|_| ExchangeError::Invalid("failed to encode GLB JSON"))?
        .into_bytes();
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }
    let total = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    Ok(out)
}
