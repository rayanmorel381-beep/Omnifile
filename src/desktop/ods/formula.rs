use super::{
    value::{MAX_CELL_TEXT, bad, field_pair, text},
    xml::{Element, OF, OOOC},
};
use crate::api::{ConvertError, OmniValue};

pub(super) fn read_formula(
    node: &Element,
    raw: &str,
    cached: OmniValue,
) -> Result<OmniValue, ConvertError> {
    let (prefix, value) = raw
        .split_once(":=")
        .ok_or_else(|| bad("invalid OpenFormula"))?;
    if raw.len() > MAX_CELL_TEXT || value.trim().is_empty() {
        return Err(bad("invalid formula size"));
    }
    let canonical = match node.namespace(prefix) {
        Some(OF) => format!("of:={value}"),
        Some(OOOC) => format!("oooc:={value}"),
        _ => return Err(bad("unsupported formula namespace")),
    };
    let common = from_odf(value).unwrap_or_else(|| value.to_owned());
    let mut fields = vec![field_pair("formula", text(&common))];
    if to_odf(&common).as_deref() != Some(&canonical) {
        fields.push(field_pair("odf_formula", text(canonical)));
    }
    if !cached.is_null() {
        fields.push(field_pair("value", cached));
    }
    Ok(OmniValue::Map(fields))
}

pub(super) fn write_formula(text: &str, native: Option<&str>) -> Result<String, ConvertError> {
    if text.len() > MAX_CELL_TEXT || text.trim().is_empty() {
        return Err(bad("invalid formula size"));
    }
    if let Some(raw) = native {
        if raw.len() > MAX_CELL_TEXT
            || !raw
                .strip_prefix("of:=")
                .or_else(|| raw.strip_prefix("oooc:="))
                .is_some_and(|s| !s.trim().is_empty())
        {
            return Err(bad("invalid native OpenFormula"));
        }
        Ok(raw.to_owned())
    } else {
        to_odf(text).ok_or_else(|| bad("formula syntax requires a native odf_formula"))
    }
}

fn from_odf(input: &str) -> Option<String> {
    let mut out = String::new();
    let mut quoted = false;
    let mut rest = input;
    while let Some(ch) = rest.chars().next() {
        rest = &rest[ch.len_utf8()..];
        match ch {
            '"' => {
                quoted = !quoted;
                out.push(ch);
            }
            '[' if !quoted => {
                let (reference, tail) = rest.split_once(']')?;
                rest = tail;
                let mut refs = reference.split(':');
                let first = refs.next()?.strip_prefix('.')?;
                if !valid_ref(first) {
                    return None;
                }
                out.push_str(first);
                if let Some(next) = refs.next() {
                    let next = next.strip_prefix('.')?;
                    if !valid_ref(next) || refs.next().is_some() {
                        return None;
                    }
                    out.push(':');
                    out.push_str(next);
                }
            }
            ';' if !quoted => out.push(','),
            '{' | '}' | ']' if !quoted => return None,
            _ => out.push(ch),
        }
    }
    (!quoted).then_some(out)
}

fn to_odf(input: &str) -> Option<String> {
    let mut out = String::from("of:=");
    let mut quoted = false;
    let input = input.trim();
    let mut rest = input.strip_prefix('=').unwrap_or(input);
    while let Some(ch) = rest.chars().next() {
        if !quoted
            && (ch.is_ascii_digit()
                || (ch == '.' && rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit)))
        {
            let end = numeric_prefix(rest);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if !quoted && (ch.is_ascii_alphabetic() || ch == '$') {
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '$' | '_' | '.'))
                .unwrap_or(rest.len());
            let token = &rest[..end];
            rest = &rest[end..];
            if valid_ref(token) && !rest.trim_start().starts_with('(') {
                out.push_str("[.");
                out.push_str(token);
                if let Some(tail) = rest.strip_prefix(':') {
                    let end = tail
                        .find(|c: char| !c.is_ascii_alphanumeric() && c != '$')
                        .unwrap_or(tail.len());
                    let next = &tail[..end];
                    if !valid_ref(next) || tail[end..].starts_with(['_', '.']) {
                        return None;
                    }
                    out.push_str(":.");
                    out.push_str(next);
                    rest = &tail[end..];
                }
                out.push(']');
            } else {
                out.push_str(token);
            }
            continue;
        }
        rest = &rest[ch.len_utf8()..];
        match ch {
            '"' => {
                quoted = !quoted;
                out.push(ch);
            }
            ',' if !quoted => out.push(';'),
            '[' | ']' | '{' | '}' | '!' | '\'' | ':' | ';' if !quoted => return None,
            _ => out.push(ch),
        }
    }
    (!quoted && out.len() > 4).then_some(out)
}

fn valid_ref(token: &str) -> bool {
    let token = token.strip_prefix('$').unwrap_or(token);
    let at = token
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(token.len());
    let (column, row) = token.split_at(at);
    if column.is_empty() || column.len() > 3 {
        return false;
    }
    let col = column.bytes().fold(0u32, |n, b| {
        n * 26 + u32::from(b.to_ascii_uppercase() - b'A' + 1)
    });
    let row = row.strip_prefix('$').unwrap_or(row);
    col <= 16_384
        && row.bytes().all(|b| b.is_ascii_digit())
        && row
            .parse::<u32>()
            .is_ok_and(|n| (1..=1_048_576).contains(&n))
}

fn numeric_prefix(input: &str) -> usize {
    let bytes = input.as_bytes();
    let mut i = 0;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let start = i;
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let digits = i;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == digits {
            return start;
        }
    }
    i
}
