use std::collections::BTreeMap;

use super::IgesDocument;
use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryDocument, GeometryPart, Mesh, MeshTopology, Unit, Vertex},
};

/// Reads IGES records and extracts supported point (116) and line (110) entities.
pub fn read(input: &[u8]) -> ExchangeResult<IgesDocument> {
    if input.len() > 32 * 1024 * 1024 {
        return Err(ExchangeError::Invalid("IGES exceeds 32 MiB"));
    }
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if !text.is_ascii() {
        return Err(ExchangeError::Invalid("IGES records must be ASCII"));
    }
    let records: Vec<&[u8]> = if text.contains('\n') {
        text.lines().map(str::as_bytes).collect()
    } else {
        input.chunks(80).collect()
    };
    if records.iter().any(|r| r.len() != 80)
        || records.first().map(|r| r[72]) != Some(b'S')
        || records.last().map(|r| r[72]) != Some(b'T')
    {
        return Err(ExchangeError::Invalid("invalid IGES record envelope"));
    }

    let mut entities = BTreeMap::<u32, String>::new();
    let mut directory = BTreeMap::<u32, (u16, bool)>::new();
    for record in records {
        let record = std::str::from_utf8(record).map_err(|_| ExchangeError::Utf8)?;
        match record.as_bytes()[72] {
            b'D' => {
                let seq = record[73..80].trim().parse::<u32>().ok();
                if let Some(seq) = seq.filter(|i| i % 2 == 1) {
                    let kind = record[..8].trim().parse::<u16>().ok();
                    let transformed = !matches!(record[48..56].trim(), "" | "0");
                    if let Some(kind) = kind {
                        directory.insert(seq, (kind, transformed));
                    }
                }
            }
            b'P' => {
                let ptr = record[64..72]
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|&ptr| ptr > 0)
                    .ok_or(ExchangeError::Invalid("invalid IGES parameter pointer"))?;
                entities.entry(ptr).or_default().push_str(&record[..64]);
            }
            _ => {}
        }
    }

    let mut points = Mesh {
        topology: MeshTopology::Points,
        ..Default::default()
    };
    let mut lines = Mesh {
        topology: MeshTopology::Lines,
        ..Default::default()
    };
    for (ptr, data) in entities {
        let Some((kind, false)) = directory.get(&ptr).copied() else {
            continue;
        };
        let Some((entity, _)) = data.split_once(';') else {
            continue;
        };
        let mut fields = entity.split(',').map(str::trim);
        if fields.next().and_then(|f| f.parse::<u16>().ok()) != Some(kind) {
            continue;
        }
        let pos = || ExchangeError::Invalid("invalid IGES coordinate");
        if kind == 116 {
            if points.vertices.len() >= 250_000 {
                return Err(ExchangeError::Invalid("IGES point limit exceeded"));
            }
            points.vertices.push(Vertex {
                position: xyz(&mut fields).ok_or_else(pos)?,
                ..Default::default()
            });
        } else if kind == 110 {
            if lines.vertices.len() >= 250_000 {
                return Err(ExchangeError::Invalid("IGES line limit exceeded"));
            }
            let start = lines.vertices.len() as u32;
            for _ in 0..2 {
                lines.vertices.push(Vertex {
                    position: xyz(&mut fields).ok_or_else(pos)?,
                    ..Default::default()
                });
            }
            lines.indices.extend([start, start + 1]);
        }
    }
    let mut geometry = GeometryDocument {
        unit: Unit::Unspecified,
        ..Default::default()
    };
    for (id, name, mesh) in [
        ("points", "IGES points", points),
        ("lines", "IGES lines", lines),
    ] {
        if !mesh.vertices.is_empty() {
            geometry.parts.push(GeometryPart {
                id: id.into(),
                name: name.into(),
                mesh: Some(mesh),
                ..Default::default()
            });
        }
    }
    Ok(IgesDocument {
        bytes: input.to_vec(),
        geometry,
    })
}

fn xyz(fields: &mut impl Iterator<Item = impl AsRef<str>>) -> Option<[f64; 3]> {
    let mut out = [0.0; 3];
    for n in &mut out {
        *n = fields
            .next()?
            .as_ref()
            .replace(['D', 'd'], "E")
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())?;
    }
    Some(out)
}
