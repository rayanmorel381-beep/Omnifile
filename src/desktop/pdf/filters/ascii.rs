pub(super) fn decode_ascii_hex_stream(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut hex = String::new();
    for &byte in bytes {
        match byte {
            b'>' => break,
            b if b.is_ascii_hexdigit() => hex.push(b as char),
            b if b.is_ascii_whitespace() => {}
            _ => return None,
        }
    }

    if !hex.len().is_multiple_of(2) {
        hex.push('0');
    }

    let mut out = Vec::with_capacity(hex.len() / 2);
    let mut pos = 0usize;
    while pos + 1 < hex.len() {
        out.push(u8::from_str_radix(&hex[pos..pos + 2], 16).ok()?);
        pos += 2;
    }
    Some(out)
}

pub(super) fn decode_ascii85_stream(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut chunk = Vec::with_capacity(5);
    let mut idx = 0usize;

    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    if bytes.get(idx..idx + 2) == Some(b"<~") {
        idx += 2;
    }

    while idx < bytes.len() {
        match bytes[idx] {
            b'~' => {
                if bytes.get(idx + 1).copied() == Some(b'>') {
                    break;
                }
                return None;
            }
            b'z' if chunk.is_empty() => out.extend_from_slice(&[0, 0, 0, 0]),
            byte if byte.is_ascii_whitespace() => {}
            byte @ b'!'..=b'u' => {
                chunk.push(byte);
                if chunk.len() == 5 {
                    let mut value = 0u32;
                    for digit in &chunk {
                        value = value
                            .saturating_mul(85)
                            .saturating_add(u32::from(*digit - b'!'));
                    }
                    out.extend_from_slice(&value.to_be_bytes());
                    chunk.clear();
                }
            }
            _ => return None,
        }
        idx += 1;
    }

    if !chunk.is_empty() {
        let original_len = chunk.len();
        while chunk.len() < 5 {
            chunk.push(b'u');
        }
        let mut value = 0u32;
        for digit in &chunk {
            value = value
                .saturating_mul(85)
                .saturating_add(u32::from(*digit - b'!'));
        }
        let block = value.to_be_bytes();
        out.extend_from_slice(&block[..original_len - 1]);
    }

    Some(out)
}
