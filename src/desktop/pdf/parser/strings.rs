pub(in crate::desktop::pdf) fn literal(input: &[u8], start: usize) -> Option<(Vec<u8>, usize)> {
    if input.get(start).copied() != Some(b'(') {
        return None;
    }
    let mut idx = start + 1;
    let mut depth = 1u32;
    let mut buf = Vec::new();
    while idx < input.len() {
        match input[idx] {
            b'(' => {
                depth += 1;
                buf.push(b'(');
            }
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((buf, idx + 1));
                }
                buf.push(b')');
            }
            b'\\' => {
                idx += 1;
                if idx < input.len() {
                    match input[idx] {
                        b'n' => buf.push(b'\n'),
                        b'r' => buf.push(b'\r'),
                        b't' => buf.push(b'\t'),
                        b'b' => buf.push(0x08),
                        b'f' => buf.push(0x0C),
                        b'(' => buf.push(b'('),
                        b')' => buf.push(b')'),
                        b'\\' => buf.push(b'\\'),
                        b'0'..=b'7' => {
                            let mut value = input[idx] - b'0';
                            for _ in 0..2 {
                                if let Some(next) = input.get(idx + 1).copied() {
                                    if (b'0'..=b'7').contains(&next) {
                                        idx += 1;
                                        value = value.wrapping_mul(8).wrapping_add(next - b'0');
                                    } else {
                                        break;
                                    }
                                }
                            }
                            buf.push(value);
                        }
                        b'\r' if input.get(idx + 1) == Some(&b'\n') => idx += 1,
                        b'\n' | b'\r' => {}
                        other => buf.push(other),
                    }
                }
            }
            other => buf.push(other),
        }
        idx += 1;
    }
    None
}

pub(in crate::desktop::pdf) fn hex(input: &[u8], start: usize) -> Option<(Vec<u8>, usize)> {
    if input.get(start).copied() != Some(b'<') || input.get(start + 1).copied() == Some(b'<') {
        return None;
    }

    let mut idx = start + 1;
    let mut hex = String::new();
    while idx < input.len() {
        match input[idx] {
            b'>' => {
                if !hex.len().is_multiple_of(2) {
                    hex.push('0');
                }
                let mut bytes = Vec::with_capacity(hex.len() / 2);
                let mut pos = 0usize;
                while pos + 1 < hex.len() {
                    let byte = u8::from_str_radix(&hex[pos..pos + 2], 16).ok()?;
                    bytes.push(byte);
                    pos += 2;
                }
                return Some((bytes, idx + 1));
            }
            byte if byte.is_ascii_hexdigit() => hex.push(byte as char),
            byte if byte.is_ascii_whitespace() => {}
            _ => return None,
        }
        idx += 1;
    }
    None
}
