pub(in crate::desktop::pdf) fn dimensions(bytes: &[u8]) -> Option<(u16, u16)> {
    if !bytes.starts_with(&[0xFF, 0xD8]) || !bytes.ends_with(&[0xFF, 0xD9]) {
        return None;
    }
    let mut i = 2;
    while i < bytes.len() {
        if *bytes.get(i)? != 0xff {
            return None;
        }
        while bytes.get(i) == Some(&0xff) {
            i += 1;
        }
        let marker = *bytes.get(i)?;
        i += 1;
        if matches!(marker, 0xd9 | 0xda) {
            return None;
        }
        let len = u16_at(bytes, i)? as usize;
        if len < 2 {
            return None;
        }
        let segment = bytes.get(i..i.checked_add(len)?)?;
        if matches!(marker, 0xc0..=0xc2) {
            if segment.get(2) != Some(&8) || segment.get(7) != Some(&3) {
                return None;
            }
            let h = u16_at(segment, 3)?;
            let w = u16_at(segment, 5)?;
            return (w > 0 && h > 0 && u32::from(w) * u32::from(h) <= 16_000_000).then_some((w, h));
        }
        i += len;
    }
    None
}

fn u16_at(bytes: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(i..i + 2)?.try_into().ok()?))
}

/// A locally provided JPEG and the external image identifier it resolves.
pub struct PdfImageAsset<'a> {
    pub source: &'a str,
    pub jpeg: &'a [u8],
}

/// Fits a positive-sized image into the available area without stretching it.
pub(super) fn fit_image(w: f32, h: f32, max_w: f32, max_h: f32, max_scale: f32) -> (f32, f32) {
    let scale = max_scale.min(max_w / w).min(max_h / h);
    (w * scale, h * scale)
}
