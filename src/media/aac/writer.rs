use super::{parser, value::*};
use crate::{
    api::{ConvertError, OmniValue as V},
    media::packet_data::{array, bytes, get, text},
};

pub(crate) fn write_omni(value: &V) -> Result<Vec<u8>, ConvertError> {
    if text(get(value, "representation")?)? != REPRESENTATION {
        return Err(bad("expected an ADTS frame document"));
    }
    let frames = array(get(value, "frames")?)?;
    if frames.is_empty() || frames.len() > MAX_FRAMES {
        return Err(bad("invalid frame count"));
    }
    let mut out = Vec::new();
    for frame in frames {
        let h = bytes(get(frame, "header_hex")?, 7)?;
        let (mut h, _, _, _) = parser::header(&h)?;
        let payload = bytes(get(frame, "payload_hex")?, MAX_FRAME - 7)?;
        let size = payload.len() + 7;
        if payload.is_empty() || out.len() + size > MAX_STREAM {
            return Err(bad("empty payload or oversized output"));
        }
        h[3] = (h[3] & !3) | (size >> 11) as u8;
        h[4] = (size >> 3) as u8;
        h[5] = (h[5] & 31) | ((size & 7) << 5) as u8;
        out.extend_from_slice(&h);
        out.extend_from_slice(&payload);
    }
    Ok(out)
}
