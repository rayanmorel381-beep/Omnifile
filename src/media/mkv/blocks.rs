use super::binary::{hex, unhex};
use super::ebml::{
    CLUSTER, MAX_PACKETS, MAX_PAYLOAD, Result, element, encode_vint, invalid, next, put_uint,
    shape, uint, vint,
};
use super::fields::{Object, get, require};
use crate::api::OmniValue::{self, Bool, Integer, Map, String as Text};
use std::collections::BTreeSet;

const TIMESTAMP: u32 = 0xE7;
const SIMPLE: u32 = 0xA3;

pub(super) fn parse_block(mut data: &[u8], base: i64, tracks: &BTreeSet<u64>) -> Result<OmniValue> {
    let (track, _) = vint(&mut data, false)?;
    let header = data
        .get(..3)
        .ok_or_else(|| invalid("bloc Matroska tronqué"))?;
    let payload = &data[3..];
    if !tracks.contains(&track) || payload.len() > MAX_PAYLOAD {
        return Err(invalid("piste de bloc inconnue ou payload trop grand"));
    }
    let timestamp = base
        .checked_add(i64::from(i16::from_be_bytes([header[0], header[1]])))
        .ok_or_else(|| invalid("timestamp de bloc hors limites"))?;
    let flags = header[2];
    if flags & 0x06 != 0 {
        return Err(invalid(
            "blocs Matroska à trames groupées (lacing) non pris en charge",
        ));
    }
    Ok(Map(Object::from([
        ("track".into(), Integer(track as i64)),
        ("timestamp_ticks".into(), Integer(timestamp)),
        ("keyframe".into(), Bool(flags & 0x80 != 0)),
        ("invisible".into(), Bool(flags & 0x08 != 0)),
        ("discardable".into(), Bool(flags & 1 != 0)),
        ("payload_hex".into(), Text(hex(payload))),
    ])))
}

pub(super) fn read(raw: &[u8], tracks: &BTreeSet<u64>, output: &mut Vec<OmniValue>) -> Result<()> {
    let mut scan = raw;
    let mut time = None;
    while !scan.is_empty() {
        let e = next(&mut scan, false)?;
        if e.id == TIMESTAMP {
            if time.is_some() {
                return Err(invalid("timestamp de cluster en double"));
            }
            time = Some(
                i64::try_from(uint(e.data)?)
                    .map_err(|_| invalid("timestamp de cluster hors limites"))?,
            );
        }
    }
    let time = time.ok_or_else(|| invalid("timestamp de cluster absent"))?;
    let mut scan = raw;
    while !scan.is_empty() {
        let e = next(&mut scan, false)?;
        match e.id {
            SIMPLE | 0xA0 => {
                if output.len() == MAX_PACKETS {
                    return Err(invalid("nombre limite de paquets dépassé"));
                }
                output.push(if e.id == SIMPLE {
                    parse_block(e.data, time, tracks)?
                } else {
                    super::group::read(e.data, time, tracks)?
                });
            }
            0xAF => return Err(invalid("EncryptedBlock non pris en charge")),
            _ => (),
        }
    }
    Ok(())
}

pub(super) fn write(
    packets: &[OmniValue],
    tracks: &BTreeSet<u64>,
    out: &mut Vec<u8>,
) -> Result<()> {
    if packets.len() > MAX_PACKETS {
        return Err(shape("nombre limite de paquets dépassé"));
    }
    let mut cluster = Vec::new();
    let mut base = 0;
    for packet in packets {
        let fields = packet
            .as_map()
            .ok_or_else(|| shape("objet paquet attendu"))?;
        let track = require(fields, "track")?;
        if !tracks.contains(&track) {
            return Err(shape("piste de paquet inconnue"));
        }
        let time = get(fields, "timestamp_ticks")
            .and_then(OmniValue::as_integer)
            .ok_or_else(|| shape("timestamp_ticks : entier attendu"))?;

        let relative = |signed: i64, unsigned: i64| {
            signed
                .checked_sub(unsigned)
                .and_then(|n| i16::try_from(n).ok())
        };
        if cluster.is_empty() || relative(time, base).is_none() {
            if !cluster.is_empty() {
                element(CLUSTER, &cluster, out)?;
            }
            cluster.clear();
            base = time.max(0);
            put_uint(TIMESTAMP, base as u64, &mut cluster)?;
        }
        let offset = relative(time, base).ok_or_else(|| shape("timestamp négatif hors limites"))?;
        let mut flags = 0;
        for (name, bit) in [("keyframe", 0x80), ("invisible", 0x08), ("discardable", 1)] {
            if let Some(value) = get(fields, name)
                && value
                    .as_bool()
                    .ok_or_else(|| shape("indicateur de bloc invalide"))?
            {
                flags |= bit;
            }
        }
        let hex = get(fields, "payload_hex")
            .and_then(OmniValue::as_str)
            .ok_or_else(|| shape("payload_hex : chaîne attendue"))?;
        if out
            .len()
            .saturating_add(cluster.len())
            .saturating_add(hex.len() / 2)
            > super::ebml::MAX_FILE
        {
            return Err(shape("taille limite du conteneur dépassée"));
        }
        let payload = unhex(hex, MAX_PAYLOAD)?;
        let mut block = Vec::with_capacity(payload.len() + 11);
        encode_vint(track, &mut block)?;
        block.extend_from_slice(&offset.to_be_bytes());
        let grouped = get(fields, "block_group")
            .map(|value| value.as_bool().ok_or_else(|| shape("block_group invalide")))
            .transpose()?
            .unwrap_or(false);
        block.push(if grouped { flags & 8 } else { flags });
        block.extend_from_slice(&payload);
        if grouped {
            super::group::write(&block, fields, &mut cluster)?;
        } else {
            if ["duration_ticks", "discard_padding_ns", "reference_blocks"]
                .iter()
                .any(|key| get(fields, key).is_some())
            {
                return Err(shape("métadonnées BlockGroup sans block_group"));
            }
            element(SIMPLE, &block, &mut cluster)?;
        }
    }
    if !cluster.is_empty() {
        element(CLUSTER, &cluster, out)?;
    }
    Ok(())
}
