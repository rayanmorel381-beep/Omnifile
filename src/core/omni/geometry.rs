#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryDocument {
    pub unit: Unit,
    pub assemblies: Vec<Assembly>,
    pub parts: Vec<GeometryPart>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Meter,
    Millimeter,
    Micrometer,
    Nanometer,
    Inch,
    Unspecified,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assembly {
    pub id: String,
    pub name: String,
    pub children: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryPart {
    pub id: String,
    pub name: String,
    pub transform: Transform,
    pub mesh: Option<Mesh>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub matrix: [[f64; 4]; 4],
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            matrix: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub topology: MeshTopology,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material: Option<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshTopology {
    #[default]
    Triangles,
    Lines,
    Points,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub position: [f64; 3],
    pub normal: [f64; 3],
    pub uv: [f64; 2],
}

use super::{errors::ConvertError, value::OmniValue as V};

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
pub(super) fn read_geometry(
    fmt: super::format::Format,
    input: &[u8],
) -> Result<GeometryDocument, ConvertError> {
    match fmt {
        #[cfg(feature = "obj")]
        super::format::Format::Obj => {
            crate::mesh::obj::read(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        #[cfg(feature = "dxf")]
        super::format::Format::Dxf => {
            crate::cao::dxf::read(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        #[cfg(feature = "step")]
        super::format::Format::Step => crate::cao::step::read(input)
            .map(|document| document.geometry().clone())
            .map_err(|e| ConvertError::parse(e.to_string())),
        #[cfg(feature = "iges")]
        super::format::Format::Iges => crate::cao::iges::read(input)
            .map(|document| document.geometry().clone())
            .map_err(|e| ConvertError::parse(e.to_string())),
        #[cfg(feature = "stl")]
        super::format::Format::Stl => crate::mesh::stl::parser::read_geometry(input),
        #[cfg(feature = "glb")]
        super::format::Format::Glb => {
            crate::mesh::glb::read_geometry(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        #[cfg(feature = "ply")]
        super::format::Format::Ply => {
            crate::mesh::ply::read_geometry(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
pub(super) fn model_value(doc: GeometryDocument) -> V {
    let assemblies = doc
        .assemblies
        .into_iter()
        .map(|a| {
            object([
                ("id", V::String(a.id)),
                ("name", V::String(a.name)),
                (
                    "children",
                    V::Array(a.children.into_iter().map(V::String).collect()),
                ),
            ])
        })
        .collect();
    let parts = doc
        .parts
        .into_iter()
        .map(|p| {
            let matrix = V::Array(p.transform.matrix.into_iter().map(numbers).collect());
            let mesh = p.mesh.map_or(V::Null, |m| {
                let topology = match m.topology {
                    MeshTopology::Triangles => "triangles",
                    MeshTopology::Lines => "lines",
                    MeshTopology::Points => "points",
                };
                let vertices = m
                    .vertices
                    .into_iter()
                    .map(|v| {
                        object([
                            ("position", numbers(v.position)),
                            ("normal", numbers(v.normal)),
                            ("uv", numbers(v.uv)),
                        ])
                    })
                    .collect();
                object([
                    ("topology", V::String(topology.into())),
                    ("vertices", V::Array(vertices)),
                    (
                        "indices",
                        V::Array(
                            m.indices
                                .into_iter()
                                .map(|i| V::Integer(i.into()))
                                .collect(),
                        ),
                    ),
                    ("material", m.material.map_or(V::Null, V::String)),
                ])
            });
            object([
                ("id", V::String(p.id)),
                ("name", V::String(p.name)),
                ("transform", matrix),
                ("mesh", mesh),
            ])
        })
        .collect();
    object([
        ("unit", V::String(unit_name(doc.unit).into())),
        ("assemblies", V::Array(assemblies)),
        ("parts", V::Array(parts)),
    ])
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
pub(super) fn point_table(doc: &GeometryDocument) -> Result<V, ConvertError> {
    let mut rows = Vec::new();
    for p in &doc.parts {
        let Some(mesh) = &p.mesh else { continue };
        if mesh.vertices.len() > 250_000_usize.saturating_sub(rows.len()) {
            return Err(ConvertError::structure(
                "point export exceeds 250,000 vertices",
            ));
        }
        for (i, v) in mesh.vertices.iter().enumerate() {
            let [x, y, z] = v.position;
            rows.push(vec![
                V::String(p.id.clone()),
                V::String(p.name.clone()),
                V::Integer(i as i64),
                V::Float(x),
                V::Float(y),
                V::Float(z),
                V::String(unit_name(doc.unit).into()),
            ]);
        }
    }
    if rows.is_empty() {
        return Err(ConvertError::structure("model contains no mesh points"));
    }
    let headers = [
        "mesh_id",
        "mesh_name",
        "vertex_index",
        "x",
        "y",
        "z",
        "unit",
    ]
    .map(str::to_owned)
    .into();
    Ok(V::Table { headers, rows })
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
fn object<const N: usize>(entries: [(&str, V); N]) -> V {
    V::Map(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
fn numbers<const N: usize>(values: [f64; N]) -> V {
    V::Array(values.into_iter().map(V::Float).collect())
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
fn unit_name(unit: Unit) -> &'static str {
    match unit {
        Unit::Meter => "m",
        Unit::Millimeter => "mm",
        Unit::Micrometer => "um",
        Unit::Nanometer => "nm",
        Unit::Inch => "in",
        Unit::Unspecified => "unspecified",
    }
}
