use crate::core::omni::errors::{ExchangeError, ExchangeResult};

use super::entropy::{Huffman, take_byte};
use super::parser::word;
use super::types::{Component, Frame, ScanComponent, raster_len};

pub(super) fn parse_frame(mut data: &[u8]) -> ExchangeResult<Frame> {
    if take_byte(&mut data)? != 8 {
        return Err(ExchangeError::Unsupported(
            "JPEG precision other than 8 bits",
        ));
    }
    let height = usize::from(word(&mut data)?);
    let width = usize::from(word(&mut data)?);
    raster_len(width, height)?;
    let count = usize::from(take_byte(&mut data)?);
    if !matches!(count, 1 | 3) {
        return Err(ExchangeError::Unsupported(
            "JPEG color channel count other than one or three",
        ));
    }
    if data.len() != count * 3 {
        return Err(ExchangeError::Invalid("JPEG frame component count"));
    }
    let mut components: Vec<Component> = Vec::with_capacity(count);
    let mut blocks = 0;
    for _ in 0..count {
        let id = take_byte(&mut data)?;
        let sampling = take_byte(&mut data)?;
        let (horizontal, vertical) = (usize::from(sampling >> 4), usize::from(sampling & 15));
        let quant = usize::from(take_byte(&mut data)?);
        if components.iter().any(|c| c.id == id)
            || quant >= 4
            || !(1..=4).contains(&horizontal)
            || !(1..=4).contains(&vertical)
        {
            return Err(ExchangeError::Invalid("invalid JPEG frame component"));
        }
        blocks += horizontal * vertical;
        components.push(Component {
            id,
            horizontal,
            vertical,
            quant,
        });
    }
    if count == 1 {
        components[0].horizontal = 1;
        components[0].vertical = 1;
    } else if blocks > 10 {
        return Err(ExchangeError::Unsupported(
            "JPEG sampling exceeds ten blocks per MCU",
        ));
    }
    Ok(Frame {
        width,
        height,
        components,
    })
}

pub(super) fn parse_scan(
    mut data: &[u8],
    frame: &Frame,
    dc: &[Option<Huffman>; 2],
    ac: &[Option<Huffman>; 2],
) -> ExchangeResult<Vec<ScanComponent>> {
    let count = usize::from(take_byte(&mut data)?);
    if count != frame.components.len() {
        return Err(ExchangeError::Unsupported(
            "multi-scan JPEG is not supported",
        ));
    }
    if data.len() != count * 2 + 3 {
        return Err(ExchangeError::Invalid("invalid JPEG scan header"));
    }
    let mut scan: Vec<ScanComponent> = Vec::with_capacity(count);
    for _ in 0..count {
        let id = take_byte(&mut data)?;
        let index =
            frame
                .components
                .iter()
                .position(|c| c.id == id)
                .ok_or(ExchangeError::Invalid(
                    "JPEG scan refers to an unknown component",
                ))?;
        let selector = take_byte(&mut data)?;
        let (d, a) = (usize::from(selector >> 4), usize::from(selector & 15));
        if scan.iter().any(|c| c.index == index)
            || dc.get(d).is_none_or(Option::is_none)
            || ac.get(a).is_none_or(Option::is_none)
        {
            return Err(ExchangeError::Invalid(
                "invalid JPEG scan component or Huffman reference",
            ));
        }
        scan.push(ScanComponent {
            index,
            dc: d,
            ac: a,
        });
    }
    if data != [0, 63, 0] {
        return Err(ExchangeError::Unsupported(
            "only a full baseline sequential JPEG scan is supported",
        ));
    }
    Ok(scan)
}
