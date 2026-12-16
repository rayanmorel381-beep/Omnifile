use super::ThreeMfDocument;
use crate::core::omni::errors::ExchangeError;
use crate::core::omni::errors::ExchangeResult;
use crate::core::omni::geometry::{GeometryDocument, MeshTopology};

pub fn write(document: &ThreeMfDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}

pub fn write_geometry(document: &GeometryDocument) -> ExchangeResult<Vec<u8>> {
    let mesh = document
        .parts
        .iter()
        .find_map(|part| part.mesh.as_ref())
        .ok_or(ExchangeError::Invalid("3MF document has no mesh"))?;
    if mesh.topology != MeshTopology::Triangles || mesh.indices.len() % 3 != 0 {
        return Err(ExchangeError::Unsupported(
            "3MF export requires triangle topology",
        ));
    }
    if mesh
        .indices
        .iter()
        .any(|&i| i as usize >= mesh.vertices.len())
    {
        return Err(ExchangeError::Invalid("invalid 3MF triangle index"));
    }
    let vertices = mesh
        .vertices
        .iter()
        .map(|v| {
            format!(
                "<vertex x=\"{}\" y=\"{}\" z=\"{}\"/>",
                v.position[0], v.position[1], v.position[2]
            )
        })
        .collect::<String>();
    let triangles = mesh
        .indices
        .chunks_exact(3)
        .map(|f| {
            format!(
                "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>",
                f[0], f[1], f[2]
            )
        })
        .collect::<String>();
    let model = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><model xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\" unit=\"meter\"><resources><object id=\"1\" type=\"model\"><mesh><vertices>{vertices}</vertices><triangles>{triangles}</triangles></mesh></object></resources><build><item objectid=\"1\"/></build></model>"
    );
    let types = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/></Types>";
    let rels = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rel0\" Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\" Target=\"/3D/3dmodel.model\"/></Relationships>";
    crate::desktop::zip::write_deflated_zip(&[
        ("[Content_Types].xml", types),
        ("_rels/.rels", rels),
        ("3D/3dmodel.model", model.as_bytes()),
    ])
    .map_err(|_| ExchangeError::Invalid("cannot write 3MF ZIP package"))
}
