use super::value::MaoProject;
use crate::core::omni::errors::MaoError;
fn vlq(mut n: u32) -> Vec<u8> {
    let mut out = vec![u8::try_from(n & 0x7f).expect("VLQ byte fits")];
    n >>= 7;
    while n != 0 {
        out.push(u8::try_from(n & 0x7f).expect("VLQ byte fits") | 0x80);
        n >>= 7;
    }
    out.reverse();
    out
}
pub fn write(value: &MaoProject) -> Result<Vec<u8>, MaoError> {
    let count = value.tracks.len().max(1);
    let mut out = b"MThd".to_vec();
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(
        &u16::try_from(count)
            .map_err(|_| MaoError::Invalid("too many MIDI tracks"))?
            .to_be_bytes(),
    );
    out.extend_from_slice(&480u16.to_be_bytes());
    for track in value.tracks.iter().take(65_535) {
        let mut body = vec![0, 0xff, 3];
        body.extend_from_slice(&vlq(u32::try_from(track.name.len())
            .map_err(|_| MaoError::Invalid("MIDI track name is too large"))?));
        body.extend_from_slice(track.name.as_bytes());
        body.extend_from_slice(&[0, 0xff, 0x2f, 0]);
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(
            &u32::try_from(body.len())
                .map_err(|_| MaoError::Invalid("MIDI track is too large"))?
                .to_be_bytes(),
        );
        out.extend_from_slice(&body);
    }
    if value.tracks.is_empty() {
        out.extend_from_slice(b"MTrk\0\0\0\x04\0\xff\x2f\0");
    }
    Ok(out)
}
