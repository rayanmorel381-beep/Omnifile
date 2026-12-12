use super::ebml::{MAX_TRACKS, Result, element, invalid, next, put_uint, shape};
use super::fields::{self, Kind::*, Object, Schema, get, int, read_field, require, set};
use crate::api::OmniValue;
use std::collections::BTreeSet;

const TRACK: u32 = 0xAE;
const VID: u32 = 0xE0;
const AUD: u32 = 0xE1;
const COMMON: Schema = &[
    (0xD7, "number", Uint),
    (0x73C5, "uid", Uid),
    (0x83, "type", Uint),
    (0x86, "codec_id", Text),
    (0x63A2, "codec_private_hex", Hex),
    (0x23E383, "default_duration_ns", Uint),
    (0x536E, "name", Text),
    (0x22B59C, "language", Text),
    (0x22B59D, "language_bcp47", Text),
    (0x56AA, "codec_delay_ns", Uint),
    (0x56BB, "seek_preroll_ns", Uint),
    (0x88, "flag_default", Uint),
    (0xB9, "flag_enabled", Uint),
    (0x55AA, "flag_forced", Uint),
];
const VIDEO: Schema = &[
    (0xB0, "pixel_width", Uint),
    (0xBA, "pixel_height", Uint),
    (0x54B0, "display_width", Uint),
    (0x54BA, "display_height", Uint),
    (0x54B2, "display_unit", Uint),
    (0x9A, "interlaced", Uint),
    (0x54AA, "crop_bottom", Uint),
    (0x54BB, "crop_top", Uint),
    (0x54CC, "crop_left", Uint),
    (0x54DD, "crop_right", Uint),
];
const AUDIO: Schema = &[
    (0xB5, "sampling_frequency", Float),
    (0x78B5, "output_sampling_frequency", Float),
    (0x9F, "channels", Uint),
    (0x6264, "bit_depth", Uint),
];

fn validate(obj: &[(String, OmniValue)]) -> Result<()> {
    let n = require(obj, "number")?;
    if n == 0 || n >= (1 << 56) - 1 {
        return Err(shape("numéro de piste invalide"));
    }
    if get(obj, "codec_id")
        .and_then(OmniValue::as_str)
        .filter(|s| !s.is_empty() && s.is_ascii())
        .is_none()
    {
        return Err(shape("CodecID de piste absent ou invalide"));
    }
    let kind = require(obj, "type")?;
    match kind {
        1 => {
            let video = get(obj, "video")
                .and_then(OmniValue::as_map)
                .ok_or_else(|| shape("paramètres vidéo absents"))?;
            if !["pixel_width", "pixel_height"]
                .iter()
                .all(|key| int(video, key).is_some_and(|n| n != 0))
            {
                return Err(shape("dimensions vidéo invalides"));
            }
        }
        2 => {
            let audio = get(obj, "audio")
                .and_then(OmniValue::as_map)
                .ok_or_else(|| shape("paramètres audio absents"))?;
            if get(audio, "channels").is_some() && int(audio, "channels").unwrap_or(0) == 0 {
                return Err(shape("nombre de canaux audio invalide"));
            }
        }
        17 => (),
        _ => return Err(shape("type de piste non pris en charge")),
    }
    Ok(())
}

fn read_track(mut raw: &[u8]) -> Result<Object> {
    let mut out = Object::new();
    while !raw.is_empty() {
        let e = next(&mut raw, false)?;
        match e.id {
            VID | AUD => {
                let (name, schema) = if e.id == VID {
                    ("video", VIDEO)
                } else {
                    ("audio", AUDIO)
                };
                if get(&out, name).is_some() {
                    return Err(invalid("description audio ou vidéo en double"));
                }
                set(
                    &mut out,
                    name,
                    OmniValue::Map(fields::read(e.data, schema)?),
                );
            }
            0x6D80 | 0x23314F | 0x537F => {
                return Err(invalid(
                    "encodage de piste ou chronologie non pris en charge",
                ));
            }
            _ => read_field(e.id, e.data, COMMON, &mut out)?,
        }
    }
    validate(&out)?;
    Ok(out)
}

fn track_set(tracks: &[OmniValue]) -> Result<BTreeSet<u64>> {
    let mut numbers = BTreeSet::new();
    let mut uids = BTreeSet::new();
    if tracks.is_empty() || tracks.len() > MAX_TRACKS {
        return Err(shape("nombre de pistes hors limites"));
    }
    for track in tracks {
        let fields = track.as_map().ok_or_else(|| shape("objet piste attendu"))?;
        let n = require(fields, "number")?;
        let uid = get(fields, "uid")
            .and_then(OmniValue::as_str)
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| int(fields, "uid"))
            .ok_or_else(|| shape("UID de piste absent"))?;
        if uid == 0 || !numbers.insert(n) || !uids.insert(uid) {
            return Err(shape("numéro ou UID de piste en double ou invalide"));
        }
    }
    Ok(numbers)
}

pub(super) fn read(mut raw: &[u8]) -> Result<(Vec<OmniValue>, BTreeSet<u64>)> {
    let mut tracks = Vec::new();
    while !raw.is_empty() {
        let e = next(&mut raw, false)?;
        if e.id == TRACK {
            if tracks.len() == MAX_TRACKS {
                return Err(invalid("trop de pistes"));
            }
            tracks.push(OmniValue::Map(read_track(e.data)?));
        }
    }
    let numbers = track_set(&tracks)?;
    Ok((tracks, numbers))
}

pub(super) fn write(tracks: &[OmniValue]) -> Result<(Vec<u8>, BTreeSet<u64>)> {
    let numbers = track_set(tracks)?;
    let mut out = Vec::new();
    for track in tracks {
        let obj = track.as_map().ok_or_else(|| shape("objet piste attendu"))?;
        validate(obj)?;
        let mut raw = fields::write(COMMON, obj)?;
        put_uint(0x9C, 0, &mut raw)?; // Only unlaced blocks are emitted.
        for (id, key, schema) in [(VID, "video", VIDEO), (AUD, "audio", AUDIO)] {
            if let Some(value) = get(obj, key) {
                let fields = value
                    .as_map()
                    .ok_or_else(|| shape("paramètres de piste invalides"))?;
                element(id, &fields::write(schema, fields)?, &mut raw)?;
            }
        }
        element(TRACK, &raw, &mut out)?;
    }
    Ok((out, numbers))
}
