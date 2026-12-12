//! SpreadsheetML uses UTF-16 _xHHHH_ escapes in string-valued fields.
use super::value::{bad, children, tag, text};
use crate::core::omni::{errors::ConvertError, value::OmniValue};
use std::fmt::Write as _;

fn escaped_at(bytes: &[u8], start: usize) -> Option<u16> {
    let token = bytes.get(start..start.checked_add(7)?)?;
    if &token[..2] != b"_x" || token[6] != b'_' {
        return None;
    }
    u16::from_str_radix(std::str::from_utf8(&token[2..6]).ok()?, 16).ok()
}

pub(super) fn decode(value: &str) -> Result<String, ConvertError> {
    if !value.contains("_x") {
        return Ok(value.to_owned());
    }
    let bytes = value.as_bytes();
    let mut buffer = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(unit) = escaped_at(bytes, i) {
            buffer.push(unit);
            i += 7;
        } else if let Some(ch) = value[i..].chars().next() {
            buffer.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
            i += ch.len_utf8();
        }
    }
    String::from_utf16(&buffer).map_err(|_| bad("invalid UTF-16 string escape"))
}

pub(super) fn xml_escape(output: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\r' => output.push_str("&#13;"),
            '\n' => output.push_str("&#10;"),
            '\t' => output.push_str("&#9;"),
            _ => output.push(ch),
        }
    }
}

pub(super) fn valid_xml(text: &str) -> bool {
    text.chars().all(|ch| {
        matches!(ch, '\t' | '\r' | '\n') || ch >= ' ' && ch != '\u{fffe}' && ch != '\u{ffff}'
    })
}

pub(super) fn spreadsheet_text(output: &mut String, text: &str) {
    for (i, ch) in text.char_indices() {
        if ch == '_' && escaped_at(text.as_bytes(), i).is_some() {
            output.push_str("_x005F_");
        } else if (ch < ' ' && !matches!(ch, '\t' | '\r' | '\n'))
            || matches!(ch, '\u{fffe}' | '\u{ffff}')
        {
            write!(output, "_x{:04X}_", ch as u32).unwrap();
        } else {
            xml_escape(output, ch.encode_utf8(&mut [0; 4]));
        }
    }
}

pub(super) fn rich_text(node: &OmniValue) -> Result<String, ConvertError> {
    let mut out = String::new();
    for child in children(node) {
        match tag(child) {
            "t" => out.push_str(&decode(&text(child))?),
            "r" => {
                for run in children(child).filter(|n| tag(n) == "t") {
                    out.push_str(&decode(&text(run))?);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn st_xstring_unicode_and_literal_escape() {
        let s = " hi \u{1}\r😀 _x0001_ <&";
        let mut serialized = String::new();
        spreadsheet_text(&mut serialized, s);
        assert!(serialized.contains("_x0001_&#13;😀 _x005F_x0001_ &lt;&amp;"));
        assert_eq!(decode("_xD83D__xDE00__x005F_x0001_").unwrap(), "😀_x0001_");
    }
}
