use super::{parser, value::*};
use crate::core::omni::checksum::ogg_crc32;
use crate::{
    api::{ConvertError, OmniValue as V},
    media::packet_data::{array, bytes, get, integer, text},
};

pub(crate) fn write_omni(value: &V) -> Result<Vec<u8>, ConvertError> {
    if text(get(value, "representation")?)? != REPRESENTATION {
        return Err(bad("expected an Ogg page document"));
    }
    let pages = array(get(value, "pages")?)?;
    if pages.is_empty() || pages.len() > MAX_PAGES {
        return Err(bad("invalid page count"));
    }
    let mut out = Vec::new();
    for page in pages {
        let field = |key| integer(get(page, key)?);
        let flags = u8::try_from(field("flags")?).map_err(|_| bad("invalid page flags"))?;
        let serial = u32::try_from(field("serial")?).map_err(|_| bad("invalid serial"))?;
        let sequence = u32::try_from(field("sequence")?).map_err(|_| bad("invalid sequence"))?;
        let laces = bytes(get(page, "laces_hex")?, 255)?;
        let size: usize = laces.iter().map(|&n| usize::from(n)).sum();
        if out.len() + 27 + laces.len() + size > MAX_INPUT {
            return Err(bad("oversized Ogg output"));
        }
        let start = out.len();
        out.extend_from_slice(b"OggS");
        out.extend_from_slice(&[0, flags]);
        out.extend_from_slice(&field("granule")?.to_le_bytes());
        out.extend_from_slice(&serial.to_le_bytes());
        out.extend_from_slice(&sequence.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.push(laces.len() as u8);
        out.extend_from_slice(&laces);
        let body = out.len();
        for part in array(get(page, "payload_hex")?)? {
            let part = bytes(part, 2048)?;
            if out.len() - body + part.len() > size {
                return Err(bad("payload is larger than its segment table"));
            }
            out.extend_from_slice(&part);
        }
        if out.len() - body != size {
            return Err(bad("payload is shorter than its segment table"));
        }
        let check = ogg_crc32(&out[start..]);
        out[start + 22..start + 26].copy_from_slice(&check.to_le_bytes());
    }
    parser::validate(&out)?;
    Ok(out)
}
