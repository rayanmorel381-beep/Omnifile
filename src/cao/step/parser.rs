use std::collections::{BTreeMap, BTreeSet};

use super::StepDocument;
use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryDocument, GeometryPart, Mesh, MeshTopology, Unit, Vertex},
};

/// Reads STEP container bytes and the supported Cartesian points and straight edges.
pub fn read(input: &[u8]) -> ExchangeResult<StepDocument> {
    if input.len() > 32 * 1024 * 1024 {
        return Err(ExchangeError::Invalid("STEP exceeds 32 MiB"));
    }
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if !text.trim_start().starts_with("ISO-10303-21;")
        || !text.trim_end().ends_with("END-ISO-10303-21;")
    {
        return Err(ExchangeError::Invalid("invalid STEP exchange envelope"));
    }

    let mut positions = Mesh {
        topology: MeshTopology::Points,
        ..Default::default()
    };
    let mut ids = BTreeMap::new();
    let mut points = BTreeMap::new();
    let mut lines = BTreeSet::new();
    let mut edges = Vec::new();
    for statement in text.split(';') {
        let Some((id, body)) = statement
            .trim()
            .strip_prefix('#')
            .and_then(|s| s.split_once('='))
        else {
            continue;
        };
        let Ok(id) = id.trim().parse::<u64>() else {
            continue;
        };
        let Some((kind, args)) = body.trim().split_once('(') else {
            continue;
        };
        if let Some(position) = (kind.trim() == "CARTESIAN_POINT")
            .then(|| point(args))
            .flatten()
        {
            if positions.vertices.len() >= 250_000 {
                return Err(ExchangeError::Invalid("STEP point limit exceeded"));
            }
            if ids.insert(id, positions.vertices.len() as u32).is_some() {
                return Err(ExchangeError::Invalid("duplicate STEP point identifier"));
            }
            positions.vertices.push(Vertex {
                position,
                ..Default::default()
            });
        } else {
            match kind.trim() {
                "VERTEX_POINT" => {
                    if let Some(p) = refs(args).next() {
                        points.insert(id, p);
                    }
                }
                "LINE" => {
                    lines.insert(id);
                }
                "EDGE_CURVE" => {
                    let mut refs = refs(args);
                    if let (Some(a), Some(b), Some(curve)) = (refs.next(), refs.next(), refs.next())
                    {
                        edges.push((a, b, curve));
                    }
                }
                _ => {}
            }
        }
    }

    let mut segments = Mesh {
        topology: MeshTopology::Lines,
        ..Default::default()
    };
    let mut edge_vertices = BTreeMap::new();
    for (a, b, curve) in edges {
        if !lines.contains(&curve) {
            continue;
        }
        let (Some(&a), Some(&b)) = (
            points.get(&a).and_then(|p| ids.get(p)),
            points.get(&b).and_then(|p| ids.get(p)),
        ) else {
            continue;
        };
        for source in [a, b] {
            let index = *edge_vertices.entry(source).or_insert_with(|| {
                let i = segments.vertices.len() as u32;
                segments.vertices.push(positions.vertices[source as usize]);
                i
            });
            segments.indices.push(index);
        }
    }
    let mut geometry = GeometryDocument {
        unit: Unit::Unspecified,
        ..Default::default()
    };
    for (id, name, mesh) in [
        ("points", "STEP Cartesian points", positions),
        ("lines", "STEP straight edges", segments),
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
    Ok(StepDocument {
        bytes: input.to_vec(),
        geometry,
    })
}

fn point(args: &str) -> Option<[f64; 3]> {
    let (_, values) = args.rsplit_once('(')?;
    let (tuple, _) = values.split_once(')')?;
    let mut numbers = tuple
        .split(',')
        .map(|s| s.trim().parse::<f64>().ok().filter(|v| v.is_finite()));
    let value = [
        numbers.next()??,
        numbers.next()??,
        numbers.next().unwrap_or(Some(0.0))?,
    ];
    (numbers.next().is_none()).then_some(value)
}

fn refs(args: &str) -> impl Iterator<Item = u64> + '_ {
    let mut quoted = false;
    args.split(move |c| {
        if c == '\'' {
            quoted = !quoted;
        }
        c == ',' && !quoted
    })
    .filter_map(|s| {
        let num = s.trim_start().strip_prefix('#')?;
        num.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    })
}
