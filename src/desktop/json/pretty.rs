use super::{JsonError, validate_json};

/// Indents valid JSON without changing key order, number spelling or string escapes.
pub fn pretty_json(input: &[u8]) -> Result<Vec<u8>, JsonError> {
    validate_json(input)?;
    let mut out = Vec::with_capacity(input.len());
    let mut depth = 0;
    let mut previous = 0;
    let mut in_string = false;
    let mut escaped = false;
    for &byte in input {
        if in_string {
            out.push(byte);
            // Whitespace and punctuation inside strings are data.
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
                previous = byte;
            }
            continue;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        // Break before a nonempty container's first element, not in [] or {}.
        if matches!(previous, b'[' | b'{') && !matches!(byte, b']' | b'}') {
            newline(&mut out, depth);
        }
        match byte {
            b'"' => {
                out.push(byte);
                in_string = true;
            }
            b'[' | b'{' => {
                out.push(byte);
                depth += 1;
            }
            b']' | b'}' => {
                depth -= 1;
                if !matches!(previous, b'[' | b'{') {
                    newline(&mut out, depth);
                }
                out.push(byte);
            }
            b',' => {
                out.push(byte);
                newline(&mut out, depth);
            }
            b':' => out.extend_from_slice(b": "),
            _ => out.push(byte),
        }
        previous = byte;
    }
    Ok(out)
}

fn newline(out: &mut Vec<u8>, depth: usize) {
    out.push(b'\n');
    out.resize(out.len() + 2 * depth, b' ');
}
