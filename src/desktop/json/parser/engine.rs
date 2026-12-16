#[path = "../parser/lexer.rs"]
pub(crate) mod lexer;
#[path = "../parser/number.rs"]
pub(crate) mod number;
#[path = "../parser/string.rs"]
pub(crate) mod string;
#[path = "../parser/structure.rs"]
mod structure;

use self::lexer::Cursor;
use self::structure::MemberVisitor;
use crate::core::omni::errors::{JsonError, JsonErrorKind};
use crate::core::omni::{
    errors::ConvertError, errors::parse_error_with_context, parser::Format, value::OmniValue,
};
use crate::desktop::json::value::{JsonValue, RawValue};

pub const DEFAULT_JSON_MAX_DEPTH: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplicateKeyPolicy {
    Allow,
    Reject,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonLimits {
    pub max_depth: usize,
    pub max_string_len: usize,
    pub max_array_len: usize,
    pub max_object_len: usize,
    pub max_node_count: usize,
    pub duplicate_key_policy: DuplicateKeyPolicy,
}

pub const DEFAULT_JSON_LIMITS: JsonLimits = JsonLimits {
    max_depth: DEFAULT_JSON_MAX_DEPTH,
    max_string_len: 64 * 1024,
    max_array_len: 16 * 1024,
    max_object_len: 16 * 1024,
    max_node_count: 128 * 1024,
    duplicate_key_policy: DuplicateKeyPolicy::Allow,
};
pub const DEFAULT_LIMITS: JsonLimits = DEFAULT_JSON_LIMITS;

pub struct JsonParser<'a> {
    pub(super) cursor: Cursor<'a>,
    pub(super) limits: JsonLimits,
    pub(super) nodes_seen: usize,
}

impl<'a> JsonParser<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_LIMITS,
            nodes_seen: 0,
        }
    }

    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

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

    pub fn parse(self) -> Result<JsonValue<'a>, JsonError> {
        self.run(false, None).map(|node| node.borrowed())
    }

    pub fn validate(self) -> Result<(), JsonError> {
        self.run(false, None).map(|_| ())
    }

    pub(crate) fn tree(self) -> Result<RawValue<'a>, JsonError> {
        self.run(true, None)
    }

    pub(crate) fn scan_members<'visit>(
        self,
        visit: &mut MemberVisitor<'visit>,
    ) -> Result<RawValue<'a>, JsonError> {
        self.run(false, Some(visit))
    }

    fn run<'visit>(
        mut self,
        materialize: bool,
        mut visit: Option<&mut MemberVisitor<'visit>>,
    ) -> Result<RawValue<'a>, JsonError> {
        self.cursor.skip_ws();
        let value = self.parse_value(0, materialize, &mut visit)?;
        self.cursor.skip_ws();
        if self.cursor.position() != self.cursor.len() {
            return Err(JsonError::new(
                JsonErrorKind::TrailingCharacters,
                self.cursor.position(),
            ));
        }
        Ok(value)
    }
}

pub fn parse_json(bytes: &[u8]) -> Result<JsonValue<'_>, JsonError> {
    JsonParser::new(bytes).parse()
}

pub fn parse_jsonl(input: &[u8]) -> Result<Vec<OmniValue>, ConvertError> {
    let text = std::str::from_utf8(input)
        .map_err(|error| ConvertError::parse(format!("invalid UTF-8: {error}")))?;
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(line, value)| {
            crate::core::omni::parser::parse(Format::Json, value)
                .map_err(|error| ConvertError::parse(format!("JSONL line {}: {error}", line + 1)))
        })
        .collect()
}

pub fn validate_jsonl(input: &[u8]) -> Result<(), ConvertError> {
    parse_jsonl(input).map(|_| ())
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

pub fn validate_json(bytes: &[u8]) -> Result<(), JsonError> {
    JsonParser::new(bytes).validate()
}

pub fn validate_json_file(path: &std::path::Path) -> Result<(), JsonError> {
    let bytes = std::fs::read(path).map_err(|_| JsonError::new(JsonErrorKind::IoError, 0))?;
    validate_json(&bytes)
}

pub fn strict_validate_json(bytes: &[u8]) -> Result<(), JsonError> {
    let limits = JsonLimits {
        duplicate_key_policy: DuplicateKeyPolicy::Reject,
        ..DEFAULT_LIMITS
    };
    JsonParser::new(bytes).limits(limits).validate()
}

pub(crate) fn parse_json_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let value = JsonParser::new(input)
        .tree()
        .map_err(|error| omni_error(input, error))?;
    value.into_omni().map_err(|error| omni_error(input, error))
}

pub(crate) fn validate_json_omni(input: &[u8]) -> Result<(), ConvertError> {
    validate_json(input).map_err(|error| omni_error(input, error))
}

fn omni_error(input: &[u8], error: JsonError) -> ConvertError {
    parse_error_with_context(
        Format::Json,
        input,
        error.offset,
        format!("{:?}", error.kind),
    )
}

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
