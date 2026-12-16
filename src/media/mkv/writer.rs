use super::ebml::{EBML, INFO, Result, SEGMENT, TRACKS, element, put_uint, shape};
use super::fields::{get, require, set, write};
use super::parser::{DEFAULT_SCALE, INFO_SCHEMA};
use super::{blocks, tracks};
use crate::api::OmniValue;

fn write_header(doctype: &str) -> Result<Vec<u8>> {
    let mut head = Vec::new();
    for (id, value) in [
        (0x4286, 1),
        (0x42F7, 1),
        (0x42F2, 4),
        (0x42F3, 8),
        (0x4287, 4),
        (0x4285, 2),
    ] {
        put_uint(id, value, &mut head)?;
    }
    element(0x4282, doctype.as_bytes(), &mut head)?;
    let mut out = Vec::new();
    element(EBML, &head, &mut out)?;
    Ok(out)
}

fn write_info(info: &[(String, OmniValue)]) -> Result<Vec<u8>> {
    let mut normalized = Vec::new();
    for &(_, name, _) in INFO_SCHEMA {
        if let Some(v) = get(info, name) {
            if v.as_str().is_some_and(|s| s.len() > 4096) {
                return Err(shape("champ Info trop long"));
            }
            set(&mut normalized, name, v.clone());
        }
    }
    if get(info, "timestamp_scale_ns").is_none() {
        set(
            &mut normalized,
            "timestamp_scale_ns",
            OmniValue::Integer(DEFAULT_SCALE as i64),
        );
    }
    if require(&normalized, "timestamp_scale_ns")? == 0 {
        return Err(shape("TimestampScale nul"));
    }
    for app in ["muxing_app", "writing_app"] {
        if get(info, app).is_none() {
            set(&mut normalized, app, OmniValue::String("Omnifile".into()));
        }
    }
    write(INFO_SCHEMA, &normalized)
}

pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>> {
    write_as(value, "matroska")
}

pub(in crate::media) fn write_as(value: &OmniValue, doctype: &str) -> Result<Vec<u8>> {
    let root = value
        .as_map()
        .ok_or_else(|| shape("objet Matroska attendu"))?;
    if get(root, "container").and_then(OmniValue::as_str) != Some(doctype) {
        return Err(shape("DocType inattendu pour le conteneur demandé"));
    }
    let info = get(root, "info")
        .and_then(OmniValue::as_map)
        .ok_or_else(|| shape("objet info attendu"))?;
    let descriptions = get(root, "tracks")
        .and_then(OmniValue::as_array)
        .ok_or_else(|| shape("tableau tracks attendu"))?;
    let packets = get(root, "packets")
        .and_then(OmniValue::as_array)
        .ok_or_else(|| shape("tableau packets attendu"))?;
    let mut segment = Vec::new();
    element(INFO, &write_info(info)?, &mut segment)?;
    let (descriptions, numbers) = tracks::write(descriptions)?;
    element(TRACKS, &descriptions, &mut segment)?;
    blocks::write(packets, &numbers, &mut segment)?;
    let mut out = write_header(doctype)?;
    element(SEGMENT, &segment, &mut out)?;
    Ok(out)
}
