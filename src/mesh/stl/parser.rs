use super::StlTriangle;
use super::value::{MAX_TRIANGLES, invalid};
use crate::api::ConvertError;

/// Reads a single ASCII solid or the standard fixed-record binary STL layout.
pub fn parse_stl(input: &[u8]) -> Result<Vec<StlTriangle>, ConvertError> {
    if input.len() > 128 * 1024 * 1024 {
        return Err(invalid("input exceeds 128 MiB"));
    }
    if let Some(raw) = input.get(80..84) {
        let n = usize::try_from(u32::from_le_bytes(raw.try_into().unwrap()))
            .map_err(|_| invalid("triangle count exceeds address space"))?;
        if n.checked_mul(50).and_then(|bytes| bytes.checked_add(84)) == Some(input.len()) {
            return binary(&input[84..], n);
        }
    }
    let text =
        std::str::from_utf8(input).map_err(|_| invalid("invalid binary length or ASCII text"))?;
    ascii(text)
}

fn binary(input: &[u8], n: usize) -> Result<Vec<StlTriangle>, ConvertError> {
    if n > MAX_TRIANGLES {
        return Err(invalid("triangle limit exceeded"));
    }
    let mut triangles = Vec::new();
    triangles
        .try_reserve_exact(n)
        .map_err(|_| invalid("cannot allocate triangles"))?;
    for record in input.chunks_exact(50) {
        let vec = |start: usize| {
            std::array::from_fn(|i| {
                let j = start + i * 4;
                f64::from(f32::from_le_bytes(record[j..j + 4].try_into().unwrap()))
            })
        };
        let row = StlTriangle {
            normal: vec(0),
            vertices: [vec(12), vec(24), vec(36)],
            attribute: u16::from_le_bytes(record[48..50].try_into().unwrap()),
        };
        if !row.values().all(f64::is_finite) {
            return Err(invalid("non-finite coordinate"));
        }
        triangles.push(row);
    }
    Ok(triangles)
}

fn ascii(text: &str) -> Result<Vec<StlTriangle>, ConvertError> {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let start = lines.next().ok_or_else(|| invalid("missing solid"))?;
    if start.split_ascii_whitespace().next() != Some("solid") {
        return Err(invalid("expected solid"));
    }
    let mut triangles = Vec::new();
    while let Some(line) = lines.next() {
        let mut words = line.split_ascii_whitespace();
        match words.next() {
            Some("endsolid") if lines.next().is_none() => return Ok(triangles),
            Some("facet") if words.next() == Some("normal") => {}
            _ => return Err(invalid("expected facet normal or endsolid")),
        }
        if triangles.len() == MAX_TRIANGLES {
            return Err(invalid("triangle limit exceeded"));
        }
        let normal = vector(words)?;
        if !lines
            .next()
            .is_some_and(|x| x.split_ascii_whitespace().eq(["outer", "loop"]))
        {
            return Err(invalid("expected outer loop"));
        }
        let mut vertices = [[0.0; 3]; 3];
        for v in &mut vertices {
            let mut words = lines.next().unwrap_or("").split_ascii_whitespace();
            if words.next() != Some("vertex") {
                return Err(invalid("expected three vertices"));
            }
            *v = vector(words)?;
        }
        if lines.next() != Some("endloop") || lines.next() != Some("endfacet") {
            return Err(invalid("expected endloop and endfacet"));
        }
        triangles.push(StlTriangle {
            normal,
            vertices,
            attribute: 0,
        });
    }
    Err(invalid("missing endsolid"))
}

fn vector(mut words: std::str::SplitAsciiWhitespace<'_>) -> Result<[f64; 3], ConvertError> {
    let mut coords = [0.0; 3];
    for x in &mut coords {
        *x = words
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|n| n.is_finite())
            .ok_or_else(|| invalid("invalid coordinate"))?;
    }
    if words.next().is_some() {
        return Err(invalid("unexpected fourth coordinate"));
    }
    Ok(coords)
}

use crate::core::omni::value::OmniValue;
pub(crate) fn validate_omni(input: &[u8]) -> Result<(), ConvertError> {
    parse_stl(input).map(|_| ())
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    {
        let triangles = parse_stl(input)?;
        if triangles.len() > 8_000 {
            return Err(invalid(
                "JSON bridge supports at most 8,000 triangles; use the native API",
            ));
        }
        let vector =
            |values: [f64; 3]| OmniValue::Array(values.into_iter().map(OmniValue::Float).collect());
        let rows = triangles
            .into_iter()
            .map(|t| {
                OmniValue::Map(vec![
                    ("normal".to_owned(), vector(t.normal)),
                    (
                        "vertices".to_owned(),
                        OmniValue::Array(t.vertices.into_iter().map(vector).collect()),
                    ),
                    (
                        "attribute".to_owned(),
                        OmniValue::Integer(t.attribute.into()),
                    ),
                ])
            })
            .collect();
        return Ok(OmniValue::Map(vec![(
            "triangles".to_owned(),
            OmniValue::Array(rows),
        )]));
    }
}

/// Adapts the native facet model to shared geometry for point projection.
pub(crate) fn read_geometry(
    input: &[u8],
) -> Result<crate::core::omni::geometry::GeometryDocument, ConvertError> {
    use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, Unit, Vertex};
    let triangles = parse_stl(input)?;
    if triangles.len() > 83_333 {
        return Err(invalid("shared geometry export vertex limit exceeded"));
    }
    let mut mesh = Mesh::default();
    for triangle in triangles {
        for position in triangle.vertices {
            mesh.indices.push(mesh.vertices.len() as u32);
            mesh.vertices.push(Vertex {
                position,
                normal: triangle.normal,
                ..Default::default()
            });
        }
    }
    Ok(GeometryDocument {
        unit: Unit::Unspecified,
        parts: vec![GeometryPart {
            id: "mesh_0".into(),
            name: "STL mesh".into(),
            mesh: Some(mesh),
            ..Default::default()
        }],
        ..Default::default()
    })
}
