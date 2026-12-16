use super::lexer::Cursor;
use crate::core::omni::errors::{JsonError, JsonErrorKind};
use std::borrow::Cow;

pub(crate) struct ParsedString<'a> {
    pub(crate) raw: &'a str,
    pub(super) start: usize,
    decoded: Option<String>,
}

impl<'a> ParsedString<'a> {
    pub(crate) fn text(self) -> Cow<'a, str> {
        self.decoded.map_or(Cow::Borrowed(self.raw), Cow::Owned)
    }
}

pub(crate) fn parse_string<'a>(
    cursor: &mut Cursor<'a>,
    decode: bool,
) -> Result<ParsedString<'a>, JsonError> {
    cursor.consume(b'"')?;
    let start = cursor.position();
    let mut segment = start;
    let mut decoded = None::<String>;

    loop {
        let offset = cursor.position();
        match cursor.peek() {
            Some(b'"') => {
                let text = utf8(cursor, segment, offset)?;
                if let Some(output) = &mut decoded {
                    output.push_str(text);
                }
                let raw = utf8(cursor, start, offset)?;
                cursor.advance(1);
                return Ok(ParsedString {
                    raw,
                    start,
                    decoded,
                });
            }
            Some(b'\\') => {
                let text = utf8(cursor, segment, offset)?;
                cursor.advance(1);
                let escaped = parse_escape(cursor)?;
                if decode {
                    let output = decoded.get_or_insert_with(String::new);
                    output.push_str(text);
                    output.push(escaped);
                }
                segment = cursor.position();
            }
            Some(0..=0x1f) => {
                return Err(JsonError::new(
                    JsonErrorKind::ControlCharacterInString,
                    offset,
                ));
            }
            Some(_) => cursor.advance(1),
            None => return Err(JsonError::new(JsonErrorKind::Eof, offset)),
        }
    }
}

pub(crate) fn decode_quoted_json(input: &[u8]) -> Result<(String, usize), String> {
    let mut cursor = Cursor::new(input);
    let parsed = parse_string(&mut cursor, true).map_err(|error| format!("{error:?}"))?;
    Ok((parsed.text().into_owned(), cursor.position()))
}

fn parse_escape(cursor: &mut Cursor<'_>) -> Result<char, JsonError> {
    let offset = cursor.position();
    let byte = cursor
        .peek()
        .ok_or(JsonError::new(JsonErrorKind::Eof, offset))?;
    cursor.advance(1);
    Ok(match byte {
        b'"' | b'\\' | b'/' => char::from(byte),
        b'b' => '\u{8}',
        b'f' => '\u{c}',
        b'n' => '\n',
        b'r' => '\r',
        b't' => '\t',
        b'u' => unicode_escape(cursor)?,
        _ => return Err(JsonError::new(JsonErrorKind::InvalidEscape, offset)),
    })
}

fn unicode_escape(cursor: &mut Cursor<'_>) -> Result<char, JsonError> {
    let first = parse_u16_hex(cursor)?;
    let value = match first {
        0xd800..=0xdbff => {
            cursor.consume(b'\\')?;
            cursor.consume(b'u')?;
            let second = parse_u16_hex(cursor)?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(JsonError::new(
                    JsonErrorKind::InvalidUnicodeSurrogate,
                    cursor.position(),
                ));
            }
            0x10000 + ((u32::from(first) - 0xd800) << 10) + (u32::from(second) - 0xdc00)
        }
        0xdc00..=0xdfff => {
            return Err(JsonError::new(
                JsonErrorKind::InvalidUnicodeSurrogate,
                cursor.position(),
            ));
        }
        _ => u32::from(first),
    };
    char::from_u32(value).ok_or(JsonError::new(
        JsonErrorKind::InvalidUnicodeEscape,
        cursor.position(),
    ))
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

fn utf8<'a>(cursor: &Cursor<'a>, start: usize, end: usize) -> Result<&'a str, JsonError> {
    std::str::from_utf8(&cursor.bytes()[start..end])
        .map_err(|error| JsonError::new(JsonErrorKind::InvalidUtf8, start + error.valid_up_to()))
}
