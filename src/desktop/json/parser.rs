//! JSON parser implementation, duplicate-key policy, and resource limits.

use super::error::{JsonError, JsonErrorKind};
use super::lexer::Cursor;
use super::number::parse_number;
use super::string::parse_string;
use super::value::JsonValue;
use std::collections::BTreeSet;

/// Default nesting depth accepted by the JSON parser.
pub const DEFAULT_JSON_MAX_DEPTH: usize = 64;

/// Policy controlling how duplicate keys in JSON objects are handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplicateKeyPolicy {
    /// Keep parsing even when the same key appears more than once.
    Allow,
    /// Treat duplicate object keys as an error.
    Reject,
}

/// Resource limits used to bound JSON parsing on large or untrusted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonLimits {
    /// Maximum nesting depth allowed for arrays and objects.
    pub max_depth: usize,
    /// Maximum allowed length for a string value.
    pub max_string_len: usize,
    /// Maximum number of items allowed in a single array.
    pub max_array_len: usize,
    /// Maximum number of entries allowed in a single object.
    pub max_object_len: usize,
    /// Maximum total node count accepted during the parse.
    pub max_node_count: usize,
    /// Policy used when duplicate object keys are encountered.
    pub duplicate_key_policy: DuplicateKeyPolicy,
}

/// Conservative default limits for JSON parsing and validation.
pub const DEFAULT_JSON_LIMITS: JsonLimits = JsonLimits {
    max_depth: DEFAULT_JSON_MAX_DEPTH,
    max_string_len: 64 * 1024,
    max_array_len: 16 * 1024,
    max_object_len: 16 * 1024,
    max_node_count: 128 * 1024,
    duplicate_key_policy: DuplicateKeyPolicy::Allow,
};
/// Backward-compatible alias for [`DEFAULT_JSON_LIMITS`].
pub const DEFAULT_LIMITS: JsonLimits = DEFAULT_JSON_LIMITS;

/// Stateful zero-copy JSON parser configured through [`JsonLimits`].
pub struct JsonParser<'a> {
    cursor: Cursor<'a>,
    limits: JsonLimits,
    nodes_seen: usize,
}

impl<'a> JsonParser<'a> {
    /// Creates a parser with [`DEFAULT_JSON_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Overrides only the maximum supported nesting depth.
    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: JsonLimits) -> Self {
        self.limits = limits;
        self
    }

    pub const fn with_limits(self, limits: JsonLimits) -> Self {
        self.limits(limits)
    }

    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        self.max_depth(max_depth)
    }

    /// Parses the input into a format-specific [`JsonValue`] tree.
    pub fn parse(mut self) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.skip_ws();
        let value = self.parse_value(0)?;
        self.cursor.skip_ws();
        if self.cursor.position() != self.cursor.len() {
            return Err(JsonError::new(
                JsonErrorKind::TrailingCharacters,
                self.cursor.position(),
            ));
        }
        Ok(value)
    }

    /// Validates the JSON input without retaining the parsed tree.
    pub fn validate(mut self) -> Result<(), JsonError> {
        self.cursor.skip_ws();
        self.parse_value(0)?;
        self.cursor.skip_ws();
        if self.cursor.position() != self.cursor.len() {
            return Err(JsonError::new(
                JsonErrorKind::TrailingCharacters,
                self.cursor.position(),
            ));
        }
        Ok(())
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        if depth > self.limits.max_depth {
            return Err(JsonError::new(
                JsonErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }

        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(JsonError::new(
                JsonErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }

        let b = self
            .cursor
            .peek()
            .ok_or(JsonError::new(JsonErrorKind::Eof, self.cursor.position()))?;

        match b {
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b'"' => {
                let s = parse_string(&mut self.cursor)?;
                if s.raw.len() > self.limits.max_string_len {
                    return Err(JsonError::new(
                        JsonErrorKind::MaxStringLengthExceeded,
                        self.cursor.position(),
                    ));
                }
                Ok(JsonValue::String(s.raw))
            }
            b't' => self.parse_true(),
            b'f' => self.parse_false(),
            b'n' => self.parse_null(),
            b'-' | b'0'..=b'9' => parse_number(&mut self.cursor).map(JsonValue::Number),
            _ => Err(JsonError::new(
                JsonErrorKind::UnexpectedToken,
                self.cursor.position(),
            )),
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.consume(b'{')?;
        self.cursor.skip_ws();

        if self.cursor.try_consume(b'}') {
            return Ok(JsonValue::Object);
        }

        let mut object_len = 0usize;
        let mut seen_keys = BTreeSet::new();

        loop {
            self.cursor.skip_ws();
            let key = parse_string(&mut self.cursor)?;
            if key.raw.len() > self.limits.max_string_len {
                return Err(JsonError::new(
                    JsonErrorKind::MaxStringLengthExceeded,
                    self.cursor.position(),
                ));
            }

            if self.limits.duplicate_key_policy == DuplicateKeyPolicy::Reject
                && !seen_keys.insert(key.raw)
            {
                return Err(JsonError::new(JsonErrorKind::DuplicateObjectKey, key.start));
            }

            self.cursor.skip_ws();
            self.cursor.consume(b':')?;
            self.cursor.skip_ws();
            self.parse_value(depth)?;
            object_len = object_len.saturating_add(1);
            if object_len > self.limits.max_object_len {
                return Err(JsonError::new(
                    JsonErrorKind::MaxObjectLengthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_ws();

            if self.cursor.try_consume(b',') {
                self.cursor.skip_ws();
                continue;
            }
            self.cursor.consume(b'}')?;
            return Ok(JsonValue::Object);
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.consume(b'[')?;
        self.cursor.skip_ws();

        if self.cursor.try_consume(b']') {
            return Ok(JsonValue::Array);
        }

        let mut array_len = 0usize;

        loop {
            self.cursor.skip_ws();
            self.parse_value(depth)?;
            array_len = array_len.saturating_add(1);
            if array_len > self.limits.max_array_len {
                return Err(JsonError::new(
                    JsonErrorKind::MaxArrayLengthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_ws();

            if self.cursor.try_consume(b',') {
                self.cursor.skip_ws();
                continue;
            }
            self.cursor.consume(b']')?;
            return Ok(JsonValue::Array);
        }
    }

    fn parse_true(&mut self) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.expect_bytes(b"true")?;
        Ok(JsonValue::Bool(true))
    }

    fn parse_false(&mut self) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.expect_bytes(b"false")?;
        Ok(JsonValue::Bool(false))
    }

    fn parse_null(&mut self) -> Result<JsonValue<'a>, JsonError> {
        self.cursor.expect_bytes(b"null")?;
        Ok(JsonValue::Null)
    }
}

/// Parses JSON input using [`DEFAULT_JSON_LIMITS`].
pub fn parse_json(bytes: &[u8]) -> Result<JsonValue<'_>, JsonError> {
    JsonParser::new(bytes).parse()
}

pub fn parse_json_with_limits(
    bytes: &[u8],
    limits: JsonLimits,
) -> Result<JsonValue<'_>, JsonError> {
    JsonParser::new(bytes).with_limits(limits).parse()
}

pub fn parse_json_with_max_depth(
    bytes: &[u8],
    max_depth: usize,
) -> Result<JsonValue<'_>, JsonError> {
    JsonParser::new(bytes).with_max_depth(max_depth).parse()
}

/// Performs fast JSON validation without keeping the parsed tree.
pub fn validate_json(bytes: &[u8]) -> Result<(), JsonError> {
    JsonParser::new(bytes).validate()
}

/// Reads and validates a JSON file from disk.
pub fn validate_json_file(path: &std::path::Path) -> Result<(), JsonError> {
    let bytes = std::fs::read(path).map_err(|_| JsonError::new(JsonErrorKind::IoError, 0))?;
    validate_json(&bytes)
}

/// Performs stricter JSON validation by rejecting duplicate object keys.
pub fn strict_validate_json(bytes: &[u8]) -> Result<(), JsonError> {
    let limits = JsonLimits {
        duplicate_key_policy: DuplicateKeyPolicy::Reject,
        ..DEFAULT_LIMITS
    };
    JsonParser::new(bytes).limits(limits).validate()
}

use crate::core::omni::errors::ConvertError;

struct JsonCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonCursor<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.bytes.get(self.pos).copied();
        if byte.is_some() {
            self.pos += 1;
        }
        byte
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), ConvertError> {
        match self.next() {
            Some(byte) if byte == expected => Ok(()),
            _ => Err(ConvertError::parse("unexpected character")),
        }
    }
}

use crate::core::omni::value::OmniValue;

pub(crate) fn parse_json_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    crate::desktop::json::parser::JsonParser::new(input)
        .limits(crate::desktop::json::parser::DEFAULT_LIMITS)
        .parse()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    let mut cursor = JsonCursor {
        bytes: input,
        pos: 0,
    };
    cursor.skip_ws();
    let value = parse_json_value(&mut cursor)?;
    cursor.skip_ws();
    if cursor.pos < cursor.bytes.len() {
        return Err(ConvertError::parse("trailing characters"));
    }
    Ok(value)
}

pub(crate) fn validate_json_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::json::validate_json(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

fn parse_json_value(cursor: &mut JsonCursor<'_>) -> Result<OmniValue, ConvertError> {
    cursor.skip_ws();
    match cursor.peek() {
        Some(b'"') => Ok(OmniValue::String(parse_json_string(cursor)?)),
        Some(b'{') => parse_json_object(cursor),
        Some(b'[') => parse_json_array(cursor),
        Some(b't') => {
            cursor.pos += 4;
            Ok(OmniValue::Bool(true))
        }
        Some(b'f') => {
            cursor.pos += 5;
            Ok(OmniValue::Bool(false))
        }
        Some(b'n') => {
            cursor.pos += 4;
            Ok(OmniValue::Null)
        }
        Some(b'-' | b'0'..=b'9') => parse_json_number(cursor),
        _ => Err(ConvertError::parse("unexpected token")),
    }
}

fn parse_json_string(cursor: &mut JsonCursor<'_>) -> Result<String, ConvertError> {
    let (text, consumed) = crate::desktop::json::decode_quoted_json(&cursor.bytes[cursor.pos..])?;
    cursor.pos += consumed;
    Ok(text)
}

fn parse_json_object(cursor: &mut JsonCursor<'_>) -> Result<OmniValue, ConvertError> {
    cursor.expect(b'{')?;
    cursor.skip_ws();
    let mut map = Vec::new();
    if cursor.peek() == Some(b'}') {
        cursor.pos += 1;
        return Ok(OmniValue::Map(map));
    }
    loop {
        cursor.skip_ws();
        let key = parse_json_string(cursor)?;
        cursor.skip_ws();
        cursor.expect(b':')?;
        let value = parse_json_value(cursor)?;
        map.push((key, value));
        cursor.skip_ws();
        match cursor.next() {
            Some(b'}') => break,
            Some(b',') => continue,
            _ => return Err(ConvertError::parse("expected ',' or '}'")),
        }
    }
    Ok(OmniValue::Map(map))
}

fn parse_json_array(cursor: &mut JsonCursor<'_>) -> Result<OmniValue, ConvertError> {
    cursor.expect(b'[')?;
    cursor.skip_ws();
    let mut items = Vec::new();
    if cursor.peek() == Some(b']') {
        cursor.pos += 1;
        return Ok(OmniValue::Array(items));
    }
    loop {
        items.push(parse_json_value(cursor)?);
        cursor.skip_ws();
        match cursor.next() {
            Some(b']') => break,
            Some(b',') => continue,
            _ => return Err(ConvertError::parse("expected ',' or ']'")),
        }
    }
    Ok(OmniValue::Array(items))
}

fn parse_json_number(cursor: &mut JsonCursor<'_>) -> Result<OmniValue, ConvertError> {
    let start = cursor.pos;
    let mut is_float = false;
    if cursor.peek() == Some(b'-') {
        cursor.pos += 1;
    }
    while matches!(cursor.peek(), Some(b'0'..=b'9')) {
        cursor.pos += 1;
    }
    if cursor.peek() == Some(b'.') {
        is_float = true;
        cursor.pos += 1;
        while matches!(cursor.peek(), Some(b'0'..=b'9')) {
            cursor.pos += 1;
        }
    }
    if matches!(cursor.peek(), Some(b'e' | b'E')) {
        is_float = true;
        cursor.pos += 1;
        if matches!(cursor.peek(), Some(b'+' | b'-')) {
            cursor.pos += 1;
        }
        while matches!(cursor.peek(), Some(b'0'..=b'9')) {
            cursor.pos += 1;
        }
    }
    let text = core::str::from_utf8(&cursor.bytes[start..cursor.pos])
        .map_err(|_| ConvertError::parse("invalid number"))?;
    if is_float {
        let value = text
            .parse::<f64>()
            .map_err(|_| ConvertError::parse("invalid float"))?;
        Ok(OmniValue::Float(value))
    } else {
        match text.parse::<i64>() {
            Ok(value) => Ok(OmniValue::Integer(value)),
            Err(_) => {
                let value = text
                    .parse::<f64>()
                    .map_err(|_| ConvertError::parse("number overflow"))?;
                Ok(OmniValue::Float(value))
            }
        }
    }
}

use crate::core::omni::parser::Format;
use crate::core::omni::parser::parse_error_with_context;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let val = crate::desktop::json::parse_json(input).map_err(|e| {
        parse_error_with_context(Format::Json, input, e.offset, format!("{:?}", e.kind))
    })?;
    let mut tags = Vec::new();
    if val.is_object() {
        tags.push("object".to_owned());
    }
    if val.is_array() {
        tags.push("array".to_owned());
    }
    if let Some(s) = val.as_str() {
        tags.push(s.to_owned());
    }
    if let Some(b) = val.as_bool() {
        tags.push(b.to_string());
    }
    if let Some(n) = val.as_number() {
        tags.push(n.to_string());
    }
    Ok(tags)
}
