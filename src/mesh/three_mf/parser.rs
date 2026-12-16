use super::ThreeMfDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, MeshTopology, Vertex};
use crate::desktop::zip::ZipArchive;

pub fn read(input: &[u8]) -> ExchangeResult<ThreeMfDocument> {
    let archive =
        ZipArchive::open(input).map_err(|_| ExchangeError::Invalid("invalid 3MF ZIP package"))?;
    if !archive
        .entries()
        .iter()
        .any(|entry| entry.name == "[Content_Types].xml")
    {
        return Err(ExchangeError::Invalid("missing 3MF package content types"));
    }
    Ok(ThreeMfDocument {
        bytes: input.to_vec(),
    })
}

pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    let document = read(input)?;
    let archive = ZipArchive::open(document.as_bytes())
        .map_err(|_| ExchangeError::Invalid("invalid 3MF ZIP package"))?;
    let model = archive
        .read("3D/3dmodel.model", 64 * 1024 * 1024)
        .map_err(|_| ExchangeError::Invalid("missing 3MF model"))?;
    let xml = std::str::from_utf8(&model).map_err(|_| ExchangeError::Utf8)?;
    let mut vertices = Vec::new();
    for tag in tags(xml, "vertex") {
        vertices.push(Vertex {
            position: [number(tag, "x")?, number(tag, "y")?, number(tag, "z")?],
            ..Default::default()
        });
    }
    let mut indices = Vec::new();
    for tag in tags(xml, "triangle") {
        indices.extend([index(tag, "v1")?, index(tag, "v2")?, index(tag, "v3")?]);
    }
    if vertices.is_empty() || indices.is_empty() {
        return Err(ExchangeError::Invalid("3MF model has no mesh"));
    }
    Ok(GeometryDocument {
        parts: vec![GeometryPart {
            id: "3mf".into(),
            name: "3MF mesh".into(),
            mesh: Some(Mesh {
                topology: MeshTopology::Triangles,
                vertices,
                indices,
                ..Default::default()
            }),
            ..Default::default()
        }],
        ..Default::default()
    })
}

fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    xml.match_indices(&open)
        .filter_map(|(start, _)| {
            let rest = &xml[start..];
            let end = rest.find('>')?;
            Some(&rest[..=end])
        })
        .collect()
}
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!("{name}=\"");
    let start = tag.find(&marker)? + marker.len();
    let end = tag[start..].find('\"')?;
    Some(&tag[start..start + end])
}
fn number(tag: &str, name: &str) -> Result<f64, ExchangeError> {
    attr(tag, name)
        .ok_or(ExchangeError::Invalid("missing 3MF vertex coordinate"))?
        .parse()
        .map_err(|_| ExchangeError::Invalid("invalid 3MF vertex coordinate"))
}
fn index(tag: &str, name: &str) -> Result<u32, ExchangeError> {
    attr(tag, name)
        .ok_or(ExchangeError::Invalid("missing 3MF triangle index"))?
        .parse()
        .map_err(|_| ExchangeError::Invalid("invalid 3MF triangle index"))
}
