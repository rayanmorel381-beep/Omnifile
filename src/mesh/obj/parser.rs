use super::value::{FaceRef, Group, MAX_INDICES, MAX_VERTICES};
use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryDocument, MeshTopology, Unit, Vertex},
};

/// Reads OBJ positions, face corners, normals and UVs, retaining object/group boundaries.
pub fn read(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    if input.len() > 32 * 1024 * 1024 {
        return Err(ExchangeError::Invalid("OBJ exceeds 32 MiB"));
    }
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    let (mut positions, mut normals, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    let mut used = Vec::new();
    let mut group = Group::default();
    let mut doc = GeometryDocument {
        unit: Unit::Unspecified,
        ..Default::default()
    };
    let mut indices = 0;
    for line in text.lines() {
        let mut words = line.split('#').next().unwrap_or("").split_whitespace();
        match words.next() {
            Some("v") => {
                limited_push(&mut positions, vec3(&mut words)?)?;
                used.push(false);
            }
            Some("vn") => limited_push(&mut normals, vec3(&mut words)?)?,
            Some("vt") => limited_push(
                &mut uvs,
                [
                    num(words.next())?,
                    words
                        .next()
                        .map(|x| num(Some(x)))
                        .transpose()?
                        .unwrap_or(0.0),
                ],
            )?,
            Some("o" | "g") => {
                if !group.mesh.indices.is_empty() {
                    let finished = std::mem::take(&mut group).finish(doc.parts.len());
                    doc.parts.push(finished);
                }
                group.name = words.collect::<Vec<_>>().join(" ");
            }
            Some("f") => {
                let refs = words
                    .take(4097)
                    .map(|w| face_ref(w, positions.len(), uvs.len(), normals.len()))
                    .collect::<Result<Vec<_>, _>>()?;
                if !(3..=4096).contains(&refs.len()) {
                    return Err(ExchangeError::Invalid("invalid OBJ face size"));
                }
                indices += (refs.len() - 2) * 3;
                if indices > MAX_INDICES {
                    return Err(ExchangeError::Invalid("OBJ index limit exceeded"));
                }
                for i in 1..refs.len() - 1 {
                    for r in [refs[0], refs[i], refs[i + 1]] {
                        used[r.0] = true;
                        group.add(
                            r,
                            Vertex {
                                position: positions[r.0],
                                uv: r.1.map(|n| uvs[n]).unwrap_or([0.0; 2]),
                                normal: r.2.map(|n| normals[n]).unwrap_or([0.0; 3]),
                            },
                        )?;
                    }
                }
            }
            _ => {}
        }
    }
    if !group.mesh.indices.is_empty() {
        doc.parts
            .push(std::mem::take(&mut group).finish(doc.parts.len()));
    }
    group.mesh.topology = MeshTopology::Points;
    group.mesh.vertices = positions
        .into_iter()
        .zip(used)
        .filter_map(|(position, used)| {
            (!used).then_some(Vertex {
                position,
                ..Default::default()
            })
        })
        .collect();
    if !group.mesh.vertices.is_empty() {
        if group.name.is_empty() {
            group.name = "OBJ points".into();
        }
        doc.parts.push(group.finish(doc.parts.len()));
    }
    if doc.parts.is_empty() {
        return Err(ExchangeError::Invalid(
            "OBJ contains no supported points or faces",
        ));
    }
    Ok(doc)
}

fn limited_push<T>(values: &mut Vec<T>, value: T) -> ExchangeResult<()> {
    if values.len() >= MAX_VERTICES {
        return Err(ExchangeError::Invalid("OBJ coordinate limit exceeded"));
    }
    values.push(value);
    Ok(())
}

fn num(s: Option<&str>) -> ExchangeResult<f64> {
    s.ok_or(ExchangeError::UnexpectedEof)?
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or(ExchangeError::Invalid("invalid OBJ number"))
}

fn vec3(p: &mut std::str::SplitWhitespace<'_>) -> ExchangeResult<[f64; 3]> {
    Ok([num(p.next())?, num(p.next())?, num(p.next())?])
}

fn face_ref(s: &str, np: usize, nu: usize, nn: usize) -> ExchangeResult<FaceRef> {
    let mut parts = s.split('/');
    let i = idx(parts.next().unwrap_or(""), np)?;
    let u = parts
        .next()
        .filter(|v| !v.is_empty())
        .map(|v| idx(v, nu))
        .transpose()?;
    let n = parts
        .next()
        .filter(|v| !v.is_empty())
        .map(|v| idx(v, nn))
        .transpose()?;
    if parts.next().is_some() {
        return Err(ExchangeError::Invalid("invalid OBJ face reference"));
    }
    Ok((i, u, n))
}

fn idx(s: &str, len: usize) -> ExchangeResult<usize> {
    let n: isize = s
        .parse()
        .map_err(|_| ExchangeError::Invalid("invalid OBJ index"))?;
    let i = if n < 0 { len as isize + n } else { n - 1 };
    if i < 0 || i as usize >= len {
        return Err(ExchangeError::Invalid("OBJ index out of range"));
    }
    Ok(i as usize)
}
