use super::value::{MaoProject, MaoTrack, ProjectFormat};
use crate::core::omni::errors::MaoError;
use std::collections::BTreeMap;
fn u16be(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}
fn u32be(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}
fn vlq(b: &[u8], p: &mut usize) -> Result<u32, MaoError> {
    let mut n = 0;
    for _ in 0..4 {
        let v = *b.get(*p).ok_or(MaoError::Invalid("truncated MIDI VLQ"))?;
        *p += 1;
        n = (n << 7) | u32::from(v & 0x7f);
        if v & 0x80 == 0 {
            return Ok(n);
        }
    }
    Err(MaoError::Invalid("invalid MIDI VLQ"))
}
pub fn parse(input: &[u8]) -> Result<MaoProject, MaoError> {
    if input.len() < 14 || &input[..4] != b"MThd" || u32be(&input[4..8]) != 6 {
        return Err(MaoError::Invalid("invalid MIDI header"));
    }
    let format = u16be(&input[8..10]);
    let count = usize::from(u16be(&input[10..12]));
    if format > 2 || count == 0 {
        return Err(MaoError::Invalid("unsupported MIDI format"));
    }
    let mut at = 14;
    let mut tracks = Vec::with_capacity(count);
    let mut tempo = 120;
    for index in 0..count {
        if input.get(at..at + 4) != Some(b"MTrk") {
            return Err(MaoError::Invalid("missing MIDI track chunk"));
        }
        let len = usize::try_from(u32be(&input[at + 4..at + 8]))
            .map_err(|_| MaoError::Invalid("MIDI track length is too large"))?;
        at += 8;
        let end = at
            .checked_add(len)
            .ok_or(MaoError::Invalid("MIDI length overflow"))?;
        let data = input
            .get(at..end)
            .ok_or(MaoError::Invalid("truncated MIDI track"))?;
        at = end;
        let mut p = 0;
        let mut running = 0;
        let mut name = String::new();
        while p < data.len() {
            let _ = vlq(data, &mut p)?;
            let mut status = *data
                .get(p)
                .ok_or(MaoError::Invalid("truncated MIDI event"))?;
            if status & 0x80 != 0 {
                p += 1;
                running = status;
            } else {
                status = running;
            }
            if status == 0xff {
                let kind = *data
                    .get(p)
                    .ok_or(MaoError::Invalid("truncated MIDI meta"))?;
                p += 1;
                let size = usize::try_from(vlq(data, &mut p)?)
                    .map_err(|_| MaoError::Invalid("MIDI meta event is too large"))?;
                let body = data
                    .get(p..p + size)
                    .ok_or(MaoError::Invalid("truncated MIDI meta body"))?;
                p += size;
                if kind == 3 {
                    name = String::from_utf8_lossy(body).into_owned();
                }
                if kind == 0x51 && body.len() == 3 {
                    let micros =
                        u32::from(body[0]) << 16 | u32::from(body[1]) << 8 | u32::from(body[2]);
                    if micros != 0 {
                        tempo = 60_000_000 / micros;
                    }
                }
                if kind == 0x2f {
                    break;
                }
            } else if status == 0xf0 || status == 0xf7 {
                let size = usize::try_from(vlq(data, &mut p)?)
                    .map_err(|_| MaoError::Invalid("MIDI sysex event is too large"))?;
                p += size;
            } else {
                p += if status & 0xe0 == 0xc0 { 1 } else { 2 };
                if p > data.len() {
                    return Err(MaoError::Invalid("truncated MIDI event"));
                }
            }
        }
        tracks.push(MaoTrack {
            name: if name.is_empty() {
                format!("Track {}", index + 1)
            } else {
                name
            },
            kind: "midi".into(),
            ..Default::default()
        });
    }
    Ok(MaoProject {
        format: ProjectFormat::Midi,
        name: String::new(),
        tempo_bpm: tempo,
        tracks,
        metadata: BTreeMap::new(),
    })
}
