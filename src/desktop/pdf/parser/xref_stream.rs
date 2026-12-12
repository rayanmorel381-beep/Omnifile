use std::collections::HashMap;

use super::{
    super::filters,
    objects,
    syntax::Value,
    xref::{Entry, Section},
};

pub(in crate::desktop::pdf) fn read(
    input: &[u8],
    remaining: &mut Option<usize>,
) -> Option<Section> {
    let (_, trailer, after) = objects::header(input)?;
    if trailer.get(b"Type")?.name()? != b"XRef" {
        return None;
    }
    let [kind, first, second] = trailer.get(b"W")?.array()? else {
        return None;
    };
    let widths = [kind.number()?, first.number()?, second.number()?];
    if widths.iter().any(|&n| n > 8) {
        return None;
    }
    let stride = widths.iter().sum::<usize>();
    if stride == 0 {
        return None;
    }
    let size = trailer.get(b"Size")?.number()?;
    let default = [Value::Number(0), Value::Number(size)];
    let ranges = match trailer.get(b"Index") {
        Some(index) => index.array()?,
        None => &default,
    };
    if !ranges.len().is_multiple_of(2) {
        return None;
    }
    let data = objects::stream_bytes(after, trailer.get(b"Length")?.number()?)?;
    let data = filters::decode(&trailer, data)?;
    let mut rows = data.chunks_exact(stride);
    if !rows.remainder().is_empty() {
        return None;
    }
    let mut entries = HashMap::new();
    for pair in ranges.chunks_exact(2) {
        let start = pair[0].number()?;
        let count = pair[1].number()?;
        *remaining = (*remaining)?.checked_sub(count);
        (*remaining)?;
        let end = start.checked_add(count)?;
        if end > size {
            return None;
        }
        for id in start..end {
            let row = rows.next()?;
            let (kind, last) = row.split_at(widths[0]);
            let (first, second) = last.split_at(widths[1]);
            let entry = match if kind.is_empty() { 1 } else { number(kind)? } {
                1 => Entry::Regular(number(first)?, number(second)?),
                2 => Entry::Packed(number(first)?, number(second)?),
                _ => Entry::Free,
            };
            if entries.insert(id, entry).is_some() {
                return None;
            }
        }
    }
    if rows.next().is_some() {
        return None;
    }
    Some(Section { entries, trailer })
}

fn number(bytes: &[u8]) -> Option<usize> {
    bytes.iter().try_fold(0usize, |value, &byte| {
        value.checked_mul(256)?.checked_add(byte.into())
    })
}
