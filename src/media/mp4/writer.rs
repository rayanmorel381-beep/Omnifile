use super::value::{Atom, Body, MAX_INPUT};
use crate::api::ConvertError;
use crate::core::omni::errors::invalid_mp4 as invalid;

pub(super) fn write(atoms: &[Atom]) -> Result<Vec<u8>, ConvertError> {
    super::track::read(atoms)?;
    let mut total = 0usize;
    let mut media = Vec::new();
    for atom in atoms {
        if &atom.kind == b"mdat" {
            media.push(total + 8);
        }
        total = add(total, size(atom)?)?;
    }
    let mut output = Vec::with_capacity(total);
    for atom in atoms {
        emit(atom, &media, &mut output)?;
    }
    Ok(output)
}

fn add(a: usize, b: usize) -> Result<usize, ConvertError> {
    a.checked_add(b)
        .filter(|n| *n <= MAX_INPUT)
        .ok_or_else(|| invalid("output exceeds 64 MiB container limit"))
}

fn size(atom: &Atom) -> Result<usize, ConvertError> {
    let payload = match &atom.body {
        Body::Raw(data) => data.len(),
        Body::Children(children) => children.iter().try_fold(0, |sum, a| add(sum, size(a)?))?,
        Body::Offsets(values) => 8 + values.len() * if &atom.kind == b"co64" { 8 } else { 4 },
    };
    add(8, payload)
}

fn emit(atom: &Atom, media: &[usize], out: &mut Vec<u8>) -> Result<(), ConvertError> {
    out.extend_from_slice(&(size(atom)? as u32).to_be_bytes());
    out.extend_from_slice(&atom.kind);
    match &atom.body {
        Body::Raw(data) => out.extend_from_slice(data),
        Body::Children(children) => {
            for child in children {
                emit(child, media, out)?;
            }
        }
        Body::Offsets(values) => {
            out.extend_from_slice(&0u32.to_be_bytes());
            out.extend_from_slice(&(values.len() as u32).to_be_bytes());
            for offset in values {
                let base = media
                    .get(offset.media)
                    .ok_or_else(|| invalid("unknown media box for chunk"))?;
                let absolute = add(*base, offset.byte)?;
                if &atom.kind == b"co64" {
                    out.extend_from_slice(&(absolute as u64).to_be_bytes());
                } else {
                    out.extend_from_slice(&(absolute as u32).to_be_bytes());
                }
            }
        }
    }
    Ok(())
}
