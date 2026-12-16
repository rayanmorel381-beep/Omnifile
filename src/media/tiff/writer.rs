use crate::{api::ExchangeResult, core::omni::raster::Raster};

pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>> {
    image.validate()?;
    const ENTRIES: u16 = 15;
    const BITS: u32 = 8 + 2 + ENTRIES as u32 * 12 + 4;
    const RES_X: u32 = BITS + 8;
    const RES_Y: u32 = RES_X + 8;
    const PIXELS: u32 = RES_Y + 8;
    let mut out = Vec::with_capacity(PIXELS as usize + image.rgba.len());
    out.extend_from_slice(b"II*\x00\x08\x00\x00\x00");
    out.extend_from_slice(&ENTRIES.to_le_bytes());
    for (tag, kind, count, value) in [
        (256, 4, 1, image.width),
        (257, 4, 1, image.height),
        (258, 3, 4, BITS),
        (259, 3, 1, 1),
        (262, 3, 1, 2),
        (273, 4, 1, PIXELS),
        (274, 3, 1, 1),
        (277, 3, 1, 4),
        (278, 4, 1, image.height),
        (279, 4, 1, image.rgba.len() as u32),
        (282, 5, 1, RES_X),
        (283, 5, 1, RES_Y),
        (284, 3, 1, 1),
        (296, 3, 1, 1),
        (338, 3, 1, 2),
    ] {
        out.extend_from_slice(&(tag as u16).to_le_bytes());
        out.extend_from_slice(&(kind as u16).to_le_bytes());
        out.extend_from_slice(&(count as u32).to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&[8, 0, 8, 0, 8, 0, 8, 0]);
    for n in [1u32; 4] {
        out.extend_from_slice(&n.to_le_bytes());
    }
    out.extend_from_slice(&image.rgba);
    Ok(out)
}
