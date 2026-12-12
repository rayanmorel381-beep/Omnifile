use super::{lexer, value};
use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    geometry::{GeometryDocument, Mesh, MeshTopology},
};

/// Extracts LINE entities from an ASCII DXF ENTITIES section.
pub fn read(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    if input.len() > 32 * 1024 * 1024 {
        return Err(ExchangeError::Invalid("DXF exceeds 32 MiB"));
    }
    let text = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    let pairs = lexer::pairs(text).map_err(|_| ExchangeError::Invalid("invalid DXF code pairs"))?;
    let start = pairs
        .windows(2)
        .position(|w| w == [("0", "SECTION"), ("2", "ENTITIES")])
        .ok_or(ExchangeError::Invalid("DXF has no ENTITIES section"))?
        + 2;
    let end = pairs[start..]
        .iter()
        .position(|p| *p == ("0", "ENDSEC"))
        .ok_or(ExchangeError::Invalid(
            "DXF ENTITIES section is unterminated",
        ))?
        + start;
    let mut mesh = Mesh {
        topology: MeshTopology::Lines,
        ..Default::default()
    };
    let mut i = start;
    while i < end {
        let is_line = pairs[i] == ("0", "LINE");
        i += 1;
        if !is_line {
            continue;
        }
        let mut point: [Option<f64>; 6] = [None; 6];
        while i < end && pairs[i].0 != "0" {
            let (code, raw) = pairs[i];
            i += 1;
            let j = match code {
                "10" => 0,
                "20" => 1,
                "30" => 2,
                "11" => 3,
                "21" => 4,
                "31" => 5,
                _ => continue,
            };
            let n = raw
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or(ExchangeError::Invalid("invalid DXF coordinate"))?;
            point[j] = Some(n);
        }
        let [Some(ax), Some(ay), az, Some(bx), Some(by), bz] = point else {
            return Err(ExchangeError::Invalid("incomplete DXF LINE coordinates"));
        };
        let k = mesh.vertices.len() as u32;
        if k >= 250_000 {
            return Err(ExchangeError::Invalid("DXF vertex limit exceeded"));
        }
        mesh.vertices
            .push(value::vertex([ax, ay, az.unwrap_or(0.0)]));
        mesh.vertices
            .push(value::vertex([bx, by, bz.unwrap_or(0.0)]));
        mesh.indices.extend([k, k + 1]);
    }
    if mesh.vertices.is_empty() {
        return Err(ExchangeError::Unsupported("no DXF LINE entities to decode"));
    }
    Ok(value::document(mesh))
}
