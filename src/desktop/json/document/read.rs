use super::{Decode, Error, Value};
use crate::{
    desktop::json::parser::{DEFAULT_LIMITS, DuplicateKeyPolicy, JsonLimits, JsonParser},
    desktop::json::{lexer::Cursor, number::parse_number, string::parse_string},
};
use std::{
    collections::BTreeMap,
    io::{ErrorKind, Read},
};

const MAX_INPUT: usize = 32 * 1024 * 1024;

pub(super) fn invalid(error: impl ToString) -> Error {
    Error::new(ErrorKind::InvalidData, error.to_string())
}

pub fn from_slice<T: Decode>(bytes: &[u8]) -> Result<T, Error> {
    from_slice_with_limits(bytes, DEFAULT_LIMITS)
}

pub fn from_slice_with_limits<T: Decode>(bytes: &[u8], limits: JsonLimits) -> Result<T, Error> {
    validate(bytes, limits)?;
    T::decode(value(&mut Cursor::new(bytes))?)
}

pub fn from_str<T: Decode>(text: &str) -> Result<T, Error> {
    from_slice(text.as_bytes())
}

pub fn from_reader<R: Read, T: Decode>(input: R) -> Result<T, Error> {
    let mut bytes = Vec::new();
    input.take((MAX_INPUT + 1) as u64).read_to_end(&mut bytes)?;
    from_slice(&bytes)
}

/// Borrows the exact source bytes of a top-level object member.
pub fn raw_member<'a>(input: &'a [u8], key: &str) -> Result<&'a [u8], Error> {
    validate(input, DEFAULT_LIMITS)?;
    let mut cursor = Cursor::new(input);
    cursor.skip_ws();
    let mut range = None;
    object(&mut cursor, |name, start, end| {
        if name == key {
            range = Some(start..end);
        }
    })?;
    range
        .map(|span| &input[span])
        .ok_or_else(|| invalid("missing JSON member"))
}

fn validate(bytes: &[u8], limits: JsonLimits) -> Result<(), Error> {
    if bytes.len() > MAX_INPUT {
        return Err(invalid("JSON document exceeds 32 MiB"));
    }
    JsonParser::new(bytes)
        .limits(JsonLimits {
            duplicate_key_policy: DuplicateKeyPolicy::Reject,
            ..limits
        })
        .validate()
        .map_err(|error| invalid(format!("{error:?}")))
}

fn quoted(cursor: &mut Cursor<'_>) -> Result<String, Error> {
    let start = cursor.position();
    let raw = parse_string(cursor)
        .map_err(|error| invalid(format!("{error:?}")))?
        .raw;
    if !raw.contains('\\') {
        return Ok(raw.to_owned());
    }
    super::super::decode_quoted_json(&cursor.bytes()[start..cursor.position()])
        .map(|(text, _)| text)
        .map_err(invalid)
}

fn object(
    cursor: &mut Cursor<'_>,
    mut visit: impl FnMut(&str, usize, usize),
) -> Result<Value, Error> {
    cursor
        .consume(b'{')
        .map_err(|error| invalid(format!("{error:?}")))?;
    let mut fields = BTreeMap::new();
    cursor.skip_ws();
    while !cursor.try_consume(b'}') {
        let key = quoted(cursor)?;
        cursor.skip_ws();
        cursor
            .consume(b':')
            .map_err(|error| invalid(format!("{error:?}")))?;
        cursor.skip_ws();
        let start = cursor.position();
        let entry = value(cursor)?;
        visit(&key, start, cursor.position());
        if fields.insert(key, entry).is_some() {
            return Err(invalid("duplicate JSON member"));
        }
        cursor.skip_ws();
        if !cursor.try_consume(b',') {
            cursor
                .consume(b'}')
                .map_err(|error| invalid(format!("{error:?}")))?;
            break;
        }
        cursor.skip_ws();
    }
    Ok(Value::Object(fields))
}

fn value(cursor: &mut Cursor<'_>) -> Result<Value, Error> {
    cursor.skip_ws();
    match cursor.peek() {
        Some(b'{') => object(cursor, |_, _, _| {}),
        Some(b'[') => {
            cursor.advance(1);
            cursor.skip_ws();
            let mut items = Vec::new();
            while !cursor.try_consume(b']') {
                items.push(value(cursor)?);
                cursor.skip_ws();
                if !cursor.try_consume(b',') {
                    cursor
                        .consume(b']')
                        .map_err(|error| invalid(format!("{error:?}")))?;
                    break;
                }
                cursor.skip_ws();
            }
            Ok(Value::Array(items))
        }
        Some(b'"') => quoted(cursor).map(Value::String),
        Some(b'-' | b'0'..=b'9') => {
            let start = cursor.position();
            parse_number(cursor).map_err(|error| invalid(format!("{error:?}")))?;
            let raw =
                std::str::from_utf8(&cursor.bytes()[start..cursor.position()]).map_err(invalid)?;
            Ok(Value::Number(raw.to_owned()))
        }
        Some(b't') => {
            cursor.advance(4);
            Ok(Value::Bool(true))
        }
        Some(b'f') => {
            cursor.advance(5);
            Ok(Value::Bool(false))
        }
        Some(b'n') => {
            cursor.advance(4);
            Ok(Value::Null)
        }
        _ => Err(invalid("expected JSON value")),
    }
}
