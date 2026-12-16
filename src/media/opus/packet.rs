use crate::api::ConvertError;

pub(super) fn bad(message: &str) -> ConvertError {
    ConvertError::parse(format!("opus: {message}"))
}

pub(super) fn audio(packet: &[u8]) -> Result<(), ConvertError> {
    let (&toc, mut data) = packet
        .split_first()
        .ok_or_else(|| bad("empty audio packet"))?;
    let duration = match toc >> 3 {
        config @ 0..=11 => [10_000, 20_000, 40_000, 60_000][usize::from(config % 4)],
        config @ 12..=15 => [10_000, 20_000][usize::from(config % 2)],
        config => [2500, 5000, 10_000, 20_000][usize::from(config % 4)],
    };
    let (frames, vbr) = match toc & 3 {
        0 => (1, false),
        1 => (2, false),
        2 => (2, true),
        _ => {
            let (&code, tail) = data
                .split_first()
                .ok_or_else(|| bad("missing frame count"))?;
            data = tail;
            let frames = usize::from(code & 63);
            if code & 64 != 0 {
                let mut padding = 0usize;
                loop {
                    let (&byte, rest) = data
                        .split_first()
                        .ok_or_else(|| bad("truncated packet padding"))?;
                    data = rest;
                    padding += if byte == 255 { 254 } else { usize::from(byte) };
                    if byte != 255 {
                        break;
                    }
                }
                data = data
                    .get(
                        ..data
                            .len()
                            .checked_sub(padding)
                            .ok_or_else(|| bad("invalid packet padding"))?,
                    )
                    .ok_or_else(|| bad("invalid packet size"))?;
            }
            (frames, code & 128 != 0)
        }
    };
    if frames == 0 || frames * duration > 120_000 {
        return Err(bad("invalid audio packet duration"));
    }
    if vbr {
        let mut bytes = 0;
        for _ in 1..frames {
            let (&size, tail) = data
                .split_first()
                .ok_or_else(|| bad("truncated VBR size"))?;
            data = tail;
            bytes += if size < 252 {
                usize::from(size)
            } else {
                let (&extra, tail) = data
                    .split_first()
                    .ok_or_else(|| bad("truncated VBR size"))?;
                data = tail;
                usize::from(size) + usize::from(extra) * 4
            };
        }
        if bytes > data.len() || data.len() - bytes > 1275 {
            return Err(bad("invalid VBR payload"));
        }
    } else if data.len() % frames != 0 || data.len() / frames > 1275 {
        return Err(bad("invalid CBR payload"));
    }
    Ok(())
}
