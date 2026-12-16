use super::lexer::{BoxView, Boxes, be32, be64, count};
use super::value::{Atom, Body, MAX_BOXES, MAX_DEPTH, MAX_INPUT, Offset, container, unsupported};
use crate::api::ConvertError;
use crate::core::omni::errors::invalid_mp4 as invalid;
use std::ops::Range;

pub(super) fn read(input: &[u8]) -> Result<(Vec<Atom>, Vec<crate::api::OmniValue>), ConvertError> {
    if input.len() > MAX_INPUT {
        return Err(invalid("input exceeds 64 MiB container limit"));
    }
    let mut boxes = Boxes::new(input);
    let mut media = Vec::new();
    let mut budget = MAX_BOXES;
    while let Some(BoxView { kind, start, data }) = boxes.next()? {
        if budget == 0 {
            return Err(invalid("too many top-level boxes"));
        }
        budget -= 1;
        if &kind == b"mdat" {
            media.push(start..start + data.len());
        }
    }
    let mut budget = MAX_BOXES;
    let atoms = parse_sequence(input, &media, &mut budget, 0)?;
    let tracks = super::track::read(&atoms)?;
    Ok((atoms, tracks))
}

fn parse_sequence(
    input: &[u8],
    media: &[Range<usize>],
    budget: &mut usize,
    depth: usize,
) -> Result<Vec<Atom>, ConvertError> {
    if depth > MAX_DEPTH {
        return Err(invalid("too many nested boxes"));
    }
    let mut atoms = Vec::new();
    let mut boxes = Boxes::new(input);
    while let Some(BoxView {
        kind, data: bytes, ..
    }) = boxes.next()?
    {
        *budget = budget
            .checked_sub(1)
            .ok_or_else(|| invalid("too many boxes"))?;
        if unsupported(&kind, depth == 0) || depth != 0 && &kind == b"mdat" {
            return Err(invalid(
                "unsupported fragmented, external, or offset-dependent box",
            ));
        }
        let body = if container(&kind) {
            Body::Children(parse_sequence(bytes, media, budget, depth + 1)?)
        } else if matches!(&kind, b"stco" | b"co64") {
            Body::Offsets(offsets(bytes, media, &kind == b"co64")?)
        } else {
            Body::Raw(bytes.to_vec())
        };
        atoms.push(Atom { kind, body });
    }
    Ok(atoms)
}

fn offsets(input: &[u8], media: &[Range<usize>], wide: bool) -> Result<Vec<Offset>, ConvertError> {
    let width = if wide { 8 } else { 4 };
    if be32(input, 0)? != 0 {
        return Err(invalid("unknown chunk-offset table version"));
    }
    (0..count(input, 4, width)?)
        .map(|i| {
            let at = 8 + width * i;
            let absolute = if wide {
                be64(input, at)?
            } else {
                u64::from(be32(input, at)?)
            };
            let absolute = usize::try_from(absolute).map_err(|_| invalid("chunk out of range"))?;
            let index = media.partition_point(|range| range.end <= absolute);
            let range = media
                .get(index)
                .filter(|range| range.contains(&absolute))
                .ok_or_else(|| invalid("chunk offset outside media data"))?;
            Ok(Offset {
                media: index,
                byte: absolute - range.start,
            })
        })
        .collect()
}
