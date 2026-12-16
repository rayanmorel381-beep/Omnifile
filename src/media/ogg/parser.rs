use super::value::*;
use crate::core::omni::checksum::ogg_crc32;
use crate::{
    api::{ConvertError, OmniValue as V},
    media::packet_data::{hex, object},
};
use std::collections::BTreeMap;

fn page(input: &[u8]) -> Result<(Page<'_>, usize), ConvertError> {
    let h = input
        .get(..27)
        .ok_or_else(|| bad("truncated page header"))?;
    if &h[..4] != b"OggS" || h[4] != 0 || h[5] & !7 != 0 {
        return Err(bad("invalid capture pattern, version or flags"));
    }
    let start = 27 + usize::from(h[26]);
    let segments = input
        .get(27..start)
        .ok_or_else(|| bad("truncated segment table"))?;
    let size: usize = segments.iter().map(|&len| usize::from(len)).sum();
    let end = start + size;
    let payload = input
        .get(start..end)
        .ok_or_else(|| bad("truncated page payload"))?;
    let field32 = |at| u32::from_le_bytes(h[at..at + 4].try_into().expect("fixed page header"));
    if ogg_crc32(&input[..end]) != field32(22) {
        return Err(bad("page CRC mismatch"));
    }
    let granule = i64::from_le_bytes(h[6..14].try_into().expect("fixed page header"));
    Ok((
        Page {
            flags: h[5],
            granule,
            serial: field32(14),
            sequence: field32(18),
            segments,
            payload,
        },
        end,
    ))
}

#[derive(Default)]
struct Stream {
    expected_sequence: u32,
    partial: bool,
    ended: bool,
}

pub(in crate::media) fn scan(
    mut input: &[u8],
    mut visit: impl FnMut(Page<'_>) -> Result<(), ConvertError>,
) -> Result<(), ConvertError> {
    if input.is_empty() || input.len() > MAX_INPUT {
        return Err(bad("empty or oversized file"));
    }
    let mut streams = BTreeMap::<u32, Stream>::new();
    let mut count = 0;
    while !input.is_empty() {
        count += 1;
        if count > MAX_PAGES {
            return Err(bad("too many pages"));
        }
        let (page, size) = page(input)?;
        let bos = page.flags & 2 != 0;
        let eos = page.flags & 4 != 0;
        let continuation = page.flags & 1 != 0;
        let stream = match streams.entry(page.serial) {
            std::collections::btree_map::Entry::Vacant(slot) if bos => {
                slot.insert(Stream::default())
            }
            std::collections::btree_map::Entry::Occupied(slot) if !bos => slot.into_mut(),
            _ => return Err(bad("missing or duplicate stream start")),
        };
        if stream.ended
            || stream.partial != continuation
            || stream.expected_sequence != page.sequence
        {
            return Err(bad("invalid page sequence or continuation"));
        }
        if let Some(&last) = page.segments.last() {
            stream.partial = last == 255;
        }
        if eos && stream.partial {
            return Err(bad("stream ends during a packet"));
        }
        stream.expected_sequence = stream.expected_sequence.wrapping_add(1);
        stream.ended = eos;
        visit(page)?;
        input = &input[size..];
    }
    if streams.values().any(|s| !s.ended) {
        return Err(bad("missing end-of-stream page"));
    }
    Ok(())
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    scan(input, |_| Ok(()))
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError> {
    let mut pages = Vec::new();
    scan(input, |page| {
        pages.push(page_value(&page));
        Ok(())
    })?;
    Ok(V::Map(document(pages)))
}

pub(in crate::media) fn document(pages: Vec<V>) -> Vec<(String, V)> {
    vec![
        ("representation".into(), V::String(REPRESENTATION.into())),
        ("pages".into(), V::Array(pages)),
    ]
}

pub(in crate::media) fn page_value(page: &Page<'_>) -> V {
    object([
        ("flags", V::Integer(i64::from(page.flags))),
        ("granule", V::Integer(page.granule)),
        ("serial", V::Integer(i64::from(page.serial))),
        ("sequence", V::Integer(i64::from(page.sequence))),
        ("laces_hex", V::String(hex(page.segments))),
        (
            "payload_hex",
            V::Array(
                page.payload
                    .chunks(2048)
                    .map(|b| V::String(hex(b)))
                    .collect(),
            ),
        ),
    ])
}
