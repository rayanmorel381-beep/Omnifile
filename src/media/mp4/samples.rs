use super::lexer::{BoxView, Boxes, be32, count};
use super::value::{Atom, Body, MAX_ENTRIES};
use crate::api::ConvertError;
use crate::core::omni::errors::invalid_mp4 as invalid;

pub(super) fn validate(
    table: &Atom,
    media: &[usize],
    data_references: usize,
) -> Result<(Vec<[u8; 4]>, usize, usize), ConvertError> {
    let get = |kind| {
        table
            .find(kind)
            .ok_or_else(|| invalid("missing sample table"))
    };
    let codecs = codecs(get(b"stsd")?.raw(), data_references)?;
    let sizes = get(b"stsz")?.raw();
    let constant = be32(sizes, 4)? as usize;
    let sample_count = count(sizes, 8, if constant == 0 { 4 } else { 0 })?;
    let times = get(b"stts")?.raw();
    let time_count = count(times, 4, 8)?;
    let mut timed = 0usize;
    for i in 0..time_count {
        timed = timed
            .checked_add(be32(times, 8 + 8 * i)? as usize)
            .ok_or_else(|| invalid("sample timing overflow"))?;
        be32(times, 12 + 8 * i)?;
    }
    if timed != sample_count {
        return Err(invalid("sample timing count mismatch"));
    }
    let offsets = match (table.find(b"stco"), table.find(b"co64")) {
        (Some(atom), None) | (None, Some(atom)) => match &atom.body {
            Body::Offsets(values) => values,
            _ => return Err(invalid("invalid chunk offset body")),
        },
        _ => return Err(invalid("expected one chunk offset table")),
    };
    let stsc = get(b"stsc")?.raw();
    let rows = count(stsc, 4, 12)?;
    if rows == 0 && !offsets.is_empty() || rows != 0 && offsets.is_empty() {
        return Err(invalid("chunk table count mismatch"));
    }
    let mut sample_index = 0;
    for i in 0..rows {
        let start = be32(stsc, 8 + i * 12)? as usize;
        let per_chunk = be32(stsc, 12 + i * 12)? as usize;
        let description = be32(stsc, 16 + i * 12)? as usize;
        let end = if i + 1 == rows {
            offsets.len() + 1
        } else {
            be32(stsc, 20 + i * 12)? as usize
        };
        if (i == 0 && start != 1)
            || start == 0
            || start >= end
            || end > offsets.len() + 1
            || per_chunk == 0
            || description == 0
            || description > codecs.len()
        {
            return Err(invalid("invalid sample-to-chunk entry"));
        }
        for offset in &offsets[start - 1..end - 1] {
            if per_chunk > sample_count - sample_index {
                return Err(invalid("chunk exceeds sample count"));
            }
            let size = if constant == 0 {
                let mut n = 0usize;
                for sample in sample_index..sample_index + per_chunk {
                    n = n
                        .checked_add(be32(sizes, 12 + 4 * sample)? as usize)
                        .ok_or_else(|| invalid("sample size overflow"))?;
                }
                n
            } else {
                constant
                    .checked_mul(per_chunk)
                    .ok_or_else(|| invalid("sample size overflow"))?
            };
            sample_index += per_chunk;
            let cap = *media
                .get(offset.media)
                .ok_or_else(|| invalid("missing media data box"))?;
            if offset.byte >= cap || size > cap - offset.byte {
                return Err(invalid("chunk exceeds media data box"));
            }
        }
    }
    if sample_index != sample_count {
        return Err(invalid("unmapped samples"));
    }
    Ok((codecs, sample_count, offsets.len()))
}

fn codecs(input: &[u8], refs: usize) -> Result<Vec<[u8; 4]>, ConvertError> {
    let declared = be32(input, 4)? as usize;
    let mut boxes = Boxes::new(&input[8..]);
    let mut result = Vec::new();
    while let Some(BoxView {
        kind, data: bytes, ..
    }) = boxes.next()?
    {
        if result.len() >= declared
            || result.len() >= MAX_ENTRIES
            || matches!(&kind, b"encv" | b"enca" | b"encs")
        {
            return Err(invalid("invalid or encrypted sample entry"));
        }
        let index = bytes
            .get(6..8)
            .ok_or_else(|| invalid("truncated sample entry"))?;
        let index = usize::from(u16::from_be_bytes([index[0], index[1]]));
        if index == 0 || index > refs {
            return Err(invalid("external or invalid sample reference"));
        }
        result.push(kind);
    }
    if result.len() != declared || result.is_empty() {
        return Err(invalid("invalid sample description count"));
    }
    Ok(result)
}
