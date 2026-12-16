use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::{GeometryDocument, GeometryPart, Mesh, MeshTopology, Vertex};

const VERTEX_PROPERTIES: [&str; 10] = [
    "property double x",
    "property double y",
    "property double z",
    "property double nx",
    "property double ny",
    "property double nz",
    "property uchar red",
    "property uchar green",
    "property uchar blue",
    "property ushort material",
];
const VERTEX_BYTES: usize = 53;

fn take(input: &mut &[u8], len: usize) -> ExchangeResult<()> {
    *input = input.get(len..).ok_or(ExchangeError::UnexpectedEof)?;
    Ok(())
}

pub(super) fn header(input: &[u8]) -> ExchangeResult<(&str, &[u8])> {
    let mut offset = 0;
    for line in input.split_inclusive(|&byte| byte == b'\n') {
        offset += line.len();
        if offset > 64 * 1024 {
            return Err(ExchangeError::Invalid("PLY header exceeds size limit"));
        }
        if matches!(line, b"end_header\n" | b"end_header\r\n" | b"end_header") {
            let text = std::str::from_utf8(&input[..offset]).map_err(|_| ExchangeError::Utf8)?;
            return Ok((text, &input[offset..]));
        }
    }
    Err(ExchangeError::Invalid("missing PLY end_header"))
}

pub(super) fn read_sci_mesh(header: &str, data: &[u8]) -> ExchangeResult<GeometryDocument> {
    let mut fields = header.lines().map(str::trim).filter(|line| {
        !line.is_empty() && !line.starts_with("comment ") && !line.starts_with("obj_info ")
    });
    fields.next();
    fields.next();
    let mut count = |prefix| {
        fields
            .next()
            .and_then(|line| line.strip_prefix(prefix))
            .and_then(|value| value.parse::<usize>().ok())
            .ok_or(ExchangeError::Unsupported(
                "unsupported binary PLY element layout",
            ))
    };
    let vertices = count("element vertex ")?;
    for expected in VERTEX_PROPERTIES {
        if fields.next() != Some(expected) {
            return Err(ExchangeError::Unsupported(
                "unsupported binary PLY vertex layout",
            ));
        }
    }
    let faces = fields
        .next()
        .and_then(|line| line.strip_prefix("element face "))
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or(ExchangeError::Unsupported(
            "unsupported binary PLY face layout",
        ))?;
    if fields.next() != Some("property list uchar uint vertex_indices")
        || fields.next() != Some("end_header")
    {
        return Err(ExchangeError::Unsupported(
            "unsupported binary PLY face layout",
        ));
    }
    let size = vertices
        .checked_mul(VERTEX_BYTES)
        .ok_or(ExchangeError::Invalid("PLY vertex size overflow"))?;
    let (vertex_data, mut face_data) = data
        .split_at_checked(size)
        .ok_or(ExchangeError::UnexpectedEof)?;
    if faces > face_data.len() / 4 {
        return Err(ExchangeError::UnexpectedEof);
    }
    let mut mesh = Mesh {
        topology: if faces == 0 {
            MeshTopology::Points
        } else {
            MeshTopology::Triangles
        },
        ..Mesh::default()
    };
    for row in vertex_data.chunks_exact(VERTEX_BYTES) {
        let scalar = |i| f64::from_le_bytes(row[i * 8..i * 8 + 8].try_into().unwrap());
        let position = std::array::from_fn(scalar);
        let normal = std::array::from_fn(|i| scalar(i + 3));
        if !position.into_iter().chain(normal).all(f64::is_finite) {
            return Err(ExchangeError::Invalid("non-finite PLY vertex"));
        }
        mesh.vertices.push(Vertex {
            position,
            normal,
            ..Vertex::default()
        });
    }
    for _ in 0..faces {
        let (&len, rest) = face_data
            .split_first()
            .ok_or(ExchangeError::UnexpectedEof)?;
        let len = usize::from(len);
        if len < 3 {
            return Err(ExchangeError::Invalid("invalid PLY face size"));
        }
        let bytes = rest.get(..len * 4).ok_or(ExchangeError::UnexpectedEof)?;
        let mut polygon = [0u32; 255];
        for (index, raw) in polygon.iter_mut().zip(bytes.chunks_exact(4)) {
            *index = u32::from_le_bytes(raw.try_into().unwrap());
            if *index as usize >= vertices {
                return Err(ExchangeError::Invalid("PLY face index out of range"));
            }
        }
        for i in 1..len - 1 {
            mesh.indices
                .extend([polygon[0], polygon[i], polygon[i + 1]]);
        }
        take(&mut face_data, 1 + len * 4)?;
    }
    if !face_data.is_empty() {
        return Err(ExchangeError::Invalid("trailing bytes in binary PLY"));
    }
    Ok(GeometryDocument {
        parts: vec![GeometryPart {
            id: "ply".into(),
            name: "PLY mesh".into(),
            mesh: Some(mesh),
            ..Default::default()
        }],
        ..Default::default()
    })
}
