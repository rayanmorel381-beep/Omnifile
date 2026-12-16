use super::packet::{self, bad};
use crate::{
    api::{ConvertError, OmniValue as V},
    media::{ogg, packet_data::object},
};

#[derive(Default)]
struct Stream {
    serial: Option<u32>,
    packet: Vec<u8>,
    packets: usize,
    header: Option<V>,
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    inspect(input, None).map(|_| ())
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError> {
    let mut pages = Vec::new();
    let header = inspect(input, Some(&mut pages))?;
    let mut root = ogg::parser::document(pages);
    root.push(("opus".into(), header));
    Ok(V::Map(root))
}

fn inspect(input: &[u8], mut pages: Option<&mut Vec<V>>) -> Result<V, ConvertError> {
    let mut stream = Stream::default();
    ogg::parser::scan(input, |page| {
        if *stream.serial.get_or_insert(page.serial) != page.serial {
            return Err(bad("chained or multiplexed Opus is outside this profile"));
        }
        let first = stream.packets == 0;
        if first && (page.flags & 2 == 0 || page.granule != 0 || page.segments.last() == Some(&255))
        {
            return Err(bad("OpusHead must finish on the initial BOS page"));
        }
        let mut offset = 0;
        for &lace in page.segments {
            let end = offset + usize::from(lace);
            let cap = if stream.packets == 1 {
                1024 * 1024
            } else {
                64 * 1024
            };
            if stream.packet.len() + (end - offset) > cap {
                return Err(bad("oversized packet"));
            }
            stream.packet.extend_from_slice(&page.payload[offset..end]);
            offset = end;
            if lace == 255 {
                continue;
            }
            match stream.packets {
                0 => stream.header = Some(head(&stream.packet)?),
                1 => tags(&stream.packet)?,
                _ => packet::audio(&stream.packet)?,
            }
            stream.packets += 1;
            stream.packet.clear();
        }
        if first && stream.packets != 1 {
            return Err(bad("initial page must contain only OpusHead"));
        }
        if let Some(pages) = pages.as_deref_mut() {
            pages.push(ogg::parser::page_value(&page));
        }
        Ok(())
    })
    .map_err(|e| ConvertError::parse(format!("opus container: {e}")))?;
    if stream.packets < 3 {
        return Err(bad("Opus comment or audio packets are missing"));
    }
    stream.header.ok_or_else(|| bad("missing OpusHead"))
}

fn head(data: &[u8]) -> Result<V, ConvertError> {
    if data.len() != 19
        || !data.starts_with(b"OpusHead")
        || data[8] != 1
        || data[18] != 0
        || !(1..=2).contains(&data[9])
    {
        return Err(bad(
            "expected Opus v1 mono/stereo identification header (mapping family 0)",
        ));
    }
    Ok(object([
        ("channels", V::Integer(i64::from(data[9]))),
        (
            "pre_skip",
            V::Integer(i64::from(u16::from_le_bytes([data[10], data[11]]))),
        ),
        (
            "input_sample_rate_hz",
            V::Integer(i64::from(u32::from_le_bytes(
                data[12..16].try_into().expect("fixed OpusHead"),
            ))),
        ),
        (
            "output_gain_q8",
            V::Integer(i64::from(i16::from_le_bytes([data[16], data[17]]))),
        ),
    ]))
}

fn tags(data: &[u8]) -> Result<(), ConvertError> {
    let mut rest = data
        .strip_prefix(b"OpusTags")
        .ok_or_else(|| bad("missing OpusTags"))?;
    let read = |s: &mut &[u8]| {
        let number = s.get(..4).ok_or_else(|| bad("truncated OpusTags field"))?;
        *s = &s[4..];
        Ok::<usize, ConvertError>(
            u32::from_le_bytes(number.try_into().expect("four bytes")) as usize
        )
    };
    let string = |s: &mut &[u8]| {
        let len = read(s)?;
        let raw = s.get(..len).ok_or_else(|| bad("truncated OpusTags text"))?;
        std::str::from_utf8(raw).map_err(|_| bad("non-UTF-8 OpusTags text"))?;
        *s = &s[len..];
        Ok::<(), ConvertError>(())
    };
    string(&mut rest)?;
    let comments = read(&mut rest)?;
    if comments > rest.len() / 4 {
        return Err(bad("invalid OpusTags comment count"));
    }
    for _ in 0..comments {
        string(&mut rest)?;
    }
    Ok(())
}
