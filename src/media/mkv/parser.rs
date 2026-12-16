use super::ebml::{CLUSTER, EBML, INFO, MAX_FILE, Result, SEGMENT, TRACKS, invalid, next};
use super::fields::{Kind::*, Object, Schema, get, int, read, set};
use super::{blocks, tracks};
use crate::api::OmniValue;

pub(super) const INFO_SCHEMA: Schema = &[
    (0x2AD7B1, "timestamp_scale_ns", Uint),
    (0x4489, "duration_ticks", Float),
    (0x7BA9, "title", Text),
    (0x4D80, "muxing_app", Text),
    (0x5741, "writing_app", Text),
];
pub(super) const DEFAULT_SCALE: u64 = 1_000_000;
pub(super) const HEADER_SCHEMA: Schema = &[
    (0x4282, "doctype", Text),
    (0x4285, "doctype_read_version", Uint),
    (0x42F7, "ebml_read_version", Uint),
    (0x42F2, "max_id_length", Uint),
    (0x42F3, "max_size_length", Uint),
];

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue> {
    parse_as(input, "matroska")
}

pub(in crate::media) fn parse_as(mut input: &[u8], doctype: &str) -> Result<OmniValue> {
    if input.len() > MAX_FILE {
        return Err(invalid("fichier trop grand"));
    }
    let header = next(&mut input, false)?;
    if header.id != EBML {
        return Err(invalid("en-tête EBML absent"));
    }
    let header = read(header.data, HEADER_SCHEMA)?;
    if get(&header, "doctype").and_then(OmniValue::as_str) != Some(doctype) {
        return Err(invalid("DocType inattendu pour le conteneur demandé"));
    }
    if int(&header, "ebml_read_version").unwrap_or(1) > 1
        || int(&header, "doctype_read_version").unwrap_or(1) > 4
        || int(&header, "max_id_length").unwrap_or(4) != 4
        || !(1..=8).contains(&int(&header, "max_size_length").unwrap_or(8))
    {
        return Err(invalid(
            "version ou taille de VINT EBML non prise en charge",
        ));
    }
    let mut segment = None;
    while !input.is_empty() {
        let e = next(&mut input, true)?;
        match e.id {
            SEGMENT if segment.is_none() => segment = Some(e.data),
            0xEC | 0xBF => (),
            _ => return Err(invalid("plusieurs segments ou élément racine inattendu")),
        }
    }
    let segment = segment.ok_or_else(|| invalid("segment Matroska absent"))?;

    let mut scan = segment;
    let mut info = None;
    let mut descriptions = None;
    while !scan.is_empty() {
        let e = next(&mut scan, false)?;
        match e.id {
            INFO if info.is_none() => info = Some(read(e.data, INFO_SCHEMA)?),
            TRACKS if descriptions.is_none() => descriptions = Some(tracks::read(e.data)?),
            INFO | TRACKS => return Err(invalid("Info ou Tracks en double")),
            _ => (),
        }
    }
    let mut info = info.ok_or_else(|| invalid("Info Matroska absent"))?;
    let scale = int(&info, "timestamp_scale_ns").unwrap_or(DEFAULT_SCALE);
    if scale == 0 {
        return Err(invalid("TimestampScale nul"));
    }
    if get(&info, "duration_ticks")
        .and_then(OmniValue::as_float)
        .is_some_and(|n| n < 0.0)
    {
        return Err(invalid("Duration négative"));
    }
    set(
        &mut info,
        "timestamp_scale_ns",
        OmniValue::Integer(scale as i64),
    );
    let (tracks, numbers) = descriptions.ok_or_else(|| invalid("Tracks Matroska absent"))?;

    let mut packets = Vec::new();
    let mut scan = segment;
    while !scan.is_empty() {
        let e = next(&mut scan, false)?;
        if e.id == CLUSTER {
            blocks::read(e.data, &numbers, &mut packets)?;
        }
    }
    Ok(OmniValue::Map(Object::from([
        ("container".to_owned(), OmniValue::String(doctype.into())),
        ("info".to_owned(), OmniValue::Map(info)),
        ("tracks".to_owned(), OmniValue::Array(tracks)),
        ("packets".to_owned(), OmniValue::Array(packets)),
    ])))
}
