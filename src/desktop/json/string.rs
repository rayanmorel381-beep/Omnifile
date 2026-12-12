//! JSON string parsing, escape handling, and UTF-8 validation helpers.

use super::error::{JsonError, JsonErrorKind};
use super::lexer::Cursor;
use core::char;
use core::str;

/// Borrowed result of parsing a JSON string literal.
///
/// `raw` keeps the decoded slice exactly as it appeared between the quotes,
/// while `start` records the absolute byte offset for diagnostics.
pub(crate) struct ParsedString<'a> {
    pub raw: &'a str,
    pub start: usize,
}

/// Parses a quoted JSON string and validates its escape sequences.
pub(crate) fn parse_string<'a>(cursor: &mut Cursor<'a>) -> Result<ParsedString<'a>, JsonError> {
    cursor.consume(b'"')?;

    let start = cursor.position();
    let mut seg_start = start;

    loop {
        let b = cursor
            .peek()
            .ok_or(JsonError::new(JsonErrorKind::Eof, cursor.position()))?;

        if b == b'"' {
            validate_utf8_segment(cursor, seg_start, cursor.position())?;
            let end = cursor.position();
            cursor.advance(1);
            let raw = str::from_utf8(&cursor.bytes()[start..end])
                .map_err(|_| JsonError::new(JsonErrorKind::InvalidUtf8, start))?;
            return Ok(ParsedString { raw, start });
        }

        if b == b'\\' {
            validate_utf8_segment(cursor, seg_start, cursor.position())?;
            cursor.advance(1);
            parse_escape(cursor)?;
            seg_start = cursor.position();
            continue;
        }

        if b < 0x20 {
            return Err(JsonError::new(
                JsonErrorKind::ControlCharacterInString,
                cursor.position(),
            ));
        }

        cursor.advance(1);
    }
}

fn parse_escape(cursor: &mut Cursor<'_>) -> Result<(), JsonError> {
    let esc = cursor
        .peek()
        .ok_or(JsonError::new(JsonErrorKind::Eof, cursor.position()))?;
    cursor.advance(1);

    match esc {
        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
        b'u' => {
            let first = parse_u16_hex(cursor)?;
            if (0xD800..=0xDBFF).contains(&first) {
                cursor.consume(b'\\')?;
                cursor.consume(b'u')?;
                let second = parse_u16_hex(cursor)?;
                if !(0xDC00..=0xDFFF).contains(&second) {
                    return Err(JsonError::new(
                        JsonErrorKind::InvalidUnicodeSurrogate,
                        cursor.position(),
                    ));
                }
                let code =
                    0x10000u32 + (((first as u32) - 0xD800) << 10) + ((second as u32) - 0xDC00);
                char::from_u32(code).ok_or(JsonError::new(
                    JsonErrorKind::InvalidUnicodeEscape,
                    cursor.position(),
                ))?;
            } else if (0xDC00..=0xDFFF).contains(&first) {
                return Err(JsonError::new(
                    JsonErrorKind::InvalidUnicodeSurrogate,
                    cursor.position(),
                ));
            } else {
                char::from_u32(first as u32).ok_or(JsonError::new(
                    JsonErrorKind::InvalidUnicodeEscape,
                    cursor.position(),
                ))?;
            }
        }
        _ => {
            return Err(JsonError::new(
                JsonErrorKind::InvalidEscape,
                cursor.position() - 1,
            ));
        }
    }

    Ok(())
}

fn parse_u16_hex(cursor: &mut Cursor<'_>) -> Result<u16, JsonError> {
    if cursor.position() + 4 > cursor.len() {
        return Err(JsonError::new(JsonErrorKind::Eof, cursor.position()));
    }
    let mut v = 0u16;
    for _ in 0..4 {
        let b = cursor
            .peek()
            .ok_or(JsonError::new(JsonErrorKind::Eof, cursor.position()))?;
        cursor.advance(1);
        let d = match b {
            b'0'..=b'9' => (b - b'0') as u16,
            b'a'..=b'f' => (b - b'a' + 10) as u16,
            b'A'..=b'F' => (b - b'A' + 10) as u16,
            _ => {
                return Err(JsonError::new(
                    JsonErrorKind::InvalidUnicodeEscape,
                    cursor.position() - 1,
                ));
            }
        };
        v = (v << 4) | d;
    }
    Ok(v)
}

fn validate_utf8_segment(cursor: &Cursor<'_>, start: usize, end: usize) -> Result<(), JsonError> {
    if start == end {
        return Ok(());
    }
    str::from_utf8(&cursor.bytes()[start..end])
        .map_err(|_| JsonError::new(JsonErrorKind::InvalidUtf8, start))?;
    Ok(())
}

use crate::core::omni::errors::ConvertError;

pub(crate) fn decode_quoted_json(bytes: &[u8]) -> Result<(String, usize), ConvertError> {
    let mut cursor = bytes.iter().copied();
    if cursor.next() != Some(b'"') {
        return Err(ConvertError::parse("unexpected token"));
    }
    let mut out = String::new();
    loop {
        match cursor.next() {
            None => return Err(ConvertError::parse("unterminated string")),
            Some(b'"') => break,
            Some(b'\\') => match cursor.next() {
                Some(b'"') => out.push('"'),
                Some(b'\\') => out.push('\\'),
                Some(b'/') => out.push('/'),
                Some(b'b') => out.push('\x08'),
                Some(b'f') => out.push('\x0C'),
                Some(b'n') => out.push('\n'),
                Some(b'r') => out.push('\r'),
                Some(b't') => out.push('\t'),
                Some(b'u') => {
                    let high = parse_json_hex4(&mut cursor)?;
                    if (0xD800..=0xDBFF).contains(&high) {
                        if cursor.next() != Some(b'\\') || cursor.next() != Some(b'u') {
                            return Err(ConvertError::parse("unpaired surrogate"));
                        }
                        let low = parse_json_hex4(&mut cursor)?;
                        let cp = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
                        out.push(
                            char::from_u32(cp)
                                .ok_or_else(|| ConvertError::parse("invalid codepoint"))?,
                        );
                    } else if (0xDC00..=0xDFFF).contains(&high) {
                        return Err(ConvertError::parse("unexpected low surrogate"));
                    } else {
                        out.push(
                            char::from_u32(high)
                                .ok_or_else(|| ConvertError::parse("invalid codepoint"))?,
                        );
                    }
                }
                _ => return Err(ConvertError::parse("invalid escape")),
            },
            Some(byte) if byte < 0x80 => out.push(byte as char),
            Some(byte) => {
                let extra = if byte >= 0xF0 {
                    3
                } else if byte >= 0xE0 {
                    2
                } else {
                    1
                };
                let mut buf = vec![byte];
                for _ in 0..extra {
                    buf.push(
                        cursor
                            .next()
                            .ok_or_else(|| ConvertError::parse("truncated utf-8"))?,
                    );
                }
                out.push_str(
                    core::str::from_utf8(&buf).map_err(|_| ConvertError::parse("invalid utf-8"))?,
                );
            }
        }
    }
    Ok((out, bytes.len() - cursor.len()))
}

fn parse_json_hex4(cursor: &mut impl Iterator<Item = u8>) -> Result<u32, ConvertError> {
    let mut value = 0u32;
    for _ in 0..4 {
        let byte = cursor
            .next()
            .ok_or_else(|| ConvertError::parse("truncated \\u escape"))?;
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Err(ConvertError::parse("invalid hex digit")),
        };
        value = value * 16 + digit as u32;
    }
    Ok(value)
}
