use super::ebml::{Result, shape};

pub(super) fn hex(data: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    for &byte in data {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}

pub(super) fn unhex(text: &str, max: usize) -> Result<Vec<u8>> {
    fn digit(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    if !text.len().is_multiple_of(2) || text.len() / 2 > max {
        return Err(shape("longueur hexadécimale invalide"));
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|p| {
            let high = digit(p[0]).ok_or_else(|| shape("octet hexadécimal invalide"))?;
            let low = digit(p[1]).ok_or_else(|| shape("octet hexadécimal invalide"))?;
            Ok((high << 4) | low)
        })
        .collect()
}
