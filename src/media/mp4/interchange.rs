use super::value::{
    Atom, Body, MAX_BOXES, MAX_DEPTH, MAX_ENTRIES, MAX_INPUT, Offset, container, unsupported,
};
use crate::api::{ConvertError, OmniValue as V};
use crate::core::omni::errors::invalid_mp4 as invalid;

pub(super) fn encode(atom: &Atom) -> V {
    let kind = V::String(hex(&atom.kind));
    let (key, value) = match &atom.body {
        Body::Children(values) => ("children", V::Array(values.iter().map(encode).collect())),
        Body::Raw(bytes) => ("data", V::String(hex(bytes))),
        Body::Offsets(values) => (
            "chunks",
            V::Array(
                values
                    .iter()
                    .map(|offset| {
                        V::Array(vec![
                            V::Integer(offset.media as i64),
                            V::Integer(offset.byte as i64),
                        ])
                    })
                    .collect(),
            ),
        ),
    };
    V::Map(vec![("type".into(), kind), (key.into(), value)])
}

pub(super) fn decode(value: &V) -> Result<Vec<Atom>, ConvertError> {
    sequence(value, &mut (MAX_BOXES, MAX_INPUT), 0)
}

fn sequence(
    value: &V,
    budget: &mut (usize, usize),
    depth: usize,
) -> Result<Vec<Atom>, ConvertError> {
    let array = list(value)?;
    if depth > MAX_DEPTH || array.len() > budget.0 {
        return Err(invalid("too many MP4 interchange boxes"));
    }
    budget.0 -= array.len();
    let mut result = Vec::with_capacity(array.len());
    for value in array {
        let kind: [u8; 4] = unhex(field(value, "type")?, 4)?
            .try_into()
            .map_err(|_| invalid("box type must be four bytes"))?;
        if unsupported(&kind, depth == 0) || depth != 0 && &kind == b"mdat" {
            return Err(invalid("unsupported MP4 interchange box"));
        }
        let body = if container(&kind) {
            Body::Children(sequence(field(value, "children")?, budget, depth + 1)?)
        } else if matches!(&kind, b"stco" | b"co64") {
            let offsets = list(field(value, "chunks")?)?;
            let width = if &kind == b"co64" { 8 } else { 4 };
            if offsets.len() > MAX_ENTRIES || offsets.len() * width > budget.1 {
                return Err(invalid("too many MP4 interchange offsets"));
            }
            budget.1 -= offsets.len() * width;
            let offsets = offsets
                .iter()
                .map(|offset| match list(offset)? {
                    [media, byte] => Ok(Offset {
                        media: unsigned(media)?,
                        byte: unsigned(byte)?,
                    }),
                    _ => Err(invalid("expected [media, offset]")),
                })
                .collect::<Result<_, _>>()?;
            Body::Offsets(offsets)
        } else {
            let bytes = unhex(field(value, "data")?, budget.1)?;
            budget.1 -= bytes.len();
            Body::Raw(bytes)
        };
        result.push(Atom { kind, body });
    }
    Ok(result)
}

pub(super) fn field<'a>(value: &'a V, key: &str) -> Result<&'a V, ConvertError> {
    if let V::Map(fields) = value {
        let mut matches = fields.iter().filter(|entry| entry.0 == key);
        if let Some(entry) = matches.next()
            && matches.next().is_none()
        {
            return Ok(&entry.1);
        }
    }
    Err(invalid("missing or duplicate MP4 interchange field"))
}

fn unsigned(value: &V) -> Result<usize, ConvertError> {
    match value {
        V::Integer(n) => usize::try_from(*n).map_err(|_| invalid("invalid unsigned value")),
        _ => Err(invalid("expected unsigned integer")),
    }
}

fn list(value: &V) -> Result<&[V], ConvertError> {
    match value {
        V::Array(values) => Ok(values),
        _ => Err(invalid("expected MP4 interchange array")),
    }
}

fn hex(data: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut result = String::with_capacity(data.len() * 2);
    for &byte in data {
        result.push(HEX[usize::from(byte >> 4)] as char);
        result.push(HEX[usize::from(byte & 15)] as char);
    }
    result
}

fn unhex(data: &V, limit: usize) -> Result<Vec<u8>, ConvertError> {
    let data = data
        .as_str()
        .ok_or_else(|| invalid("expected hexadecimal string"))?
        .as_bytes();
    if data.len() % 2 != 0 || data.len() / 2 > limit {
        return Err(invalid("invalid hex payload length"));
    }
    data.chunks_exact(2)
        .map(|p| {
            let decode = |digit: u8| {
                (digit as char)
                    .to_digit(16)
                    .map(|v| v as u8)
                    .ok_or_else(|| invalid("invalid hexadecimal digit"))
            };
            Ok((decode(p[0])? << 4) | decode(p[1])?)
        })
        .collect()
}
