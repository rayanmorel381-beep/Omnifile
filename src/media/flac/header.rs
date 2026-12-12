use super::{FlacStreamInfo, bits::crc8, parser::bad};
use crate::api::ConvertError;

pub(super) struct Header {
    pub bytes: usize,
    pub variable: bool,
    pub number: u64,
    pub block: usize,
    pub assignment: u8,
}

pub(super) fn header(input: &[u8], info: FlacStreamInfo) -> Result<Header, ConvertError> {
    let flags = input
        .get(..4)
        .ok_or_else(|| bad("truncated frame header"))?;
    if flags[0] != 0xff || flags[1] & 0xfe != 0xf8 || flags[3] & 1 != 0 {
        return Err(bad("invalid sync or reserved frame bit"));
    }
    let variable = flags[1] & 1 != 0;
    let assignment = flags[3] >> 4;
    let channels = match assignment {
        0..=7 => assignment + 1,
        8..=10 => 2,
        _ => return Err(bad("invalid channel assignment")),
    };
    let bits = match (flags[3] >> 1) & 7 {
        0 => info.bits_per_sample,
        1 => 8,
        2 => 12,
        4 => 16,
        5 => 20,
        6 => 24,
        7 => 32,
        _ => return Err(bad("reserved bit depth")),
    };
    let mut rest = &input[4..];
    let number = read_number(&mut rest)?;
    if !variable && number > 0x7fff_ffff {
        return Err(bad("invalid fixed frame number"));
    }
    let block = match flags[2] >> 4 {
        0 => return Err(bad("reserved block size")),
        1 => 192,
        n @ 2..=5 => 576 << (n - 2),
        6 => u32::from(take(&mut rest)?) + 1,
        7 => word(&mut rest)? + 1,
        n => 256 << (n - 8),
    };
    let rate = match flags[2] & 15 {
        0 => info.sample_rate,
        1 => 88200,
        2 => 176400,
        3 => 192000,
        4 => 8000,
        5 => 16000,
        6 => 22050,
        7 => 24000,
        8 => 32000,
        9 => 44100,
        10 => 48000,
        11 => 96000,
        12 => 1000 * u32::from(take(&mut rest)?),
        13 => word(&mut rest)?,
        14 => 10 * word(&mut rest)?,
        _ => return Err(bad("reserved sample rate")),
    };
    if block > u32::from(info.max_block_size)
        || channels != info.channels
        || bits != info.bits_per_sample
        || rate != info.sample_rate
    {
        return Err(bad("frame properties differ from STREAMINFO"));
    }
    let crc_end = input.len() - rest.len();
    if take(&mut rest)? != crc8(&input[..crc_end]) {
        return Err(bad("frame header CRC-8 mismatch"));
    }
    Ok(Header {
        bytes: crc_end + 1,
        variable,
        number,
        block: block as usize,
        assignment,
    })
}

fn take(rest: &mut &[u8]) -> Result<u8, ConvertError> {
    let (&byte, tail) = rest
        .split_first()
        .ok_or_else(|| bad("truncated frame header"))?;
    *rest = tail;
    Ok(byte)
}

fn word(rest: &mut &[u8]) -> Result<u32, ConvertError> {
    Ok(u32::from(u16::from_be_bytes([take(rest)?, take(rest)?])))
}

fn read_number(rest: &mut &[u8]) -> Result<u64, ConvertError> {
    let first = take(rest)?;
    let len = first.leading_ones();
    if len == 0 {
        return Ok(u64::from(first));
    }
    if !(2..=7).contains(&len) {
        return Err(bad("invalid coded frame number"));
    }
    let mut number = u64::from(first & (0x7f >> len));
    for _ in 1..len {
        let b = take(rest)?;
        if b & 0xc0 != 0x80 {
            return Err(bad("invalid frame number continuation"));
        }
        number = (number << 6) | u64::from(b & 0x3f);
    }
    let min = if len == 2 { 7 } else { 5 * len - 4 };
    if number < 1u64 << min {
        return Err(bad("overlong frame number"));
    }
    Ok(number)
}
