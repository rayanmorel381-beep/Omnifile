use crate::core::omni::errors::{ExchangeError, ExchangeResult};

use super::entropy::{marker, take_byte};
use super::frame::{parse_frame, parse_scan};
use super::tables::{huffman, quantization};
use super::types::Header;

pub(super) fn header(mut data: &[u8]) -> ExchangeResult<Header<'_>> {
    if data.len() > 32 * 1024 * 1024 {
        return Err(ExchangeError::Unsupported(
            "JPEG input exceeds the decode budget",
        ));
    }
    if !data.starts_with(&[0xff, 0xd8]) {
        return Err(ExchangeError::Invalid("invalid JPEG signature"));
    }
    data = &data[2..];
    let (mut frame, mut quant, mut dc, mut ac) = (None, [None; 4], [None, None], [None, None]);
    let (mut restart, mut adobe) = (0, None);
    loop {
        let kind = marker(&mut data)?;
        match kind {
            0 | 1 | 0xd0..=0xd9 => {
                return Err(ExchangeError::Invalid("unexpected JPEG header marker"));
            }
            0xc1..=0xc3 | 0xc5..=0xcf => {
                return Err(ExchangeError::Unsupported(
                    "only baseline sequential JPEG is supported",
                ));
            }
            _ => {}
        }
        let length = usize::from(word(&mut data)?);
        if length < 2 {
            return Err(ExchangeError::Invalid("invalid JPEG segment length"));
        }
        let (segment, rest) = data
            .split_at_checked(length - 2)
            .ok_or(ExchangeError::UnexpectedEof)?;
        data = rest;
        match kind {
            0xc0 if frame.is_none() => frame = Some(parse_frame(segment)?),
            0xc0 => return Err(ExchangeError::Invalid("duplicate JPEG frame")),
            0xdb => quantization(segment, &mut quant)?,
            0xc4 => huffman(segment, &mut dc, &mut ac)?,
            0xdd if segment.len() == 2 => {
                restart = usize::from(u16::from_be_bytes([segment[0], segment[1]]))
            }
            0xdd => return Err(ExchangeError::Invalid("invalid JPEG restart interval")),
            0xee if segment.starts_with(b"Adobe") && segment.len() >= 12 => {
                adobe = Some(segment[11])
            }
            0xda => {
                let frame = frame.ok_or(ExchangeError::Invalid("missing JPEG frame"))?;
                let scan = parse_scan(segment, &frame, &dc, &ac)?;
                if frame
                    .components
                    .iter()
                    .any(|component| quant[component.quant].is_none())
                {
                    return Err(ExchangeError::Invalid("missing JPEG quantization table"));
                }
                let rgb_ids = frame
                    .components
                    .iter()
                    .map(|component| component.id)
                    .eq(*b"RGB");
                let rgb = match (frame.components.len(), adobe) {
                    (1, _) | (3, Some(1)) => false,
                    (3, Some(0)) => true,
                    (3, None) => rgb_ids,
                    _ => {
                        return Err(ExchangeError::Unsupported(
                            "unsupported JPEG color transform",
                        ));
                    }
                };
                return Ok(Header {
                    frame,
                    scan,
                    quant,
                    dc,
                    ac,
                    restart,
                    rgb,
                    data,
                });
            }
            _ => {}
        }
    }
}

pub(super) fn word(data: &mut &[u8]) -> ExchangeResult<u16> {
    Ok(u16::from_be_bytes([take_byte(data)?, take_byte(data)?]))
}
