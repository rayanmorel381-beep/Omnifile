use super::{
    blocks,
    ebml::{Result, element, invalid, next, put_uint, shape, uint},
    fields::{get, set},
};
use crate::api::OmniValue as V;
use std::collections::BTreeSet;

const BLOCK: u32 = 0xA1;
const DURATION: u32 = 0x9B;
const REFERENCE: u32 = 0xFB;
const PADDING: u32 = 0x75A2;

pub(super) fn read(mut raw: &[u8], time: i64, tracks: &BTreeSet<u64>) -> Result<V> {
    let (mut block, mut duration, mut padding) = (None, None, None);
    let mut references = Vec::new();
    while !raw.is_empty() {
        let e = next(&mut raw, false)?;
        match e.id {
            BLOCK if block.is_none() => block = Some(blocks::parse_block(e.data, time, tracks)?),
            DURATION if duration.is_none() => {
                duration = Some(
                    i64::try_from(uint(e.data)?)
                        .map_err(|_| invalid("BlockDuration hors limites"))?,
                );
            }
            PADDING if padding.is_none() => padding = Some(signed(e.data)?),
            REFERENCE if references.len() < 64 => references.push(V::Integer(signed(e.data)?)),
            0xEC | 0xBF => (),
            _ => return Err(invalid("champ BlockGroup non pris en charge ou en double")),
        }
    }
    let Some(V::Map(mut value)) = block else {
        return Err(invalid("BlockGroup sans Block"));
    };
    set(&mut value, "keyframe", V::Bool(references.is_empty()));
    set(&mut value, "discardable", V::Bool(false));
    set(&mut value, "block_group", V::Bool(true));
    if let Some(duration) = duration {
        set(&mut value, "duration_ticks", V::Integer(duration));
    }
    if let Some(padding) = padding {
        set(&mut value, "discard_padding_ns", V::Integer(padding));
    }
    if !references.is_empty() {
        set(&mut value, "reference_blocks", V::Array(references));
    }
    Ok(V::Map(value))
}

fn signed(data: &[u8]) -> Result<i64> {
    if !(1..=8).contains(&data.len()) {
        return Err(invalid("entier EBML signé invalide"));
    }
    let mut bytes = [if data[0] & 128 != 0 { 255 } else { 0 }; 8];
    bytes[8 - data.len()..].copy_from_slice(data);
    Ok(i64::from_be_bytes(bytes))
}

pub(super) fn write(block: &[u8], fields: &[(String, V)], output: &mut Vec<u8>) -> Result<()> {
    let references = get(fields, "reference_blocks")
        .map(|v| {
            v.as_array()
                .filter(|items| items.len() <= 64)
                .ok_or_else(|| shape("reference_blocks invalide"))
        })
        .transpose()?
        .unwrap_or(&[]);
    if let Some(keyframe) = get(fields, "keyframe")
        && keyframe.as_bool() != Some(references.is_empty())
    {
        return Err(shape("keyframe doit correspondre aux ReferenceBlock"));
    }
    if let Some(discardable) = get(fields, "discardable")
        && discardable.as_bool() != Some(false)
    {
        return Err(shape("discardable invalide pour BlockGroup"));
    }
    let mut group = Vec::new();
    element(BLOCK, block, &mut group)?;
    if let Some(v) = get(fields, "duration_ticks") {
        let value = v
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(|| shape("duration_ticks invalide"))?;
        put_uint(DURATION, value, &mut group)?;
    }
    if let Some(value) = get(fields, "discard_padding_ns") {
        let value = value
            .as_integer()
            .ok_or_else(|| shape("discard_padding_ns invalide"))?;
        element(PADDING, &value.to_be_bytes(), &mut group)?;
    }
    for value in references {
        let value = value
            .as_integer()
            .ok_or_else(|| shape("reference_blocks invalide"))?;
        element(REFERENCE, &value.to_be_bytes(), &mut group)?;
    }
    element(0xA0, &group, output)
}
